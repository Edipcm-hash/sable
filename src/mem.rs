//! Best-effort locked, zeroizing heap buffers for short-lived secrets.
//!
//! The buffer is aligned to 16 KiB (covering the 4 KiB and 16 KiB page sizes of
//! the supported targets) and is a multiple of the page size, so the `mlock` /
//! `VirtualLock` range covers whole pages belonging only to this allocation.
//! Locking is best-effort: if the operating system refuses it
//! (for example because of a low `RLIMIT_MEMLOCK`), the buffer remains usable
//! and zeroizing still applies. Hibernation, privileged memory access, core
//! dumps and copies made by dependencies remain out of scope.

use std::ops::{Deref, DerefMut};

use zeroize::Zeroize;

/// A 64 KiB page-aligned allocation. The chunk plaintext buffer is at most this
/// large; identity-secret serialization (2,496 B) also fits comfortably.
const LOCKED_BUF_LEN: usize = 64 * 1024;

#[repr(align(16384))]
struct Aligned([u8; LOCKED_BUF_LEN]);

/// A page-aligned heap buffer that is zeroized before the memory lock is released.
///
/// Field order is deliberate: the explicit `Drop` implementation zeroizes the
/// bytes, then drops the lock guard, then the remaining fields are dropped.
pub(crate) struct LockedBuffer {
    data: Box<Aligned>,
    len: usize,
    guard: Option<region::LockGuard>,
}

impl LockedBuffer {
    /// Allocates a zero-filled locked buffer with a usable prefix of `len` bytes.
    ///
    /// # Panics
    ///
    /// Panics if `len` exceeds the fixed 64 KiB locked-buffer size. Callers in
    /// this crate pass at most one Sable chunk or one identity-secret blob.
    pub(crate) fn zeroed(len: usize) -> Self {
        assert!(
            len <= LOCKED_BUF_LEN,
            "locked buffer request exceeds {LOCKED_BUF_LEN} bytes"
        );
        let data = Box::new(Aligned([0u8; LOCKED_BUF_LEN]));
        let guard = region::lock(data.0.as_ptr(), LOCKED_BUF_LEN).ok();
        Self { data, len, guard }
    }

    /// Copies `bytes` into a locked buffer and returns it.
    ///
    /// The caller must drop or zeroize the source buffer separately.
    pub(crate) fn copy_from_slice(bytes: &[u8]) -> Self {
        let mut buffer = Self::zeroed(bytes.len());
        buffer.as_mut_slice().copy_from_slice(bytes);
        buffer
    }

    /// Whether the operating system accepted the memory lock for this buffer.
    ///
    /// This is informational only. Callers must not make security decisions
    /// that depend on the lock succeeding.
    #[cfg(test)]
    pub(crate) fn is_locked(&self) -> bool {
        self.guard.is_some()
    }

    pub(crate) fn as_slice(&self) -> &[u8] {
        &self.data.0[..self.len]
    }

    pub(crate) fn as_mut_slice(&mut self) -> &mut [u8] {
        &mut self.data.0[..self.len]
    }
}

impl Deref for LockedBuffer {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl DerefMut for LockedBuffer {
    fn deref_mut(&mut self) -> &mut [u8] {
        self.as_mut_slice()
    }
}

impl Drop for LockedBuffer {
    fn drop(&mut self) {
        self.data.0.zeroize();
        let guard = self.guard.take();
        drop(guard);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locked_buffer_is_usable_and_reports_lock_attempt() {
        let mut buffer = LockedBuffer::copy_from_slice(&[1u8, 2, 3, 4]);
        assert_eq!(buffer.as_slice(), &[1, 2, 3, 4]);
        buffer[0] = 9;
        assert_eq!(buffer.as_slice(), &[9, 2, 3, 4]);
        // Do not fail if the OS denies the lock (e.g. a low memlock limit);
        // the useful guarantee in that case is still the zeroizing behavior.
        let _ = buffer.is_locked();
    }

    #[test]
    fn empty_buffer_does_not_overrun_and_may_lock() {
        let buffer = LockedBuffer::zeroed(0);
        assert!(buffer.is_empty());
        let _ = buffer.is_locked();
    }

    #[test]
    #[should_panic(expected = "locked buffer request")]
    fn oversized_request_is_rejected() {
        let _ = LockedBuffer::zeroed(LOCKED_BUF_LEN + 1);
    }
}
