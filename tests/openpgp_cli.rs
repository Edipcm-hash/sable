//! CLI tests for `sable openpgp-encrypt` / `openpgp-decrypt`.
//!
//! Keys are generated at runtime with rpgp; no private key fixture is stored in
//! the repository. Real GnuPG interoperability is exercised separately by
//! `scripts/check_openpgp_interop.py`.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use pgp::composed::{
    EncryptionCaps, KeyType, SecretKeyParamsBuilder, SignedPublicKey, SubkeyParamsBuilder,
};
use pgp::crypto::ecc_curve::ECCCurve;
use pgp::ser::Serialize;

fn sable() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sable"))
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn assert_ok(output: &Output) {
    assert!(
        output.status.success(),
        "command failed\nstdout:\n{}\nstderr:\n{}",
        text(&output.stdout),
        text(&output.stderr)
    );
}

fn assert_failed(output: &Output) {
    assert!(
        !output.status.success(),
        "command unexpectedly succeeded\nstdout:\n{}\nstderr:\n{}",
        text(&output.stdout),
        text(&output.stderr)
    );
}

/// Generates a throwaway Ed25519 + Curve25519Legacy OpenPGP certificate.
fn make_key(seed: u8, name: &str) -> (Vec<u8>, Vec<u8>) {
    let mut signing = SubkeyParamsBuilder::default();
    signing
        .key_type(KeyType::Ed25519Legacy)
        .can_sign(true)
        .can_encrypt(EncryptionCaps::None)
        .can_authenticate(false);
    let mut encryption = SubkeyParamsBuilder::default();
    encryption
        .key_type(KeyType::ECDH(ECCCurve::Curve25519Legacy))
        .can_sign(false)
        .can_encrypt(EncryptionCaps::All)
        .can_authenticate(false);
    let mut params = SecretKeyParamsBuilder::default();
    params
        .key_type(KeyType::Ed25519Legacy)
        .can_certify(true)
        .can_sign(false)
        .can_encrypt(EncryptionCaps::None)
        .primary_user_id(format!("{name} <{name}@example.invalid>"))
        .subkeys(vec![signing.build().unwrap(), encryption.build().unwrap()]);
    let mut rng = rand::rng();
    let secret = params.build().unwrap().generate(&mut rng).unwrap();
    let public = SignedPublicKey::from(secret.clone());
    let mut secret_bytes = Vec::new();
    secret.to_writer(&mut secret_bytes).unwrap();
    let mut public_bytes = Vec::new();
    public.to_writer(&mut public_bytes).unwrap();
    let _ = seed;
    (secret_bytes, public_bytes)
}

fn write_file(path: &Path, bytes: &[u8]) {
    fs::write(path, bytes).unwrap();
}

fn decrypt(age_file: &Path, key: &Path, out: &Path) -> Output {
    sable()
        .args(["openpgp-decrypt"])
        .arg(age_file)
        .arg("--key")
        .arg(key)
        .arg("-o")
        .arg(out)
        .output()
        .unwrap()
}

#[test]
fn openpgp_cli_roundtrip_armor_and_tamper_rejection() {
    let dir = tempfile::tempdir().unwrap();
    let (alice_sec, alice_pub) = make_key(1, "Alice");
    let (bob_sec, _bob_pub) = make_key(2, "Bob");
    let alice_pub_path = dir.path().join("alice.pub");
    let alice_sec_path = dir.path().join("alice.sec");
    let bob_sec_path = dir.path().join("bob.sec");
    write_file(&alice_pub_path, &alice_pub);
    write_file(&alice_sec_path, &alice_sec);
    write_file(&bob_sec_path, &bob_sec);

    let plain = dir.path().join("plain.bin");
    let data: Vec<u8> = (0..50_000usize).map(|i| (i % 251) as u8).collect();
    write_file(&plain, &data);

    // Binary output.
    let gpg_file = dir.path().join("plain.bin.gpg");
    assert_ok(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(&plain)
            .arg("--recipient")
            .arg(&alice_pub_path)
            .arg("-o")
            .arg(&gpg_file)
            .output()
            .unwrap(),
    );
    let bytes = fs::read(&gpg_file).unwrap();
    assert!(!bytes.starts_with(b"-----BEGIN PGP MESSAGE-----"));
    let decoded = dir.path().join("decoded.bin");
    let out = decrypt(&gpg_file, &alice_sec_path, &decoded);
    assert_ok(&out);
    assert_eq!(fs::read(&decoded).unwrap(), data);
    assert!(text(&out.stdout).contains("imzası doğrulanmadı"));

    // ASCII-armored output.
    let armored = dir.path().join("plain.bin.gpg.asc");
    assert_ok(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(&plain)
            .arg("--recipient")
            .arg(&alice_pub_path)
            .arg("--armor")
            .arg("-o")
            .arg(&armored)
            .output()
            .unwrap(),
    );
    assert!(fs::read(&armored)
        .unwrap()
        .starts_with(b"-----BEGIN PGP MESSAGE-----"));
    let armored_decoded = dir.path().join("armored-decoded.bin");
    assert_ok(&decrypt(&armored, &alice_sec_path, &armored_decoded));
    assert_eq!(fs::read(&armored_decoded).unwrap(), data);

    // Tampered ciphertext must fail and leave no output behind.
    let mut tampered = bytes.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 1;
    let bad = dir.path().join("tampered.gpg");
    write_file(&bad, &tampered);
    let bad_out = dir.path().join("bad.out");
    let out = decrypt(&bad, &alice_sec_path, &bad_out);
    assert_failed(&out);
    assert!(!bad_out.exists());

    // Wrong key must fail and leave no output behind.
    let wrong_out = dir.path().join("wrong.out");
    let out = decrypt(&gpg_file, &bob_sec_path, &wrong_out);
    assert_failed(&out);
    assert!(!wrong_out.exists());
}

