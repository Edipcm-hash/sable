//! # SL-128 v0.2 — Sable Lab deneysel blok şifresi
//!
//! > **ÜRETİM DIŞI — ARAŞTIRMA / EĞİTİM.** Bu şifre yeni tasarlanmıştır, bağımsız
//! > kriptanaliz görmemiştir ve hiçbir güvenlik iddiası taşımaz. Gerçek verileri
//! > korumak için kullanmayın. Üretimdeki Sable (standart primitifler) bu koddan
//! > bağımsızdır ve bu kodu kullanmaz.
//!
//! ## Parametreler
//!
//! * Blok: 128 bit = dört 32-bit kelime `(x0, x1, x2, x3)`
//! * Anahtar: 256 bit = sekiz 32-bit kelime `(k0..k7)`
//! * Tur sayısı: 32 (v0.2'de de değişmedi; kriptanalitik gerekçe henüz yok)
//! * Yapı: 4-dallı Tip-2 genelleştirilmiş Feistel ağı + iki şeritli ARX F
//! * Bayt sırası: serileştirmede little-endian
//!
//! ## Tur fonksiyonu
//!
//! ```text
//! F(x, a, b):
//!     u = x + a                     (mod 2^32)
//!     v = b
//!     u = u + v;  v = v XOR u;  v = v <<< 16
//!     u = u + v;  v = v XOR u;  v = v <<< 12
//!     u = u + v;  v = v XOR u;  v = v <<< 8
//!     u = u + v;  v = v XOR u;  v = v <<< 7
//!     döndür u XOR v
//!
//! Tur r (girdi x0..x3, alt anahtarlar rk0..rk3):
//!     t0 = F(x1, rk0, rk1)
//!     t1 = F(x3, rk2, rk3)
//!     y0 = x1
//!     y1 = x2 XOR t0
//!     y2 = x3
//!     y3 = x0 XOR t1
//! ```
//!
//! Ters tur:
//! `x1=y0, x3=y2, x2=y1 XOR F(y0,rk0,rk1), x0=y3 XOR F(y2,rk2,rk3)`.
//!
//! Şifreleme: `x ^= ön-beyazlatma; 32 tur; x ^= son-beyazlatma`.
//! Anahtar programının ayrıntıları [`expand_key`] ve tasarım belgesindedir.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Tur sayısı (v0.2'de de 32).
pub const ROUNDS: usize = 32;
/// Blok bayt uzunluğu.
pub const BLOCK_BYTES: usize = 16;
/// Anahtar bayt uzunluğu.
pub const KEY_BYTES: usize = 32;

/// 128-bit blok: dört 32-bit kelime.
pub type Block = [u32; 4];
/// 256-bit anahtar: sekiz 32-bit kelime.
pub type Key = [u32; 8];

/// Anahtar programından üretilen ön-beyazlatma, tur anahtarları ve son-beyazlatma.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeySchedule {
    /// Turlardan önce duruma XOR'lanan 128-bit değer.
    pub pre: Block,
    /// Her tur için dört 32-bit alt anahtar.
    pub round_keys: [Block; ROUNDS],
    /// Turlardan sonra duruma XOR'lanan 128-bit değer.
    pub post: Block,
}

const KEY_ROT: [u32; 8] = [3, 7, 11, 13, 17, 19, 23, 29];
const KS_PASSES: usize = 2;
const GOLDEN: u32 = 0x9E37_79B9;
const KS_XOR: u32 = 0xA5A5_5A5A;

/// İki şeritli ARX karıştırıcı F.
///
/// `b` başlangıçta anahtar kelimesidir; dönüş `u XOR v`'dir. F'nin tersinir
/// olması gerekmez (Feistel yapısı sayesinde tur tersinirdir).
#[inline]
pub fn mix_f(x: u32, k0: u32, k1: u32) -> u32 {
    let mut u = x.wrapping_add(k0);
    let mut v = k1;

    u = u.wrapping_add(v);
    v ^= u;
    v = v.rotate_left(16);

    u = u.wrapping_add(v);
    v ^= u;
    v = v.rotate_left(12);

    u = u.wrapping_add(v);
    v ^= u;
    v = v.rotate_left(8);

    u = u.wrapping_add(v);
    v ^= u;
    v = v.rotate_left(7);

    u ^ v
}

