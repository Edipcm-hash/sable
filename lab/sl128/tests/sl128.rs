//! SL-128 v0.2 ilk özellik ve KAT testleri.
//!
//! Bu testler araştırma notudur: tersinirlik ve istatistiksel çığ davranışını
//! kontrol eder; kriptografik güvenlik kanıtı değildir.

use sl128::analysis::{
    avalanche_key_full, avalanche_plaintext_by_round, avalanche_plaintext_full, dependency_summary,
    hamming_distance, mix_f_avalanche,
};
use sl128::{
    block_from_bytes, block_to_bytes, decrypt_block, decrypt_block_reduced, encrypt_block,
    encrypt_block_reduced, expand_key, key_from_bytes, key_to_bytes, mix_f, BLOCK_BYTES, KEY_BYTES,
    ROUNDS,
};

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

fn hex_value(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        b'A'..=b'F' => byte - b'A' + 10,
        _ => panic!("geçersiz hex baytı"),
    }
}

fn decode_hex(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    assert!(bytes.len().is_multiple_of(2));
    bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| (hex_value(pair[0]) << 4) | hex_value(pair[1]))
        .collect()
}

fn encode_hex(bytes: &[u8]) -> String {
    let mut out = String::new();
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

struct Kat {
    name: String,
    key: [u8; KEY_BYTES],
    pt: [u8; BLOCK_BYTES],
    ct: [u8; BLOCK_BYTES],
}

fn load_kats() -> Vec<Kat> {
    let text = include_str!("../../vectors/sl128_v0.2.txt");
    let mut cases = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut name = String::new();
        let mut key = None;
        let mut pt = None;
        let mut ct = None;
        for field in line.split_whitespace() {
            let (label, value) = field.split_once('=').expect("alan biçimi");
            match label {
                "case" => name = value.to_owned(),
                "key" => {
                    let bytes: [u8; KEY_BYTES] =
                        decode_hex(value).try_into().expect("anahtar uzunluğu");
                    key = Some(bytes);
                }
                "pt" => {
                    let bytes: [u8; BLOCK_BYTES] =
                        decode_hex(value).try_into().expect("blok uzunluğu");
                    pt = Some(bytes);
                }
                "ct" => {
                    let bytes: [u8; BLOCK_BYTES] =
                        decode_hex(value).try_into().expect("blok uzunluğu");
                    ct = Some(bytes);
                }
                other => panic!("bilinmeyen alan: {other}"),
            }
        }
        cases.push(Kat {
            name,
            key: key.expect("key alanı"),
            pt: pt.expect("pt alanı"),
            ct: ct.expect("ct alanı"),
        });
    }
    cases
}

#[test]
fn known_answer_vectors_match() {
    let cases = load_kats();
    assert_eq!(cases.len(), 9);
    for case in &cases {
        let key = key_from_bytes(&case.key);
        let pt = block_from_bytes(&case.pt);
        let ct = encrypt_block(pt, &key);
        assert_eq!(
            block_to_bytes(&ct),
            case.ct,
            "KAT {} şifreleme uyuşmuyor",
            case.name
        );
        assert_eq!(
            decrypt_block(ct, &key),
            pt,
            "KAT {} çözme uyuşmuyor",
            case.name
        );
        // Determinizm: aynı girdi aynı çıktı.
        assert_eq!(encrypt_block(pt, &key), ct);
    }
    // Vektör dosyasındaki hex gösterimi ile Rust kodlaması aynı olmalı.
    let first = &cases[0];
    assert_eq!(
        encode_hex(&key_to_bytes(&key_from_bytes(&first.key))),
        encode_hex(&first.key)
    );
    assert_eq!(
        encode_hex(&block_to_bytes(&block_from_bytes(&first.pt))),
        encode_hex(&first.pt)
    );
}

#[test]
fn random_roundtrips_full_and_reduced_rounds() {
    let mut rng = SplitMix64::new(0x51_1287_0000_0001);
    let mut key_bytes = [0u8; KEY_BYTES];
    let mut pt_bytes = [0u8; BLOCK_BYTES];
    for i in 0..500usize {
        rng.fill(&mut key_bytes);
        rng.fill(&mut pt_bytes);
        let key = key_from_bytes(&key_bytes);
        let pt = block_from_bytes(&pt_bytes);

        let ct = encrypt_block(pt, &key);
        assert_eq!(decrypt_block(ct, &key), pt, "tam tur {i}");

        let rounds = i % (ROUNDS + 1);
        let ct_reduced = encrypt_block_reduced(pt, &key, rounds);
        assert_eq!(
            decrypt_block_reduced(ct_reduced, &key, rounds),
            pt,
            "indirgenmiş tur {rounds}, örnek {i}"
        );
    }
}

#[test]
fn avalanche_full_round_stats_are_reasonable_for_fixed_sample() {
    // Rust CLI `sl128 avalanche` ile aynı sabit örnek.
    let mut key_bytes = [0u8; KEY_BYTES];
    let mut pt_bytes = [0u8; BLOCK_BYTES];
    let mut rng = SplitMix64::new(0x5abe_1ab5_eed1_2345);
    rng.fill(&mut key_bytes);
    let mut rng = SplitMix64::new(0x0123_4567_89ab_cdef);
    rng.fill(&mut pt_bytes);
    let key = key_from_bytes(&key_bytes);
    let pt = block_from_bytes(&pt_bytes);

    let plain = avalanche_plaintext_full(&pt, &key);
    assert_eq!(plain.samples, 128);
    assert!(
        (61.0..=67.0).contains(&plain.mean),
        "plain mean {}",
        plain.mean
    );
    assert!(plain.std_dev < 10.0, "plain std {}", plain.std_dev);
    assert!(
        plain.min >= 40 && plain.max <= 90,
        "plain min/max {}/{}",
        plain.min,
        plain.max
    );

    let key_stats = avalanche_key_full(&pt, &key);
    assert_eq!(key_stats.samples, 256);
    assert!(
        (61.0..=67.0).contains(&key_stats.mean),
        "key mean {}",
        key_stats.mean
    );
    assert!(key_stats.std_dev < 10.0, "key std {}", key_stats.std_dev);
    assert!(
        key_stats.min >= 40 && key_stats.max <= 90,
        "key min/max {}/{}",
        key_stats.min,
        key_stats.max
    );

    let f = mix_f_avalanche(0x0123_4567, 0x89ab_cdef, 0x0fed_cba9);
    assert_eq!(f.samples, 32);
    assert!((13.0..=19.0).contains(&f.mean), "F mean {}", f.mean);
}

