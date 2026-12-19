//! SL-128 v0.1 analiz ve test vektörü CLI'si.
//!
//! Bu araç bir kripto ürünü değildir; yalnızca araştırma ölçümleri ve KAT
//! vektörleri üretir.

use std::env;
use std::process::ExitCode;

use sl128::analysis::{
    avalanche_key_full, avalanche_key_schedule, avalanche_plaintext_by_round,
    avalanche_plaintext_full, mix_f_avalanche,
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