#[inline]
fn xor_block(a: Block, b: Block) -> Block {
    [a[0] ^ b[0], a[1] ^ b[1], a[2] ^ b[2], a[3] ^ b[3]]
}

/// Şifreleme turu (tahmin edilebilir, anahtarla parametrelenmiş).
#[inline]
pub(crate) fn forward_round(x: Block, rk: &Block) -> Block {
    let t0 = mix_f(x[1], rk[0], rk[1]);
    let t1 = mix_f(x[3], rk[2], rk[3]);
    [x[1], x[2] ^ t0, x[3], x[0] ^ t1]
}

/// Ters şifreleme turu.
#[inline]
pub(crate) fn inverse_round(y: Block, rk: &Block) -> Block {
    let t0 = mix_f(y[0], rk[0], rk[1]);
    let t1 = mix_f(y[2], rk[2], rk[3]);
    [y[3] ^ t1, y[0], y[1] ^ t0, y[2]]
}

/// Anahtar programının tur sabiti (deterministik formül; gizli sabit yok).
///
/// v0.2: v0.1'deki `RC(4)=RC(39)` tekrarını gideren SplitMix64 son-karıştırıcısı.
/// Tohum `(KS_XOR << 32) | GOLDEN`; `n` ile XOR'lanır ve 64-bit karıştırma sonunda
/// alt/üst 32 bit XOR'lanarak 32-bit sabit elde edilir. Kullanılan 68 sabit
/// (n=0..=67) içinde tekrar veya sıfır yoktur; bu, probe testleriyle kontrol edilir.
#[inline]
fn key_schedule_rc(n: u32) -> u32 {
    const C1: u64 = 0xBF58_476D_1CE4_E5B9;
    const C2: u64 = 0x94D0_49BB_1331_11EB;
    let seed = ((KS_XOR as u64) << 32) | (GOLDEN as u64);
    let mut z = seed ^ (n as u64);
    z = (z ^ (z >> 30)).wrapping_mul(C1);
    z = (z ^ (z >> 27)).wrapping_mul(C2);
    z ^= z >> 31;
    (z as u32) ^ ((z >> 32) as u32)
}

/// Anahtar durumunun bir karıştırma geçişi. Güncellemeler sırayla ve yerinde
/// yapılır; `j` artan sırada ilerler. Ayrıntılar tasarım belgesindedir.
fn key_mix_pass(s: &mut Key, rc: u32) {
    for j in 0..8 {
        let r = ((j as u32).wrapping_mul(5) % 31) + 1;
        let x = s[(j + 1) % 8];
        let k0 = s[(j + 3) % 8].wrapping_add(rc.rotate_left(r));
        let k1 = s[(j + 5) % 8] ^ rc;
        let t = mix_f(x, k0, k1);
        s[j] = s[j].wrapping_add(t).rotate_left(KEY_ROT[j]);
    }
    s.rotate_left(1);
}

/// 256-bit anahtarı ön-beyazlatma + 32 tur anahtarı + son-beyazlatmaya genişletir.
pub fn expand_key(key: &Key) -> KeySchedule {
    let mut s = *key;
    let mut blocks = [[0u32; 4]; ROUNDS + 2];

    for (i, block_slot) in blocks.iter_mut().enumerate() {
        let base = (i as u32).wrapping_mul(KS_PASSES as u32);
        for p in 0..KS_PASSES {
            let rc = key_schedule_rc(base + p as u32);
            key_mix_pass(&mut s, rc);
        }
        *block_slot = [
            s[0] ^ s[5].rotate_left(7),
            s[1].wrapping_add(s[6].rotate_left(11)),
            s[2] ^ s[7].rotate_left(13),
            s[3].wrapping_add(s[4].rotate_left(17)),
        ];
    }

    let mut round_keys = [[0u32; 4]; ROUNDS];
    round_keys.copy_from_slice(&blocks[1..=ROUNDS]);
    KeySchedule {
        pre: blocks[0],
        round_keys,
        post: blocks[ROUNDS + 1],
    }
}

