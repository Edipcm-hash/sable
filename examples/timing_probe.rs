//! Exploratory DudeCT timing probes for the constant-time building blocks Sable uses.
//!
//! Run:
//!     cargo run --release --example timing_probe -- --filter x25519
//!     cargo run --release --example timing_probe -- --filter mlkem
//!     cargo run --release --example timing_probe -- --filter aes256gcm
//!     cargo run --release --example timing_probe -- --filter ed25519
//!
//! DudeCT measures two chosen input distributions. A small t-value is not a proof
//! of constant-time behavior, and these probes are not a complete side-channel
//! audit. Results depend on the machine, operating system, compiler and build.

use std::hint::black_box;

use aes_gcm::aead::inout::InOutBuf;
use aes_gcm::aead::AeadInOut;
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use dudect_bencher::rand::{Rng, RngExt};
use dudect_bencher::{ctbench_main, BenchRng, Class, CtRunner};
use ed25519_dalek::{Signature as EdSignature, Signer, SigningKey as EdSigningKey};
use hkdf::Hkdf;
use ml_kem::kem::{Decapsulate, Encapsulate};
use ml_kem::{Ciphertext, Kem, MlKem768};
use sha2::Sha256;
use x25519_dalek::{x25519, X25519_BASEPOINT_BYTES};

/// Time X25519 for random scalars whose bit 3 is either clear (Left) or set (Right).
/// The scalar is clamped by X25519; this probe looks for a timing difference between
/// two scalar bit patterns while the basepoint stays fixed.
fn x25519_scalar_bit3(runner: &mut CtRunner, rng: &mut BenchRng) {
    let mut inputs = Vec::with_capacity(50_000);
    let mut classes = Vec::with_capacity(50_000);
    for _ in 0..50_000 {
        let mut secret = [0u8; 32];
        rng.fill_bytes(&mut secret);
        if rng.random::<bool>() {
            secret[0] &= !(1 << 3);
            classes.push(Class::Left);
        } else {
            secret[0] |= 1 << 3;
            classes.push(Class::Right);
        }
        inputs.push(secret);
    }
    for (secret, class) in inputs.into_iter().zip(classes) {
        runner.run_one(class, || {
            let out = x25519(black_box(secret), X25519_BASEPOINT_BYTES);
            black_box(out);
        });
    }
}

/// Time ML-KEM-768 decapsulation for a valid ciphertext (Left) versus a
/// ciphertext with one bit flipped (Right, implicit-rejection path).
fn mlkem_decapsulation_valid_vs_invalid(runner: &mut CtRunner, rng: &mut BenchRng) {
    // ml-kem 0.3.x, rand_core 0.10 sınırını ister; dudect-bencher rand 0.10'u
    // yeniden dışa aktarır ve rand_core::UnwrapErr, SysRng'i infallible sınıra
    // uyarlar (kem crate'inin kendi iç kullanımıyla aynı yol).
    let mut os_rng = rand_core::UnwrapErr(dudect_bencher::rand::rngs::SysRng);
    let (dk, ek) = MlKem768::generate_keypair_from_rng(&mut os_rng);
    let (valid_ct, _shared) = ek.encapsulate_with_rng(&mut os_rng);
    let mut invalid_raw: [u8; 1088] = valid_ct
        .as_slice()
        .try_into()
        .expect("unexpected ML-KEM ciphertext length");
    let valid_raw: [u8; 1088] = valid_ct.as_slice().try_into().unwrap();
    invalid_raw[0] ^= 0x01;
    let valid: Ciphertext<MlKem768> = valid_raw.as_slice().try_into().unwrap();
    let invalid: Ciphertext<MlKem768> = invalid_raw.as_slice().try_into().unwrap();

    let mut inputs = Vec::with_capacity(20_000);
    let mut classes = Vec::with_capacity(20_000);
    for _ in 0..20_000 {
        if rng.random::<bool>() {
            inputs.push(valid);
            classes.push(Class::Left);
        } else {
            inputs.push(invalid);
            classes.push(Class::Right);
        }
    }
    for (ciphertext, class) in inputs.into_iter().zip(classes) {
        runner.run_one(class, || {
            let shared = dk.decapsulate(&ciphertext);
            black_box(shared);
        });
    }
}

