//! SL-128 v0.1 analiz ve test vektörü CLI'si.
//!
//! Bu araç bir kripto ürünü değildir; yalnızca araştırma ölçümleri ve KAT
//! vektörleri üretir.

use std::env;
use std::process::ExitCode;

use sl128::analysis::{
    avalanche_key_full, avalanche_key_schedule, avalanche_plaintext_by_round,
    avalanche_plaintext_full, dependency_summary, mix_f_avalanche,
};
use sl128::{
    block_from_bytes, block_to_bytes, decrypt_block, encrypt_block, key_from_bytes, BLOCK_BYTES,
    KEY_BYTES, ROUNDS,
};

const USAGE: &str = "\
SL-128 v0.1 — Sable Lab araştırma şifresi (ÜRETİM DIŞI, güvenlik iddiası yok)

Kullanım:
  sl128 kat         Sabit anahtar/düz metin/şifreli metin vektörlerini yazdırır
  sl128 avalanche   Tam turlu düz metin ve anahtar çığ istatistiklerini ölçer
  sl128 survey      Çok örnekli çığ, tur ortalaması ve bit etki matrisi özeti
  sl128 rounds      Tur sayısına göre ortalama çığ (Hamming uzaklığı) tablosu
  sl128 selftest    Deterministik tersinirlik turu çalıştırır
  sl128 help        Bu metni yazdırır
";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("kat") => {
            print_kat();
            ExitCode::SUCCESS
        }
        Some("avalanche") => {
            print_avalanche();
            ExitCode::SUCCESS
        }
        Some("rounds") => {
            print_rounds();
            ExitCode::SUCCESS
        }
        Some("survey") => {
            print_survey();
            ExitCode::SUCCESS
        }
        Some("selftest") => {
            if selftest() {
                println!("selftest: OK");
                ExitCode::SUCCESS
            } else {
                println!("selftest: BAŞARISIZ");
                ExitCode::FAILURE
            }
        }
        None | Some("help") | Some("--help") | Some("-h") => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("bilinmeyen komut: {other}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

fn hex_to_bytes(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let value = |c: u8| -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            b'A'..=b'F' => Some(c - b'A' + 10),
            _ => None,
        }
    };
    for pair in bytes.as_chunks::<2>().0 {
        out.push((value(pair[0])? << 4) | value(pair[1])?);
    }
    Some(out)
}

/// SplitMix64: yalnızca test örnekleri üretmek için; kriptografik amaç yoktur.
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

fn fixture_fill(seed: u64, out: &mut [u8]) {
    let mut rng = SplitMix64::new(seed);
    rng.fill(out);
}

/// Test vektörleri: (ad, 256-bit anahtar baytları, 128-bit düz metin baytları).
fn kat_cases() -> Vec<(&'static str, [u8; KEY_BYTES], [u8; BLOCK_BYTES])> {
    let mut cases: Vec<(&'static str, [u8; KEY_BYTES], [u8; BLOCK_BYTES])> = Vec::new();

    let zero_key = [0u8; KEY_BYTES];
    let zero_pt = [0u8; BLOCK_BYTES];
    let mut seq_key = [0u8; KEY_BYTES];
    for (i, b) in seq_key.iter_mut().enumerate() {
        *b = i as u8;
    }
    let mut seq_pt = [0u8; BLOCK_BYTES];
    for (i, b) in seq_pt.iter_mut().enumerate() {
        *b = i as u8;
    }

    cases.push(("zero-key_zero-pt", zero_key, zero_pt));
    cases.push(("zero-key_seq-pt", zero_key, seq_pt));
    cases.push(("seq-key_zero-pt", seq_key, zero_pt));
    cases.push(("seq-key_seq-pt", seq_key, seq_pt));
    cases.push(("all-ff", [0xff; KEY_BYTES], [0xff; BLOCK_BYTES]));

    for i in 0..4u64 {
        let mut key = [0u8; KEY_BYTES];
        let mut pt = [0u8; BLOCK_BYTES];
        let mut rng = SplitMix64::new(0x534c_3132_382d_7631u64.wrapping_add(i));
        rng.fill(&mut key);
        rng.fill(&mut pt);
        let name: &'static str = match i {
            0 => "splitmix-0",
            1 => "splitmix-1",
            2 => "splitmix-2",
            _ => "splitmix-3",
        };
        cases.push((name, key, pt));
    }
    cases
}