/// Tam şifreleme (ön-beyazlatma + 32 tur + son-beyazlatma), verilen anahtar
/// programıyla.
pub fn encrypt_block_with_schedule(block: Block, schedule: &KeySchedule) -> Block {
    let mut x = xor_block(block, schedule.pre);
    for rk in &schedule.round_keys {
        x = forward_round(x, rk);
    }
    xor_block(x, schedule.post)
}

/// Tam şifreleme.
pub fn encrypt_block(block: Block, key: &Key) -> Block {
    encrypt_block_with_schedule(block, &expand_key(key))
}

/// Tam şifre çözme. `decrypt_block(encrypt_block(x, k), k) == x`.
pub fn decrypt_block(cipher: Block, key: &Key) -> Block {
    let schedule = expand_key(key);
    let mut x = xor_block(cipher, schedule.post);
    for rk in schedule.round_keys.iter().rev() {
        x = inverse_round(x, rk);
    }
    xor_block(x, schedule.pre)
}

/// İndirgenmiş tur sayısıyla ileri yönlü değerlendirme: ön-beyazlatma + ilk
/// `rounds` tur; **son-beyazlatma yoktur**. Analiz araçları içindir; tam
/// şifreleme [`encrypt_block`] fonksiyonudur.
pub fn encrypt_block_reduced(block: Block, key: &Key, rounds: usize) -> Block {
    assert!(rounds <= ROUNDS, "rounds en fazla ROUNDS olabilir");
    encrypt_block_reduced_with_schedule(block, &expand_key(key), rounds)
}

/// [`encrypt_block_reduced`] ile aynı işlem, fakat anahtar programı önceden
/// hesaplanmış olarak verilir (entegral/analiz döngülerinde tekrar tekrar anahtar
/// genişletmeyi önler). `rounds <= ROUNDS` olmalıdır.
pub fn encrypt_block_reduced_with_schedule(
    block: Block,
    schedule: &KeySchedule,
    rounds: usize,
) -> Block {
    assert!(rounds <= ROUNDS, "rounds en fazla ROUNDS olabilir");
    let mut x = xor_block(block, schedule.pre);
    for rk in schedule.round_keys.iter().take(rounds) {
        x = forward_round(x, rk);
    }
    x
}

/// [`encrypt_block_reduced`] işleminin tersi.
pub fn decrypt_block_reduced(cipher: Block, key: &Key, rounds: usize) -> Block {
    assert!(rounds <= ROUNDS, "rounds en fazla ROUNDS olabilir");
    let schedule = expand_key(key);
    let mut x = cipher;
    for rk in schedule.round_keys.iter().take(rounds).rev() {
        x = inverse_round(x, rk);
    }
    xor_block(x, schedule.pre)
}

/// 16 baytlık küçük-endian kodlamayı bloğa çevirir.
pub fn block_from_bytes(bytes: &[u8; BLOCK_BYTES]) -> Block {
    let mut out = [0u32; 4];
    for (i, word) in out.iter_mut().enumerate() {
        *word = u32::from_le_bytes([
            bytes[i * 4],
            bytes[i * 4 + 1],
            bytes[i * 4 + 2],
            bytes[i * 4 + 3],
        ]);
    }
    out
}

/// Bloğu 16 baytlık küçük-endian biçime çevirir.
pub fn block_to_bytes(block: &Block) -> [u8; BLOCK_BYTES] {
    let mut out = [0u8; BLOCK_BYTES];
    for (i, word) in block.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    out
}

/// 32 baytlık küçük-endian kodlamayı anahtara çevirir.
pub fn key_from_bytes(bytes: &[u8; KEY_BYTES]) -> Key {
    let mut out = [0u32; 8];
    for (i, word) in out.iter_mut().enumerate() {
        *word = u32::from_le_bytes([
            bytes[i * 4],
            bytes[i * 4 + 1],
            bytes[i * 4 + 2],
            bytes[i * 4 + 3],
        ]);
    }
    out
}

