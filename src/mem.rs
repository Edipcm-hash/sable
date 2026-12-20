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
/// Usable payload for short-lived key material. The aligned allocation itself is
/// rounded up to 16 KiB; this is still much smaller than a full chunk buffer.
const LOCKED_KEY_LEN: usize = 4096;

#[repr(align(16384))]
struct Aligned<const N: usize>([u8; N]);

/// A page-aligned heap buffer that is zeroized before the memory lock is released.
///
/// Field order is deliberate: the explicit `Drop` implementation zeroizes the
/// bytes, then drops the lock guard, then the remaining fields are dropped.
pub(crate) struct LockedBytes<const N: usize> {
    data: Box<Aligned<N>>,
    len: usize,
    guard: Option<region::LockGuard>,
}

/// A full 64 KiB locked buffer for plaintext chunks and serialized identity secrets.
pub(crate) type LockedBuffer = LockedBytes<LOCKED_BUF_LEN>;
/// A small locked buffer for short-lived key material (CEK/KEK and similar).
pub(crate) type LockedKey = LockedBytes<LOCKED_KEY_LEN>;

impl<const N: usize> LockedBytes<N> {
    /// Allocates a zero-filled locked buffer with a usable prefix of `len` bytes.
    ///
    /// # Panics
    ///
    /// Panics if `len` exceeds this buffer's payload capacity.
    pub(crate) fn zeroed(len: usize) -> Self {
        assert!(len <= N, "locked buffer request exceeds {N} bytes");
        let data = Box::new(Aligned([0u8; N]));
        let guard = region::lock(data.0.as_ptr(), std::mem::size_of::<Aligned<N>>()).ok();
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

impl<const N: usize> Deref for LockedBytes<N> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl<const N: usize> DerefMut for LockedBytes<N> {
    fn deref_mut(&mut self) -> &mut [u8] {
        self.as_mut_slice()
    }
}

impl<const N: usize> Drop for LockedBytes<N> {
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

    #[test]
    fn locked_key_buffer_holds_small_secret() {
        let mut key = LockedKey::zeroed(32);
        key.copy_from_slice(&[7u8; 32]);
        assert_eq!(key.len(), 32);
        assert_eq!(key[0], 7);
        let _ = key.is_locked();
    }
}