fn print_kat() {
    println!("# SL-128 v0.1 — bilinen-cevap test vektörleri (Sable Lab, ARAŞTIRMA, ÜRETİM DIŞI)");
    println!("# Blok: 128 bit, anahtar: 256 bit, tur: {ROUNDS}");
    println!("# Bayt sırası: little-endian kelime kodlaması; hex küçük harf.");
    println!("# Biçim: key=<64 hex> pt=<32 hex> ct=<32 hex>");
    for (name, key_bytes, pt_bytes) in kat_cases() {
        let key = key_from_bytes(&key_bytes);
        let pt = block_from_bytes(&pt_bytes);
        let ct = encrypt_block(pt, &key);
        let check = decrypt_block(ct, &key);
        assert_eq!(check, pt, "KAT {name}: tersinirlik başarısız");
        println!(
            "case={name} key={} pt={} ct={}",
            to_hex(&key_bytes),
            to_hex(&pt_bytes),
            to_hex(&block_to_bytes(&ct))
        );
    }
}

fn sample_pair(index: u64) -> (sl128::Block, sl128::Key) {
    let mut key_bytes = [0u8; KEY_BYTES];
    let mut pt_bytes = [0u8; BLOCK_BYTES];
    fixture_fill(0x51ab_1e00_0000_0000u64.wrapping_add(index), &mut key_bytes);
    fixture_fill(0x51ab_1e00_8000_0000u64.wrapping_add(index), &mut pt_bytes);
    (block_from_bytes(&pt_bytes), key_from_bytes(&key_bytes))
}

fn print_survey() {
    const PLAIN_SAMPLES: u64 = 32;
    const KEY_SAMPLES: u64 = 8;
    const DEP_BLOCKS: u32 = 64;

    let mut plain_means = Vec::with_capacity(PLAIN_SAMPLES as usize);
    let mut plain_pooled_min = u32::MAX;
    let mut plain_pooled_max = 0u32;
    let mut round_sums = vec![0.0f64; ROUNDS];
    for i in 0..PLAIN_SAMPLES {
        let (block, key) = sample_pair(i);
        let stats = avalanche_plaintext_full(&block, &key);
        plain_means.push(stats.mean);
        plain_pooled_min = plain_pooled_min.min(stats.min);
        plain_pooled_max = plain_pooled_max.max(stats.max);
        let table = avalanche_plaintext_by_round(&block, &key);
        for (sum, value) in round_sums.iter_mut().zip(table.iter()) {
            *sum += value;
        }
    }
    let plain_avg = plain_means.iter().sum::<f64>() / plain_means.len() as f64;
    let plain_min = plain_means.iter().copied().fold(f64::INFINITY, f64::min);
    let plain_max = plain_means
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    let plain_sd = (plain_means
        .iter()
        .map(|m| (m - plain_avg).powi(2))
        .sum::<f64>()
        / plain_means.len() as f64)
        .sqrt();

    let mut key_means = Vec::with_capacity(KEY_SAMPLES as usize);
    let mut key_min = u32::MAX;
    let mut key_max = 0u32;
    for i in 0..KEY_SAMPLES {
        let (block, key) = sample_pair(10_000 + i);
        let stats = avalanche_key_full(&block, &key);
        key_means.push(stats.mean);
        key_min = key_min.min(stats.min);
        key_max = key_max.max(stats.max);
    }
    let key_avg = key_means.iter().sum::<f64>() / key_means.len() as f64;
    let key_mean_min = key_means.iter().copied().fold(f64::INFINITY, f64::min);
    let key_mean_max = key_means.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    println!("SL-128 v0.1 — çok örnekli istatistiksel survey (deterministik, araştırma amaçlı)");
    println!(
        "düz metin çığ, {PLAIN_SAMPLES} rastgele anahtar/blok: örnek ortalamaları ort={:.3} min={:.3} max={:.3} std={:.3}; tüm bitlerin min/max={}/{}",
        plain_avg, plain_min, plain_max, plain_sd, plain_pooled_min, plain_pooled_max
    );
    println!(
        "anahtar çığ, {KEY_SAMPLES} rastgele anahtar/blok: örnek ortalamaları ort={:.3} min={:.3} max={:.3}; tüm bitlerin min/max={}/{}",
        key_avg, key_mean_min, key_mean_max, key_min, key_max
    );
    println!("tur ortalaması ({PLAIN_SAMPLES} örnek):");
    print!("  ");
    for (i, sum) in round_sums.iter().enumerate() {
        print!("{}={:.3} ", i + 1, sum / PLAIN_SAMPLES as f64);
        if (i + 1) % 8 == 0 {
            println!();
            if i + 1 < ROUNDS {
                print!("  ");
            }
        }
    }

    let (block, key) = sample_pair(20_000);
    let dep = dependency_summary(&block, &key, DEP_BLOCKS, 0x5abe_1e00_1234_5678);
    println!(
        "bit etki matrisi (1 sabit anahtar, {DEP_BLOCKS} rastgele blok, {} hücre): ort={:.4} min={:.4} max={:.4} std={:.4}; <0.40: {} hücre, >0.60: {} hücre",
        dep.cells, dep.mean, dep.min, dep.max, dep.std_dev, dep.below_40pct, dep.above_60pct
    );
    println!("Not: Rastgele görünüm / iyi çığ güvenlik kanıtı değildir.");
}