/// Time AES-256-GCM decryption with a valid tag (Left) versus a tag with one bit
/// flipped (Right). The ciphertext and AAD are fixed; only the authentication tag
/// differs. This is an exploratory probe of the AEAD path, not a proof.
fn aes256gcm_tag_valid_vs_invalid(runner: &mut CtRunner, rng: &mut BenchRng) {
    let cipher = Aes256Gcm::new_from_slice(&[0x42u8; 32]).expect("AES-256 key");
    let nonce = [0x11u8; 12];
    let aad = b"sable/timing-probe/aead";
    let mut sealed = vec![0x5Au8; 64];
    let tag = cipher
        .encrypt_inout_detached(&Nonce::from(nonce), aad, InOutBuf::from(&mut sealed[..]))
        .expect("encrypt probe");
    let mut invalid = tag;
    invalid[0] ^= 0x01;

    let mut inputs = Vec::with_capacity(20_000);
    let mut classes = Vec::with_capacity(20_000);
    for _ in 0..20_000 {
        if rng.random::<bool>() {
            inputs.push(tag);
            classes.push(Class::Left);
        } else {
            inputs.push(invalid);
            classes.push(Class::Right);
        }
    }
    for (tag, class) in inputs.into_iter().zip(classes) {
        runner.run_one(class, || {
            let mut buffer = sealed.clone();
            let result = cipher.decrypt_inout_detached(
                &Nonce::from(nonce),
                aad,
                InOutBuf::from(&mut buffer[..]),
                &tag,
            );
            black_box(result.is_ok());
        });
    }
}

/// Time Ed25519 verification for a valid signature (Left) versus a signature with
/// one bit flipped (Right). The message and key are fixed. Exploratory only.
fn ed25519_verify_valid_vs_invalid(runner: &mut CtRunner, rng: &mut BenchRng) {
    let signing = EdSigningKey::from_bytes(&[0x24u8; 32]);
    let message = b"sable/timing-probe/ed25519";
    let valid = signing.sign(message);
    let mut invalid_bytes = valid.to_bytes();
    invalid_bytes[0] ^= 0x01;
    let invalid = EdSignature::from_bytes(&invalid_bytes);
    let verifying = signing.verifying_key();

    let mut inputs = Vec::with_capacity(20_000);
    let mut classes = Vec::with_capacity(20_000);
    for _ in 0..20_000 {
        if rng.random::<bool>() {
            inputs.push(valid);
            classes.push(Class::Left);
        } else {
            inputs.push(invalid);
            classes.push(Class::Right);
        }
    }
    for (signature, class) in inputs.into_iter().zip(classes) {
        runner.run_one(class, || {
            let ok = verifying
                .verify_strict(black_box(message), black_box(&signature))
                .is_ok();
            black_box(ok);
        });
    }
}

/// Time AES-256-GCM encryption with two fixed keys whose first bit differs
/// (Left: bit clear, Right: bit set). The plaintext is fixed and public.
fn aes256gcm_key_bit(runner: &mut CtRunner, rng: &mut BenchRng) {
    let plaintext = [0x5Au8; 64];
    let nonce = [0x11u8; 12];
    let aad = b"sable/timing-probe/key-bit";
    let mut key_left = [0x42u8; 32];
    let mut key_right = key_left;
    key_left[0] &= !1;
    key_right[0] |= 1;
    let left = Aes256Gcm::new_from_slice(&key_left).expect("AES-256 key");
    let right = Aes256Gcm::new_from_slice(&key_right).expect("AES-256 key");
    for _ in 0..20_000 {
        let use_left = rng.random::<bool>();
        let class = if use_left { Class::Left } else { Class::Right };
        runner.run_one(class, || {
            let cipher = if use_left { &left } else { &right };
            let mut buffer = plaintext;
            let tag = cipher.encrypt_inout_detached(
                &Nonce::from(nonce),
                aad,
                InOutBuf::from(&mut buffer[..]),
            );
            black_box(tag.is_ok());
        });
    }
}

/// Time HKDF-SHA-256 extraction+expansion with two fixed 32-byte IKM values
/// whose first bit differs (Left: bit clear, Right: bit set).
fn hkdf_sha256_ikm_bit(runner: &mut CtRunner, rng: &mut BenchRng) {
    let salt = [0x11u8; 32];
    let info = b"sable/timing-probe/hkdf";
    let mut ikm_left = [0x42u8; 32];
    let mut ikm_right = ikm_left;
    ikm_left[0] &= !1;
    ikm_right[0] |= 1;
    for _ in 0..20_000 {
        let use_left = rng.random::<bool>();
        let class = if use_left { Class::Left } else { Class::Right };
        runner.run_one(class, || {
            let ikm = if use_left { &ikm_left } else { &ikm_right };
            let hkdf = Hkdf::<Sha256>::new(Some(&salt), ikm);
            let mut okm = [0u8; 32];
            let result = hkdf.expand(info, &mut okm);
            black_box((result.is_ok(), okm[0]));
        });
    }
}

ctbench_main!(
    x25519_scalar_bit3,
    mlkem_decapsulation_valid_vs_invalid,
    aes256gcm_tag_valid_vs_invalid,
    ed25519_verify_valid_vs_invalid,
    aes256gcm_key_bit,
    hkdf_sha256_ikm_bit
);
