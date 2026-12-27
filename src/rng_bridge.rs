//! `rand` 0.10 → `rand_core` 0.10 köprüsü.
//!
//! Sable'ın genel API yüzeyi ve testleri `rand` 0.10 (`rand_core` 0.10)
//! ekosistemindedir. Bu sarmalayıcı, Sable'ın RNG'lerini ml-kem/ml-dsa'nın
//! beklediği sınıra, hiçbir unsafe kullanmadan uyarlar: `Rng` çağrıları birebir
//! iletilir, rastgelelik kaynağı değişmez.

use core::convert::Infallible;

/// Bir `rand` 0.8 RNG'sini `rand_core` 0.10 sınırına uyarlayan sarmalayıcı.
pub(crate) struct Rng010<'a, R>(pub(crate) &'a mut R);

impl<R> rand_core::TryRng for Rng010<'_, R>
where
    R: rand::CryptoRng,
{
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        Ok(self.0.next_u32())
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        Ok(self.0.next_u64())
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Infallible> {
        self.0.fill_bytes(dst);
        Ok(())
    }
}

impl<R> rand_core::TryCryptoRng for Rng010<'_, R> where R: rand::CryptoRng {}

/// Infallible OS-entropy adapter used by the CLI/library key paths.
pub(crate) fn os_rng() -> rand::rand_core::UnwrapErr<rand::rngs::SysRng> {
    rand::rand_core::UnwrapErr(rand::rngs::SysRng)
}
