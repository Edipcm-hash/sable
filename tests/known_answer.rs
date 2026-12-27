//! Deterministic known-answer tests for the container/AEAD framing path.
//!
//! The fixture uses a local SplitMix64 stream so the identity, per-file keys,
//! nonces and KEM randomness are byte-for-byte reproducible without a new
//! dependency. These are Sable-layer regression vectors; ACVP vector tests for
//! ML-KEM/ML-DSA continue to live in `tests/acvp.rs`.

use core::convert::Infallible;
use rand::{TryCryptoRng, TryRng};
use sable::container::{
    decrypt, encrypt_signed_with_rng, encrypt_with_rng, inspect, verify_signature, CHUNK_SIZE,
};
use sable::Identity;
use sha2::{Digest, Sha256};

const IDENTITY_SEED: u64 = 0x0123_4567_89AB_CDEF;
const ENCRYPT_SEED: u64 = 0x0F1E_2D3C_4B5A_6978;
const SIGN_SEED: u64 = 0xA5A5_5A5A_1234_5678;

const UNSIGNED_SMALL_SHA256: &str =
    "1a2354eb35b1bf0ed586a4906ebfcd8d76da8e993fb7cb4f6b73d8cb4c9b3159";
const UNSIGNED_BOUNDARY_SHA256: &str =
    "55a86069390223fa1382e76450eeb32981882e87fe0b97e1c118c6b2c2ce64b6";
// v1.2: ML-DSA imzaları hedged (rastgeleleştirilmiş) varyantla üretilir; seeded
// RNG sayesinde determinizm korunur ancak imza baytları v1.1'dekinden farklıdır.
// İmzasız KAT'lar değişmedi — tel biçimi aynıdır.
const SIGNED_SMALL_SHA256: &str =
    "4c799f3a4d8040bc532498a94de17d5a6fda285bd6b4e071129545f9a42320fa";

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64_inner(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

impl TryRng for SplitMix64 {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        Ok(self.next_u64_inner() as u32)
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        Ok(self.next_u64_inner())
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Self::Error> {
        for chunk in dest.chunks_mut(8) {
            let bytes = self.next_u64_inner().to_le_bytes();
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
        Ok(())
    }
}

impl TryCryptoRng for SplitMix64 {}

fn digest_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn check_kat(label: &str, bytes: &[u8], expected: &str) {
    let digest = digest_hex(bytes);
    assert_eq!(digest, expected, "{label}: deterministic container changed");
}

#[test]
fn deterministic_container_known_answer() {
    let mut id_rng = SplitMix64::new(IDENTITY_SEED);
    let identity = Identity::generate_with_rng(&mut id_rng).unwrap();
    let recipient = identity.recipient_public();
    let signer_public = identity.signer_public().unwrap();
    let recipient_id = recipient.recipient_id_hex();

    let small = b"sable-vB-0.2 deterministic container KAT\n";

    let mut enc_rng = SplitMix64::new(ENCRYPT_SEED);
    let mut unsigned_small = Vec::new();
    encrypt_with_rng(
        &mut &small[..],
        &mut unsigned_small,
        std::slice::from_ref(&recipient),
        &mut enc_rng,
    )
    .unwrap();
    check_kat("unsigned-small", &unsigned_small, UNSIGNED_SMALL_SHA256);
    let header = inspect(&mut &unsigned_small[..]).unwrap();
    assert_eq!(header.version, 1);
    assert_eq!(header.recipients.len(), 1);
    assert_eq!(header.recipients[0].recipient_id_hex, recipient_id);
    let mut recovered = Vec::new();
    decrypt(&mut &unsigned_small[..], &mut recovered, &identity).unwrap();
    assert_eq!(recovered, small);

    let boundary: Vec<u8> = (0..(CHUNK_SIZE as usize + 1))
        .map(|i| (i.wrapping_mul(37).wrapping_add(11) % 251) as u8)
        .collect();
    let mut enc_rng = SplitMix64::new(ENCRYPT_SEED ^ 0x1);
    let mut unsigned_boundary = Vec::new();
    encrypt_with_rng(
        &mut &boundary[..],
        &mut unsigned_boundary,
        std::slice::from_ref(&recipient),
        &mut enc_rng,
    )
    .unwrap();
    check_kat(
        "unsigned-boundary",
        &unsigned_boundary,
        UNSIGNED_BOUNDARY_SHA256,
    );
    let header = inspect(&mut &unsigned_boundary[..]).unwrap();
    assert_eq!(header.version, 1);
    let mut recovered = Vec::new();
    decrypt(&mut &unsigned_boundary[..], &mut recovered, &identity).unwrap();
    assert_eq!(recovered, boundary);

    let mut sign_rng = SplitMix64::new(SIGN_SEED);
    let mut signed_small = Vec::new();
    encrypt_signed_with_rng(
        &mut &small[..],
        &mut signed_small,
        std::slice::from_ref(&recipient),
        identity.signing_identity().unwrap(),
        &mut sign_rng,
    )
    .unwrap();
    check_kat("signed-small", &signed_small, SIGNED_SMALL_SHA256);
    let header = inspect(&mut &signed_small[..]).unwrap();
    assert_eq!(header.version, 2);
    assert_eq!(
        verify_signature(&mut &signed_small[..]).unwrap(),
        signer_public
    );

    let mut recovered = Vec::new();
    decrypt(&mut &signed_small[..], &mut recovered, &identity).unwrap();
    assert_eq!(recovered, small);
}
