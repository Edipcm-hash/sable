//! SL-128 v0.2 için ampirik "integral benzeri" denge taraması (araştırma).
//!
//! Belirli bir kelimenin alt/üst `k` bitini 2^k değerin tamamı üzerinde değiştirip,
//! r tur sonrası çıktı kelimelerinin XOR toplamını hesaplar. Bir kelimenin XOR
//! toplamı sıfırsa o kelime (bu yapı üzerinde) dengelidir. Rastgele bir fonksiyonda
//! 32-bit kelime için olasılık 2^-32'dir; gürültüyle karışmaması için birden çok
//! yapı ve tur denenir.
//!
//! Bu bir division-property ispatı DEĞİLDİR; yalnızca seçilen yapılar üzerinde
//! ampirik bir taramadır. Kullanım:
//!     cargo run --release --offline --example integral_probe

use sl128::{
    block_from_bytes, encrypt_block_reduced_with_schedule, expand_key, key_from_bytes, BLOCK_BYTES,
    KEY_BYTES, ROUNDS,
};

fn xor_into(dst: &mut [u32; 4], src: &[u32; 4]) {
    for i in 0..4 {
        dst[i] ^= src[i];
    }
}

fn main() {
    // Deterministik, basit bir anahtar ve taban düz metin (yapısal deney için yeterli).
    let mut key_bytes = [0u8; KEY_BYTES];
    for (i, b) in key_bytes.iter_mut().enumerate() {
        *b = i as u8;
    }
    let key = key_from_bytes(&key_bytes);
    let schedule = expand_key(&key);

    let mut base_bytes = [0u8; BLOCK_BYTES];
    for (i, b) in base_bytes.iter_mut().enumerate() {
        *b = 0x10u8.wrapping_add(i as u8);
    }
    let base = block_from_bytes(&base_bytes);

    // (değişen kelime, bit sayısı, alt_mı) — alt 16, üst 16 ve tam 20 bit.
    let mut structures: Vec<(usize, u32, bool)> = Vec::new();
    for word in 0..4 {
        structures.push((word, 16, true));
        structures.push((word, 16, false));
    }
    for word in 0..4 {
        structures.push((word, 20, true));
    }

    let max_rounds = ROUNDS.min(10);
    let mut any_balanced = vec![false; max_rounds];
    for &(word, bits, low) in &structures {
        let mask: u32 = if bits == 32 {
            u32::MAX
        } else {
            (1u32 << bits) - 1
        };
        let total: u64 = 1u64 << bits;
        let mut sums = vec![[0u32; 4]; max_rounds];
        let mut first = vec![[0u32; 4]; max_rounds];
        let mut varies = vec![[false; 4]; max_rounds];
        for value in 0..total {
            let value = value as u32;
            let mut block = base;
            if low {
                block[word] = (block[word] & !mask) | (value & mask);
            } else {
                let shift = 32 - bits;
                block[word] = (block[word] & mask) | ((value & mask) << shift);
            }
            // Her tur için ayrı çağrı: r=1..=max_rounds durumlarını topla.
            for r in 1..=max_rounds {
                let out = encrypt_block_reduced_with_schedule(block, &schedule, r);
                xor_into(&mut sums[r - 1], &out);
                if value == 0 {
                    first[r - 1] = out;
                } else {
                    for i in 0..4 {
                        if out[i] != first[r - 1][i] {
                            varies[r - 1][i] = true;
                        }
                    }
                }
            }
        }
        let label = if low { "alt" } else { "üst" };
        let mut balanced_words: Vec<String> = Vec::new();
        let mut trivial_constant: Vec<String> = Vec::new();
        for (r, sum) in sums.iter().enumerate() {
            let nonconstant_balanced: Vec<usize> =
                (0..4).filter(|&i| sum[i] == 0 && varies[r][i]).collect();
            let constant_balanced: Vec<usize> =
                (0..4).filter(|&i| sum[i] == 0 && !varies[r][i]).collect();
            if !nonconstant_balanced.is_empty() {
                any_balanced[r] = true;
                balanced_words.push(format!(
                    "r={} NONCONSTANT {:?}",
                    r + 1,
                    nonconstant_balanced
                ));
            }
            if !constant_balanced.is_empty() {
                trivial_constant.push(format!("r={} sabit {:?}", r + 1, constant_balanced));
            }
        }
        println!(
            "kelime x{} {label} {bits} bit (2^{bits} = {total} girdi): {}",
            word,
            if balanced_words.is_empty() {
                "dengeli (sabit olmayan) kelime yok".to_string()
            } else {
                balanced_words.join("; ")
            }
        );
        if !trivial_constant.is_empty() {
            println!(
                "  (sabit kaldığı için XOR'u önemsizce sıfır olan kelimeler: {})",
                trivial_constant.join("; ")
            );
        }
    }

    println!("\nÖzet: en az bir SABİT OLMAYAN dengeli kelime gözlenen turlar (1..={max_rounds}):");
    for (r, flag) in any_balanced.iter().enumerate() {
        if *flag {
            println!("  tur {}", r + 1);
        }
    }
    println!(
        "Not: Rastgele bir fonksiyonda 2^16 veya 2^20 girdilik bir yapıda bir 32-bit \
         çıktı kelimesinin (sabit olmayan ve) XOR toplamının sıfır olma olasılığı ~2^-32'dir; \
         yine de bu tarama division-property ispatı değildir ve yalnızca seçilen yapıları kapsar."
    );
}
