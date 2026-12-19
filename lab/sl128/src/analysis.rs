//! SL-128 için ilk ölçüm araçları: Hamming uzaklığı ve çığ (avalanche) istatistikleri.
//!
//! Buradaki testler **kriptanaliz değildir**; yalnızca tasarımın beklenen çığ
//! davranışını gösterir. Rastgele görünen çıktı güvenlik kanıtı değildir.

use crate::{encrypt_block_with_schedule, expand_key, forward_round, mix_f, Block, Key, ROUNDS};

/// Basit çığ istatistikleri (128 bit çıktı için beklenen ortalama 64 bit).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AvalancheStats {
    /// Ölçülen örnek sayısı (bit çevirmeleri).
    pub samples: u32,
    /// En düşük Hamming uzaklığı (bit).
    pub min: u32,
    /// En yüksek Hamming uzaklığı (bit).
    pub max: u32,
    /// Ortalama Hamming uzaklığı (bit).
    pub mean: f64,
    /// Popülasyon standart sapması (bit).
    pub std_dev: f64,
}

/// İki bloğun Hamming uzaklığı (farklı bit sayısı).
pub fn hamming_distance(a: &Block, b: &Block) -> u32 {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x ^ y).count_ones())
        .sum()
}

fn stats(values: &[u32]) -> AvalancheStats {
    let samples = values.len() as u32;
    let min = values.iter().copied().min().unwrap_or(0);
    let max = values.iter().copied().max().unwrap_or(0);
    let mean = if values.is_empty() {
        0.0
    } else {
        values.iter().map(|&v| v as f64).sum::<f64>() / values.len() as f64
    };
    let variance = if values.is_empty() {
        0.0
    } else {
        values
            .iter()
            .map(|&v| {
                let d = v as f64 - mean;
                d * d
            })
            .sum::<f64>()
            / values.len() as f64
    };
    AvalancheStats {
        samples,
        min,
        max,
        mean,
        std_dev: variance.sqrt(),
    }
}

/// 128 düz metin bitinin her birini tek tek çevirip tam turlu şifre çıktısının
/// Hamming uzaklıklarını ölçer (aynı anahtar, ön/son beyazlatma dahil).
pub fn avalanche_plaintext_full(block: &Block, key: &Key) -> AvalancheStats {
    let schedule = expand_key(key);
    let base = encrypt_block_with_schedule(*block, &schedule);
    let mut values = Vec::with_capacity(128);
    for bit in 0..128 {
        let mut flipped = *block;
        flipped[bit / 32] ^= 1u32 << (bit % 32);
        let output = encrypt_block_with_schedule(flipped, &schedule);
        values.push(hamming_distance(&base, &output));
    }
    stats(&values)
}

/// 256 anahtar bitinin her birini tek tek çevirip aynı düz metnin tam turlu
/// şifre çıktısının Hamming uzaklıklarını ölçer. Her anahtar için anahtar
/// programı yeniden hesaplanır.
pub fn avalanche_key_full(block: &Block, key: &Key) -> AvalancheStats {
    let base = encrypt_block_with_schedule(*block, &expand_key(key));
    let mut values = Vec::with_capacity(256);
    for bit in 0..256 {
        let mut flipped_key = *key;
        flipped_key[bit / 32] ^= 1u32 << (bit % 32);
        let output = encrypt_block_with_schedule(*block, &expand_key(&flipped_key));
        values.push(hamming_distance(&base, &output));
    }
    stats(&values)
}

/// Tur bazlı çığ ortalaması: her düz metin biti için `r` tur sonrası (ön
/// beyazlatma dahil, son beyazlatma hariç) Hamming uzaklığının `r=1..=ROUNDS`
/// ortalaması. Dönen vektörün `i` elemanı `i+1` tur içindir.
pub fn avalanche_plaintext_by_round(block: &Block, key: &Key) -> Vec<f64> {
    let schedule = expand_key(key);
    let base_start = crate::xor_block(*block, schedule.pre);
    let mut sums = vec![0u64; ROUNDS];
    for bit in 0..128 {
        let mut base = base_start;
        let mut flipped = base_start;
        flipped[bit / 32] ^= 1u32 << (bit % 32);
        for r in 0..ROUNDS {
            let rk = &schedule.round_keys[r];
            base = forward_round(base, rk);
            flipped = forward_round(flipped, rk);
            sums[r] += hamming_distance(&base, &flipped) as u64;
        }
    }
    sums.into_iter().map(|s| s as f64 / 128.0).collect()
}

/// Anahtar programı çığ ölçümü: 256 anahtar bitinin her birini tek tek
/// çevirip ön-beyazlatma + 32 tur anahtarı + son-beyazlatma bloklarının
/// tamamındaki (34 × 128 = 4352 bit) toplam değişimi ölçer.
/// Rastgele beklenen ortalama 2176 bit.
pub fn avalanche_key_schedule(key: &Key) -> AvalancheStats {
    let base = expand_key(key);
    let mut values = Vec::with_capacity(256);
    for bit in 0..256 {
        let mut flipped_key = *key;
        flipped_key[bit / 32] ^= 1u32 << (bit % 32);
        let other = expand_key(&flipped_key);
        let mut distance = hamming_distance(&base.pre, &other.pre);
        for r in 0..ROUNDS {
            distance += hamming_distance(&base.round_keys[r], &other.round_keys[r]);
        }
        distance += hamming_distance(&base.post, &other.post);
        values.push(distance);
    }
    stats(&values)
}

/// `F` fonksiyonunun tek bir giriş biti çevrildiğinde 32 bitlik çıktısındaki
/// ortalama değişim (örnek: sabit anahtar kelimeleriyle, 32 giriş biti).
pub fn mix_f_avalanche(x: u32, k0: u32, k1: u32) -> AvalancheStats {
    let base = mix_f(x, k0, k1);
    let mut values = Vec::with_capacity(32);
    for bit in 0..32 {
        let output = mix_f(x ^ (1u32 << bit), k0, k1);
        values.push((output ^ base).count_ones());
    }
    stats(&values)
}