#[test]
fn avalanche_by_round_reaches_random_like_mean_quickly_but_not_proof() {
    let mut key_bytes = [0u8; KEY_BYTES];
    let mut pt_bytes = [0u8; BLOCK_BYTES];
    let mut rng = SplitMix64::new(0x5abe_1ab5_eed1_2345);
    rng.fill(&mut key_bytes);
    let mut rng = SplitMix64::new(0x0123_4567_89ab_cdef);
    rng.fill(&mut pt_bytes);
    let key = key_from_bytes(&key_bytes);
    let pt = block_from_bytes(&pt_bytes);

    let table = avalanche_plaintext_by_round(&pt, &key);
    assert_eq!(table.len(), ROUNDS);
    // İlk tur F'ye bağlı yayılım; düşük olması beklenir.
    assert!(table[0] < 32.0, "tur 1 ortalaması {}", table[0]);
    // 8. turdan sonra sabit örnekte ortalama 128-bit rastgele için 64 civarında.
    for (i, mean) in table.iter().enumerate().skip(7) {
        assert!(
            (60.5..=67.5).contains(mean),
            "tur {} ortalaması {}",
            i + 1,
            mean
        );
    }
    // Sonradan geri düşmemeli (bu örnekte); bu genel bir teorem değildir.
    assert!(table[ROUNDS - 1] > 60.0);
}

#[test]
fn key_schedule_has_no_unchanged_round_key_for_any_single_key_bit() {
    let key = [
        0x0123_4567u32,
        0x89ab_cdef,
        0x0f1e_2d3c,
        0x4b5a_6978,
        0x1357_9bdf,
        0x2468_ace0,
        0xdead_beef,
        0xcafe_babe,
    ];
    let base = expand_key(&key);
    let mut changed_total = 0u64;
    let mut all_round_keys_changed = 0usize;
    for bit in 0..256 {
        let mut key2 = key;
        key2[bit / 32] ^= 1u32 << (bit % 32);
        let ks2 = expand_key(&key2);
        assert_ne!(base, ks2);
        let mut all = true;
        for r in 0..ROUNDS {
            let distance = hamming_distance(&base.round_keys[r], &ks2.round_keys[r]);
            changed_total += distance as u64;
            if distance == 0 {
                all = false;
            }
        }
        changed_total += hamming_distance(&base.pre, &ks2.pre) as u64;
        changed_total += hamming_distance(&base.post, &ks2.post) as u64;
        if all {
            all_round_keys_changed += 1;
        }
    }
    assert_eq!(
        all_round_keys_changed, 256,
        "bazı anahtar bitleri bir tur anahtarını değiştirmiyor"
    );
    let mean = changed_total as f64 / 256.0;
    // 34 blok × 128 bit = 4352 bit; rastgele beklenen 2176. Geniş bir alt sınır.
    assert!(
        mean > 1500.0,
        "anahtar programı çığ ortalaması çok düşük: {mean}"
    );
}

#[test]
fn dependency_matrix_is_close_to_balanced_for_fixed_key() {
    let block = block_from_bytes(&[
        0x10, 0x32, 0x54, 0x76, 0x98, 0xba, 0xdc, 0xfe, 0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd,
        0xef,
    ]);
    let key = key_from_bytes(&[
        0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee,
        0xff, 0x0f, 0x1e, 0x2d, 0x3c, 0x4b, 0x5a, 0x69, 0x78, 0x87, 0x96, 0xa5, 0xb4, 0xc3, 0xd2,
        0xe1, 0xf0,
    ]);
    let dep = dependency_summary(&block, &key, 64, 0x1234_5678_9abc_def0);
    assert_eq!((dep.cells, dep.num_blocks), (128 * 128, 64));
    assert!((dep.mean - 0.5).abs() < 0.01, "ortalama {}", dep.mean);
    assert!((0.2..=0.8).contains(&dep.min), "min {}", dep.min);
    assert!((0.2..=0.8).contains(&dep.max), "max {}", dep.max);
    assert!(dep.std_dev < 0.08, "std {}", dep.std_dev);
    assert!(dep.below_40pct < 2000 && dep.above_60pct < 2000);
}

#[test]
fn mix_f_known_value_and_basic_sensitivity() {
    // F tek başına bir güvenlik iddiası değildir; sadece bilinen bir değer ve
    // girdi duyarlılığı için sabit test.
    let value = mix_f(0x0123_4567, 0x89ab_cdef, 0x0fed_cba9);
    assert_eq!(value, 0x57ff_2ccd);
    assert_ne!(value, mix_f(0x0123_4567 ^ 1, 0x89ab_cdef, 0x0fed_cba9));
    assert_ne!(value, mix_f(0x0123_4567, 0x89ab_cdef ^ 1, 0x0fed_cba9));
    assert_ne!(value, mix_f(0x0123_4567, 0x89ab_cdef, 0x0fed_cba9 ^ 1));
}