#[test]
fn openpgp_cli_refuses_overwrite_and_missing_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let (_alice_sec, alice_pub) = make_key(3, "Alice");
    let (bob_sec, _bob_pub) = make_key(4, "Bob");
    let alice_pub_path = dir.path().join("alice.pub");
    let bob_sec_path = dir.path().join("bob.sec");
    write_file(&alice_pub_path, &alice_pub);
    write_file(&bob_sec_path, &bob_sec);
    let plain = dir.path().join("plain.txt");
    write_file(&plain, b"overwrite protection");

    // Missing recipient / missing input / missing key.
    assert_failed(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(&plain)
            .arg("-o")
            .arg(dir.path().join("no-recipient.gpg"))
            .output()
            .unwrap(),
    );
    assert_failed(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(&plain)
            .arg("--recipient")
            .arg(dir.path().join("missing.pub"))
            .arg("-o")
            .arg(dir.path().join("missing-recipient.gpg"))
            .output()
            .unwrap(),
    );
    assert_failed(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(dir.path().join("missing-input.txt"))
            .arg("--recipient")
            .arg(&alice_pub_path)
            .arg("-o")
            .arg(dir.path().join("missing-input.gpg"))
            .output()
            .unwrap(),
    );

    let gpg_file = dir.path().join("plain.txt.gpg");
    assert_ok(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(&plain)
            .arg("--recipient")
            .arg(&alice_pub_path)
            .arg("-o")
            .arg(&gpg_file)
            .output()
            .unwrap(),
    );
    let before = fs::read(&gpg_file).unwrap();
    // Second encryption without --force must fail and leave the first file intact.
    assert_failed(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(&plain)
            .arg("--recipient")
            .arg(&alice_pub_path)
            .arg("-o")
            .arg(&gpg_file)
            .output()
            .unwrap(),
    );
    assert_eq!(fs::read(&gpg_file).unwrap(), before);
    // With --force it succeeds.
    assert_ok(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(&plain)
            .arg("--recipient")
            .arg(&alice_pub_path)
            .arg("-o")
            .arg(&gpg_file)
            .arg("--force")
            .output()
            .unwrap(),
    );

    // Decryption requires a key and refuses to overwrite without --force.
    let existing = dir.path().join("existing.out");
    write_file(&existing, b"keep me");
    assert_failed(
        &sable()
            .args(["openpgp-decrypt"])
            .arg(&gpg_file)
            .arg("--key")
            .arg(&bob_sec_path)
            .arg("-o")
            .arg(&existing)
            .output()
            .unwrap(),
    );
    assert_eq!(fs::read(&existing).unwrap(), b"keep me");
    assert_failed(
        &sable()
            .args(["openpgp-decrypt"])
            .arg(&gpg_file)
            .arg("-o")
            .arg(dir.path().join("no-key.out"))
            .output()
            .unwrap(),
    );
    // Wrong key leaves an existing file alone as well.
    let wrong = dir.path().join("wrong-existing.out");
    write_file(&wrong, b"unchanged");
    let out = decrypt(&gpg_file, &bob_sec_path, &wrong);
    assert_failed(&out);
    assert_eq!(fs::read(&wrong).unwrap(), b"unchanged");
}
