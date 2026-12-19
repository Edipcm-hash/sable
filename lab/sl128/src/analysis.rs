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

/// Bit düzeyi girdi-çıktı etki matrisi özeti (tek sabit anahtar, çok sayıda rastgele blok).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DependencySummary {
    /// Matrisin ölçüldüğü rastgele blok sayısı (her hücre için örnek sayısı).
    pub num_blocks: u32,
    /// Toplam hücre (128 giriş biti × 128 çıkış biti).
    pub cells: usize,
    /// Gözlenen en düşük etki olasılığı.
    pub min: f64,
    /// Gözlenen en yüksek etki olasılığı.
    pub max: f64,
    /// Tüm hücrelerin ortalaması (rastgele permütasyon için beklenen 0.5).
    pub mean: f64,
    /// Hücreler arası standart sapma.
    pub std_dev: f64,
    /// Etki olasılığı 0.40'ın altında kalan hücre sayısı.
    pub below_40pct: u32,
    /// Etki olasılığı 0.60'ın üstünde kalan hücre sayısı.
    pub above_60pct: u32,
}

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn fill(&mut self, out: &mut [u8]) {
        for chunk in out.chunks_mut(8) {
            let value = self.next_u64().to_le_bytes();
            chunk.copy_from_slice(&value[..chunk.len()]);
        }
    }
}

/// 128×128 bit etki matrisini `num_blocks` rastgele blok üzerinden ölçer.
///
/// Her hücre (i,j), i. düz metin biti çevrildiğinde j. çıktı bitinin kaç blokta
/// değiştiğinin oranıdır. Rastgele bir permütasyon için beklenen değer 0.5'tir.
/// Bu ölçüm yapısal saldırı kanıtı değildir; düşük/yüksek etkileşimli hücreleri
/// görünür kılmak için bir tarama aracıdır.
pub fn dependency_summary(
    block: &Block,
    key: &Key,
    num_blocks: u32,
    seed: u64,
) -> DependencySummary {
    assert!(num_blocks > 0, "en az bir blok gerekli");
    let schedule = expand_key(key);
    let mut counts = vec![0u32; 128 * 128];
    let mut rng = SplitMix64::new(seed);
    let mut raw = [0u8; 16];
    let mut first_input = Some(*block);

    for _ in 0..num_blocks {
        let input = if let Some(first) = first_input.take() {
            first
        } else {
            rng.fill(&mut raw);
            crate::block_from_bytes(&raw)
        };
        let base = encrypt_block_with_schedule(input, &schedule);
        for in_bit in 0..128 {
            let mut flipped = input;
            flipped[in_bit / 32] ^= 1u32 << (in_bit % 32);
            let out = encrypt_block_with_schedule(flipped, &schedule);
            let diff = [
                out[0] ^ base[0],
                out[1] ^ base[1],
                out[2] ^ base[2],
                out[3] ^ base[3],
            ];
            for out_bit in 0..128 {
                if (diff[out_bit / 32] >> (out_bit % 32)) & 1 == 1 {
                    counts[in_bit * 128 + out_bit] += 1;
                }
            }
        }
    }

    let total = (num_blocks as f64) * 128.0 * 128.0;
    let sum: f64 = counts.iter().map(|&c| c as f64).sum();
    let mean = sum / total;
    let variance = counts
        .iter()
        .map(|&c| {
            let d = c as f64 / num_blocks as f64 - mean;
            d * d
        })
        .sum::<f64>()
        / counts.len() as f64;
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    let mut below = 0u32;
    let mut above = 0u32;
    for &c in &counts {
        let p = c as f64 / num_blocks as f64;
        if p < min {
            min = p;
        }
        if p > max {
            max = p;
        }
        if p < 0.40 {
            below += 1;
        }
        if p > 0.60 {
            above += 1;
        }
    }
    DependencySummary {
        num_blocks,
        cells: counts.len(),
        min,
        max,
        mean,
        std_dev: variance.sqrt(),
        below_40pct: below,
        above_60pct: above,
    }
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