/// Anahtarı 32 baytlık küçük-endian biçime çevirir.
pub fn key_to_bytes(key: &Key) -> [u8; KEY_BYTES] {
    let mut out = [0u8; KEY_BYTES];
    for (i, word) in key.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    out
}

/// Analiz araçları (çığ ölçümleri vb.). Güvenlik iddiası üretmez.
pub mod analysis;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_round_is_invertible_for_arbitrary_values() {
        let x = [0x0123_4567, 0x89ab_cdef, 0xfedc_ba98, 0x7654_3210];
        let rk = [0x1111_1111, 0x2222_2222, 0x3333_3333, 0x4444_4444];
        let y = forward_round(x, &rk);
        assert_eq!(inverse_round(y, &rk), x);
    }

    #[test]
    fn roundtrip_reduced_rounds() {
        let key: Key = [
            0x0001_0203,
            0x0405_0607,
            0x0809_0a0b,
            0x0c0d_0e0f,
            0x1011_1213,
            0x1415_1617,
            0x1819_1a1b,
            0x1c1d_1e1f,
        ];
        let block: Block = [0x0302_0100, 0x0706_0504, 0x0b0a_0908, 0x0f0e_0d0c];
        for rounds in [0usize, 1, 2, 3, 4, 7, 8, 16, 31, 32] {
            let c = encrypt_block_reduced(block, &key, rounds);
            assert_eq!(decrypt_block_reduced(c, &key, rounds), block);
        }
    }

    #[test]
    fn full_roundtrip_known_simple_inputs() {
        let zero_key: Key = [0u32; 8];
        let zero_block: Block = [0u32; 4];
        for key in [zero_key, [u32::MAX; 8], key_from_bytes(&[0x5a; 32])] {
            for block in [zero_block, [u32::MAX; 4], [0x0123_4567; 4]] {
                assert_eq!(decrypt_block(encrypt_block(block, &key), &key), block);
            }
        }
    }

    #[test]
    fn byte_serialization_roundtrip() {
        let bytes: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let block = block_from_bytes(&bytes);
        assert_eq!(block[0], 0x0302_0100);
        assert_eq!(block_to_bytes(&block), bytes);

        let key_bytes = [0xA5u8; 32];
        let key = key_from_bytes(&key_bytes);
        assert_eq!(key_to_bytes(&key), key_bytes);
    }

    #[test]
    fn mix_f_depends_on_all_inputs() {
        let base = mix_f(0x1234_5678, 0x9abc_def0, 0x0fed_cba9);
        assert_ne!(base, mix_f(0x1234_5679, 0x9abc_def0, 0x0fed_cba9));
        assert_ne!(base, mix_f(0x1234_5678, 0x9abc_def1, 0x0fed_cba9));
        assert_ne!(base, mix_f(0x1234_5678, 0x9abc_def0, 0x0fed_cba8));
    }

    #[test]
    fn round_constants_v0_2_are_distinct_nonzero_and_fix_rc4_rc39() {
        let constants: Vec<u32> = (0..((ROUNDS as u32 + 2) * KS_PASSES as u32))
            .map(key_schedule_rc)
            .collect();
        assert_eq!(constants.len(), 68);
        let unique: std::collections::HashSet<u32> = constants.iter().copied().collect();
        assert_eq!(unique.len(), 68, "68 tur sabitinin tamamı benzersiz olmalı");
        assert!(!constants.contains(&0), "sıfır tur sabiti olmamalı");
        assert_ne!(constants[4], constants[39], "v0.1 RC tekrarı düzeltildi");
        assert_eq!(key_schedule_rc(0), 0x57fe_be6d);
    }

    #[test]
    fn key_schedule_changes_when_one_key_bit_changes() {
        let key = [0x0123_4567u32; 8];
        let a = expand_key(&key);
        let mut key2 = key;
        key2[3] ^= 1;
        let b = expand_key(&key2);
        assert_ne!(a, b);
        for i in 0..ROUNDS {
            assert_ne!(
                a.round_keys[i], b.round_keys[i],
                "tur {i} anahtarı değişmedi"
            );
        }
    }
}
