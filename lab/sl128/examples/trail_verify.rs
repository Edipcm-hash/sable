//! CASCADA'nın 3-turlu SL-128 **v0.1** aday karakteristiğini ampirik olarak sınar.
//!
//! > **TARİHSEL NOT:** Bu aday SL-128 v0.1 için bulunmuştu; v0.2'de tur sabiti
//! > üreticisi değişti. v0.2 için 3-tur araması yeniden yapılmadı. Bu örnek,
//! > v0.1 adayının neden ampirik doğrulama gerektirdiğini gösteren bir kayıttır;
//! > v0.2 hakkında bir iddia değildir. 2^32 örnekte 0 eşleşme (beklenen ≈51.5).
//!
//! Aday (sabit anahtar = CLI `avalanche` örnek anahtarı):
//!   Δin  = (0x80000000, 0, 0, 0)
//!   Δout = (0, 0x80000000, 0x004007c0, 0x02040204)   (3 tur; son beyazlatma XOR
//!   sabiti farkı değiştirmez)
//! CASCADA ağırlık tahmini 26.313'tür; model hatası >0 olduğundan teorik olasılık
//! kesin değildir. Bu örnek rastgele düz metin çiftleriyle gerçek sıklığı ölçer.
//!
//! Kullanım:
//!   cargo run --release --offline --example trail_verify            # 2^28 örnek
//!   cargo run --release --offline --example trail_verify -- 1073741824

use sl128::{
    block_from_bytes, encrypt_block_reduced_with_schedule, expand_key, key_from_bytes, Block,
    KeySchedule, BLOCK_BYTES, KEY_BYTES,
};

const KEY_HEX: &str = "5e8dc401bc9d76880c87200a5ed1dbc61ad0e2c9bb9c96bdcd302f9e0f69e31c";
const DELTA_IN: Block = [0x8000_0000, 0, 0, 0];
const DELTA_OUT: Block = [0, 0x8000_0000, 0x0040_07c0, 0x0204_0204];
const ROUNDS: usize = 3;

fn from_hex(s: &str) -> Vec<u8> {
    fn val(c: u8) -> u8 {
        match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            b'A'..=b'F' => c - b'A' + 10,
            _ => panic!("geçersiz hex"),
        }
    }
    s.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| (val(pair[0]) << 4) | val(pair[1]))
        .collect()
}

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

fn main() {
    let key_bytes: [u8; KEY_BYTES] = from_hex(KEY_HEX).try_into().expect("anahtar uzunluğu");
    let key = key_from_bytes(&key_bytes);
    let schedule: KeySchedule = expand_key(&key);

    let samples: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1u64 << 28);
    let mut rng = SplitMix64 {
        state: 0x1234_5678_9ABC_DEF0,
    };
    let mut matches: u64 = 0;

    for _ in 0..samples {
        let mut raw = [0u8; BLOCK_BYTES];
        raw[..8].copy_from_slice(&rng.next_u64().to_le_bytes());
        raw[8..].copy_from_slice(&rng.next_u64().to_le_bytes());
        let p = block_from_bytes(&raw);
        let mut p2 = p;
        for i in 0..4 {
            p2[i] ^= DELTA_IN[i];
        }
        let c1 = encrypt_block_reduced_with_schedule(p, &schedule, ROUNDS);
        let c2 = encrypt_block_reduced_with_schedule(p2, &schedule, ROUNDS);
        if (0..4).all(|i| (c1[i] ^ c2[i]) == DELTA_OUT[i]) {
            matches += 1;
        }
    }

    let p_hat = matches as f64 / samples as f64;
    let log2_hat = if matches > 0 {
        (matches as f64).log2() - (samples as f64).log2()
    } else {
        f64::NEG_INFINITY
    };
    println!(
        "3-tur adayı: örnek={samples}, eşleşme={matches}, p̂={p_hat:.3e}, log2(p̂)≈{log2_hat:.2}"
    );
    println!(
        "CASCADA ağırlık tahmini 26.3126 -> beklenen p≈2^-26.31 = {:.3e}; beklenen eşleşme≈{:.1}",
        2f64.powf(-26.3126),
        samples as f64 * 2f64.powf(-26.3126)
    );
    println!("Not: Tek anahtar, sınırlı örnek; negatif sonuç karakteristiği kesin çürütmez.");
}