fn sample_block_and_key() -> (sl128::Block, sl128::Key) {
    let mut key_bytes = [0u8; KEY_BYTES];
    let mut pt_bytes = [0u8; BLOCK_BYTES];
    fixture_fill(0x5abe_1ab5_eed1_2345, &mut key_bytes);
    fixture_fill(0x0123_4567_89ab_cdef, &mut pt_bytes);
    (block_from_bytes(&pt_bytes), key_from_bytes(&key_bytes))
}

fn print_avalanche() {
    let (block, key) = sample_block_and_key();
    let plaintext_stats = avalanche_plaintext_full(&block, &key);
    let key_stats = avalanche_key_full(&block, &key);
    let schedule_stats = avalanche_key_schedule(&key);
    let f_stats = mix_f_avalanche(0x0123_4567, 0x89ab_cdef, 0x0fed_cba9);

    println!("SL-128 v0.1 — çığ (avalanche) ölçümü; beklenen ortalama 128-bit çıktıda 64 bit");
    println!(
        "düz metin 1-bit çevirme : örnek={} min={} max={} ortalama={:.3} std={:.3}",
        plaintext_stats.samples,
        plaintext_stats.min,
        plaintext_stats.max,
        plaintext_stats.mean,
        plaintext_stats.std_dev
    );
    println!(
        "anahtar 1-bit çevirme   : örnek={} min={} max={} ortalama={:.3} std={:.3}",
        key_stats.samples, key_stats.min, key_stats.max, key_stats.mean, key_stats.std_dev
    );
    println!(
        "anahtar programı (34 blok, 4352 bit; beklenen 2176): örnek={} min={} max={} ortalama={:.3} std={:.3}",
        schedule_stats.samples,
        schedule_stats.min,
        schedule_stats.max,
        schedule_stats.mean,
        schedule_stats.std_dev
    );
    println!(
        "F (32-bit çıktı, beklenen 16): örnek={} min={} max={} ortalama={:.3} std={:.3}",
        f_stats.samples, f_stats.min, f_stats.max, f_stats.mean, f_stats.std_dev
    );
    println!();
    println!(
        "Örnek anahtar (hex): {}",
        to_hex(&sl128::key_to_bytes(&key))
    );
    println!(
        "Örnek düz metin   : {}",
        to_hex(&sl128::block_to_bytes(&block))
    );
    println!("Not: Bu istatistikler güvenlik kanıtı değildir.");
}

fn print_rounds() {
    let (block, key) = sample_block_and_key();
    let table = avalanche_plaintext_by_round(&block, &key);
    println!("SL-128 v0.1 — düz metin tek-bit çevirmede tur bazlı ortalama Hamming uzaklığı");
    println!("(128 bit çıktı; rastgele için beklenen 64.0; son beyazlatma hariç)");
    println!("tur   ortalama");
    for (i, value) in table.iter().enumerate() {
        println!("{:>3}   {:>8.3}", i + 1, value);
    }
}

fn selftest() -> bool {
    let mut rng = SplitMix64::new(0x5e1f_7e57_1234_5678);
    let mut key_bytes = [0u8; KEY_BYTES];
    let mut block_bytes = [0u8; BLOCK_BYTES];
    let mut ok = true;
    for _ in 0..200 {
        rng.fill(&mut key_bytes);
        rng.fill(&mut block_bytes);
        let key = key_from_bytes(&key_bytes);
        let block = block_from_bytes(&block_bytes);
        let cipher = encrypt_block(block, &key);
        if decrypt_block(cipher, &key) != block {
            ok = false;
            break;
        }
    }
    // Hex yardımcıları beklenen değerlerle sınırlı olarak ayrıca sınanır.
    let hex = to_hex(&[0x00, 0x0f, 0xa5, 0xff]);
    if hex != "000fa5ff" || hex_to_bytes(&hex) != Some(vec![0x00, 0x0f, 0xa5, 0xff]) {
        ok = false;
    }
    ok
}
