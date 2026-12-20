//! Deterministic robustness checks for untrusted container/header/public-key input.
//!
//! These tests are a fast regression net; they do not replace coverage-guided fuzzing
//! under `fuzz/`.

use sable::container::{decrypt_with_info, encrypt_signed, inspect, verify_signature};
use sable::identity::{Identity, RecipientPublic};
use sable::signing::SignerPublic;

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(len);
        while out.len() < len {
            out.extend_from_slice(&self.next_u64().to_le_bytes());
        }
        out.truncate(len);
        out
    }
}

fn mutate(valid: &[u8], rng: &mut Rng) -> Vec<u8> {
    let mut out = valid.to_vec();
    match rng.next_u64() % 7 {
        0 => {
            if !out.is_empty() {
                let index = rng.below(out.len());
                out[index] ^= 1u8 << (rng.below(8));
            }
        }
        1 => {
            let len = rng.below(out.len() + 1);
            out.truncate(len);
        }
        2 => {
            let pos = rng.below(out.len() + 1);
            let byte = (rng.next_u64() & 0xff) as u8;
            out.insert(pos, byte);
        }
        3 => {
            if !out.is_empty() {
                let pos = rng.below(out.len());
                out.remove(pos);
            }
        }
        4 => {
            let start = rng.below(valid.len());
            let len = rng.below(valid.len() - start + 1);
            let pos = rng.below(out.len() + 1);
            out.splice(pos..pos, valid[start..start + len].iter().copied());
        }
        5 => {
            for _ in 0..4 {
                if !out.is_empty() {
                    let index = rng.below(out.len());
                    out[index] = (rng.next_u64() & 0xff) as u8;
                }
            }
        }
        _ => out.clear(),
    }
    out
}

#[test]
fn random_and_mutated_inputs_never_panic() {
    let alice = Identity::generate().unwrap();
    let signer = alice.signing_identity().unwrap();
    let mut valid = Vec::new();
    encrypt_signed(
        &mut &b"robustness fixture payload"[..],
        &mut valid,
        &[alice.recipient_public()],
        signer,
    )
    .unwrap();

    let mut rng = Rng(0x5A17_2026_0D15_EA5E);
    for _ in 0..1500 {
        let input = mutate(&valid, &mut rng);
        let mut cursor = &input[..];
        let _ = inspect(&mut cursor);
        let _ = verify_signature(&mut &input[..]);
        let mut sink = Vec::new();
        let _ = decrypt_with_info(&mut &input[..], &mut sink, &alice);
    }

    for len in 0..600 {
        let bytes = rng.bytes(len);
        let mut cursor = &bytes[..];
        let _ = inspect(&mut cursor);
        let _ = verify_signature(&mut &bytes[..]);
        let _ = decrypt_with_info(&mut &bytes[..], &mut std::io::sink(), &alice);
    }
}

#[test]
fn malformed_public_key_text_never_panics() {
    let mut rng = Rng(0xD1CE_2026_AC45_0001);
    let alphabet = b"sable-pub-v1:sable-sign-pub-v1:0123456789abcdefABCDEF \n\t";
    for _ in 0..2000 {
        let len = rng.below(256);
        let mut text = String::new();
        for _ in 0..len {
            let index = rng.below(alphabet.len());
            text.push(alphabet[index] as char);
        }
        let _ = RecipientPublic::decode_text(&text);
        let _ = SignerPublic::decode_text(&text);
    }
    for len in [0usize, 1, 2, 31, 32, 33, 1184, 1216, 1952, 1984, 4096] {
        let bytes = rng.bytes(len);
        let _ = RecipientPublic::from_bytes(&bytes);
        let _ = SignerPublic::from_bytes(&bytes);
        let text = String::from_utf8_lossy(&bytes);
        let _ = RecipientPublic::decode_text(&text);
        let _ = SignerPublic::decode_text(&text);
    }
}
