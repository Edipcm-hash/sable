//! `rand` 0.8 → `rand_core` 0.10 köprüsü.
//!
//! `ml-kem 0.3.x` (kem 0.3.0 üzerinden) `rand_core` 0.10'un `CryptoRng`
//! sınırını isterken Sable'ın genel API yüzeyi ve testleri `rand` 0.8
//! (`rand_core` 0.6) ekosistemindedir. Bu sarmalayıcı, Sable'ın RNG'lerini
//! ml-kem'in beklediği sınıra, hiçbir unsafe kullanmadan uyarlar: içerideki
//! `RngCore` çağrıları birebir iletilir, rastgelelik kaynağı değişmez.

use core::convert::Infallible;

/// Bir `rand` 0.8 RNG'sini `rand_core` 0.10 sınırına uyarlayan sarmalayıcı.
pub(crate) struct Rng010<'a, R>(pub(crate) &'a mut R);

impl<R> rand_core::TryRng for Rng010<'_, R>
where
    R: rand::RngCore + rand::CryptoRng,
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

impl<R> rand_core::TryCryptoRng for Rng010<'_, R> where R: rand::RngCore + rand::CryptoRng {}
