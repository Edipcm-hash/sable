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

/// Writes a passphrase file with owner-only permissions on Unix; Sable refuses
/// group/world-readable passphrase files on Unix and non-private DACLs on Windows.
fn write_passphrase(path: &Path, bytes: &[u8]) {
    write_file(path, bytes);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    }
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

#[test]
fn openpgp_cli_sign_modes_roundtrip_and_refuse_unsafe_outputs() {
    let dir = tempfile::tempdir().unwrap();
    let (alice_sec, alice_pub) = make_key(5, "Sable Signer");
    let (_, bob_pub) = make_key(6, "Other Signer");
    let alice_sec_path = dir.path().join("alice.sec");
    let alice_pub_path = dir.path().join("alice.pub");
    let bob_pub_path = dir.path().join("bob.pub");
    write_file(&alice_sec_path, &alice_sec);
    write_file(&alice_pub_path, &alice_pub);
    write_file(&bob_pub_path, &bob_pub);

    let plain = dir.path().join("message.txt");
    let content = b"Sable CLI signing test\n- dash-prefixed line\nSecond line.\n";
    write_file(&plain, content);

    let sign = |extra: &[&str], output: Option<&Path>| {
        let mut command = sable();
        command
            .args(["openpgp-sign"])
            .arg(&plain)
            .arg("--key")
            .arg(&alice_sec_path);
        command.args(extra);
        if let Some(output) = output {
            command.arg("-o").arg(output);
        }
        command.output().unwrap()
    };
    let verify = |input: &Path, cert: &Path, extra: &[&str]| {
        let mut command = sable();
        command
            .args(["openpgp-verify"])
            .arg(input)
            .arg("--key")
            .arg(cert);
        command.args(extra);
        command.output().unwrap()
    };

    // Detached signatures: default binary name, explicit binary and armor.
    assert_ok(&sign(&[], None));
    let detached = dir.path().join("message.txt.sig");
    assert!(detached.exists());
    assert_ok(&verify(
        &plain,
        &alice_pub_path,
        &["--signature", detached.to_str().unwrap()],
    ));
    assert_failed(&verify(
        &plain,
        &bob_pub_path,
        &["--signature", detached.to_str().unwrap()],
    ));

    let armored = dir.path().join("message.sig.asc");
    assert_ok(&sign(&["--armor"], Some(&armored)));
    assert!(fs::read(&armored)
        .unwrap()
        .starts_with(b"-----BEGIN PGP SIGNATURE-----"));
    assert_ok(&verify(
        &plain,
        &alice_pub_path,
        &["--signature", armored.to_str().unwrap()],
    ));

    // A clearsigned message is ASCII-armored and verifies standalone.
    let clear = dir.path().join("message.asc");
    assert_ok(&sign(&["--clearsign"], Some(&clear)));
    assert!(fs::read(&clear)
        .unwrap()
        .starts_with(b"-----BEGIN PGP SIGNED MESSAGE-----"));
    assert_ok(&verify(&clear, &alice_pub_path, &[]));
    assert_failed(&verify(&clear, &bob_pub_path, &[]));

    // Signed-only messages (binary and armored) expose the original bytes.
    for (armor, name) in [(false, "inline.signed"), (true, "inline.signed.asc")] {
        let inline = dir.path().join(name);
        let mut extra: Vec<&str> = vec!["--inline"];
        if armor {
            extra.push("--armor");
        }
        assert_ok(&sign(&extra, Some(&inline)));
        let extracted = dir.path().join(format!("{name}.out"));
        let out = verify(
            &inline,
            &alice_pub_path,
            &["-o", extracted.to_str().unwrap()],
        );
        assert_ok(&out);
        assert_eq!(fs::read(&extracted).unwrap(), content);
    }

    // Existing outputs are protected unless --force is supplied.
    let existing = dir.path().join("existing.sig");
    write_file(&existing, b"keep me");
    assert_failed(&sign(&[], Some(&existing)));
    assert_eq!(fs::read(&existing).unwrap(), b"keep me");
    assert_ok(&sign(&["--force"], Some(&existing)));
    assert_ne!(fs::read(&existing).unwrap(), b"keep me");

    // The key and input are never valid outputs.
    let key_before = fs::read(&alice_sec_path).unwrap();
    assert_failed(&sign(&[], Some(&alice_sec_path)));
    assert_eq!(fs::read(&alice_sec_path).unwrap(), key_before);
    assert_failed(&sign(&[], Some(&plain)));
    assert_eq!(fs::read(&plain).unwrap(), content);

    // Clearsigned mode requires UTF-8 text and fails without publishing output.
    let bad = dir.path().join("bad.bin");
    write_file(&bad, &[0xff, 0xfe, 0x00, 0x41]);
    let bad_out = dir.path().join("bad.bin.asc");
    assert_failed(
        &sable()
            .args(["openpgp-sign"])
            .arg(&bad)
            .arg("--key")
            .arg(&alice_sec_path)
            .arg("--clearsign")
            .output()
            .unwrap(),
    );
    assert!(!bad_out.exists());

    // --armor is rejected with --clearsign (clearsigned output is always armored).
    assert_failed(&sign(&["--clearsign", "--armor"], None));
}

#[test]
fn openpgp_cli_signed_encryption_requires_matching_certificate() {
    let dir = tempfile::tempdir().unwrap();
    let (alice_sec, alice_pub) = make_key(7, "Alice Signer");
    let (bob_sec, bob_pub) = make_key(8, "Bob Recipient");
    let (_, carol_pub) = make_key(9, "Carol Other");
    let alice_sec_path = dir.path().join("alice.sec");
    let alice_pub_path = dir.path().join("alice.pub");
    let bob_sec_path = dir.path().join("bob.sec");
    let bob_pub_path = dir.path().join("bob.pub");
    let carol_pub_path = dir.path().join("carol.pub");
    write_file(&alice_sec_path, &alice_sec);
    write_file(&alice_pub_path, &alice_pub);
    write_file(&bob_sec_path, &bob_sec);
    write_file(&bob_pub_path, &bob_pub);
    write_file(&carol_pub_path, &carol_pub);
    let plain = dir.path().join("message.txt");
    let content = b"OpenPGP signed and encrypted\n- dash line\n";
    write_file(&plain, content);

    // A passphrase flag without a signing key is a usage error.
    assert_failed(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(&plain)
            .arg("--recipient")
            .arg(&bob_pub_path)
            .arg("--passphrase")
            .arg("-o")
            .arg(dir.path().join("unused.gpg"))
            .output()
            .unwrap(),
    );

    let encrypted = dir.path().join("signed-encrypted.gpg");
    assert_ok(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(&plain)
            .arg("--recipient")
            .arg(&bob_pub_path)
            .arg("--sign-key")
            .arg(&alice_sec_path)
            .arg("-o")
            .arg(&encrypted)
            .output()
            .unwrap(),
    );

    // Decryption without --verify-key succeeds but must warn that the
    // signature was not verified.
    let unverified = dir.path().join("unverified.out");
    let out = sable()
        .args(["openpgp-decrypt"])
        .arg(&encrypted)
        .arg("--key")
        .arg(&bob_sec_path)
        .arg("-o")
        .arg(&unverified)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&unverified).unwrap(), content);
    assert!(text(&out.stdout).contains("DOĞRULANMADI"));

    // The matching certificate verifies the embedded signature.
    let verified = dir.path().join("verified.out");
    let out = sable()
        .args(["openpgp-decrypt"])
        .arg(&encrypted)
        .arg("--key")
        .arg(&bob_sec_path)
        .arg("--verify-key")
        .arg(&alice_pub_path)
        .arg("-o")
        .arg(&verified)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&verified).unwrap(), content);
    assert!(text(&out.stdout).contains("imzası doğrulandı"));

    // A different certificate must fail and leave no output.
    let wrong = dir.path().join("wrong.out");
    let out = sable()
        .args(["openpgp-decrypt"])
        .arg(&encrypted)
        .arg("--key")
        .arg(&bob_sec_path)
        .arg("--verify-key")
        .arg(&carol_pub_path)
        .arg("-o")
        .arg(&wrong)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(!wrong.exists());

    // A missing signing key is rejected; unsigned encryption still says so.
    let unsigned = dir.path().join("unsigned.gpg");
    let out = sable()
        .args(["openpgp-encrypt"])
        .arg(&plain)
        .arg("--recipient")
        .arg(&bob_pub_path)
        .arg("--sign-key")
        .arg(dir.path().join("missing.sec"))
        .arg("-o")
        .arg(dir.path().join("missing-signer.gpg"))
        .output()
        .unwrap();
    assert_failed(&out);
    // The signing key is never a valid output target.
    let alice_key_before = fs::read(&alice_sec_path).unwrap();
    let out = sable()
        .args(["openpgp-encrypt"])
        .arg(&plain)
        .arg("--recipient")
        .arg(&bob_pub_path)
        .arg("--sign-key")
        .arg(&alice_sec_path)
        .arg("-o")
        .arg(&alice_sec_path)
        .output()
        .unwrap();
    assert_failed(&out);
    assert_eq!(fs::read(&alice_sec_path).unwrap(), alice_key_before);

    let out = sable()
        .args(["openpgp-encrypt"])
        .arg(&plain)
        .arg("--recipient")
        .arg(&bob_pub_path)
        .arg("-o")
        .arg(&unsigned)
        .output()
        .unwrap();
    assert_ok(&out);
    assert!(text(&out.stdout).contains("OpenPGP imzası eklemez"));
}

#[test]
fn openpgp_cli_symmetric_roundtrip_armor_and_wrong_password() {
    let dir = tempfile::tempdir().unwrap();
    let (_, bob_pub) = make_key(10, "Bob Recipient");
    let bob_pub_path = dir.path().join("bob.pub");
    write_file(&bob_pub_path, &bob_pub);
    let plain = dir.path().join("message.txt");
    let content = b"OpenPGP password message\n- dash line\n";
    write_file(&plain, content);
    let pw_path = dir.path().join("message.pass");
    write_passphrase(&pw_path, b"correct horse battery staple");
    let wrong_path = dir.path().join("wrong.pass");
    write_passphrase(&wrong_path, b"wrong password");
    let empty_path = dir.path().join("empty.pass");
    write_passphrase(&empty_path, b"");

    // A symmetric message with no password source is a usage error.
    assert_failed(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(&plain)
            .arg("--symmetric")
            .arg("-o")
            .arg(dir.path().join("nopw.gpg"))
            .output()
            .unwrap(),
    );

    // --message-passphrase-file requires --symmetric.
    assert_failed(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(&plain)
            .arg("--recipient")
            .arg(&bob_pub_path)
            .arg("--message-passphrase-file")
            .arg(&pw_path)
            .arg("-o")
            .arg(dir.path().join("unused.gpg"))
            .output()
            .unwrap(),
    );

    // --symmetric and --recipient cannot be mixed.
    assert_failed(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(&plain)
            .arg("--symmetric")
            .arg("--recipient")
            .arg(&bob_pub_path)
            .arg("--message-passphrase-file")
            .arg(&pw_path)
            .arg("-o")
            .arg(dir.path().join("mixed.gpg"))
            .output()
            .unwrap(),
    );

    let encrypted = dir.path().join("symmetric.gpg");
    let out = sable()
        .args(["openpgp-encrypt"])
        .arg(&plain)
        .arg("--symmetric")
        .arg("--message-passphrase-file")
        .arg(&pw_path)
        .arg("-o")
        .arg(&encrypted)
        .output()
        .unwrap();
    assert_ok(&out);
    assert!(text(&out.stdout).contains("Simetrik OpenPGP mesajı"));
    assert!(text(&out.stdout).contains("bellek-sert değildir"));

    let decrypted = dir.path().join("symmetric.out");
    let out = sable()
        .args(["openpgp-decrypt"])
        .arg(&encrypted)
        .arg("--symmetric")
        .arg("--passphrase-file")
        .arg(&pw_path)
        .arg("-o")
        .arg(&decrypted)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&decrypted).unwrap(), content);
    assert!(text(&out.stdout).contains("Parola tabanlı"));

    // Without a signing key, --passphrase-file is accepted as the message
    // password when --symmetric is given; armor round-trips too.
    let armored = dir.path().join("alias.gpg.asc");
    let out = sable()
        .args(["openpgp-encrypt"])
        .arg(&plain)
        .arg("--symmetric")
        .arg("--passphrase-file")
        .arg(&pw_path)
        .arg("--armor")
        .arg("-o")
        .arg(&armored)
        .output()
        .unwrap();
    assert_ok(&out);
    let armored_out = dir.path().join("alias.out");
    let out = sable()
        .args(["openpgp-decrypt"])
        .arg(&armored)
        .arg("--symmetric")
        .arg("--passphrase-file")
        .arg(&pw_path)
        .arg("-o")
        .arg(&armored_out)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&armored_out).unwrap(), content);

    // Wrong password fails and leaves no output.
    let wrong_out = dir.path().join("wrong.out");
    let out = sable()
        .args(["openpgp-decrypt"])
        .arg(&encrypted)
        .arg("--symmetric")
        .arg("--passphrase-file")
        .arg(&wrong_path)
        .arg("-o")
        .arg(&wrong_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(!wrong_out.exists());
    assert!(text(&out.stderr).contains("simetrik mesaj parolası"));

    // An empty message password is rejected without writing output.
    let empty_out = dir.path().join("empty.gpg");
    let out = sable()
        .args(["openpgp-encrypt"])
        .arg(&plain)
        .arg("--symmetric")
        .arg("--message-passphrase-file")
        .arg(&empty_path)
        .arg("-o")
        .arg(&empty_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(!empty_out.exists());

    // --symmetric requires a password source on decrypt.
    assert_failed(
        &sable()
            .args(["openpgp-decrypt"])
            .arg(&encrypted)
            .arg("--symmetric")
            .arg("-o")
            .arg(dir.path().join("nopw.out"))
            .output()
            .unwrap(),
    );

    // Flipping a ciphertext byte fails authentication and leaves no output.
    let tampered = dir.path().join("tampered.gpg");
    let mut bytes = fs::read(&encrypted).unwrap();
    let mid = bytes.len() / 2;
    bytes[mid] ^= 0x01;
    write_file(&tampered, &bytes);
    let tampered_out = dir.path().join("tampered.out");
    let out = sable()
        .args(["openpgp-decrypt"])
        .arg(&tampered)
        .arg("--symmetric")
        .arg("--passphrase-file")
        .arg(&pw_path)
        .arg("-o")
        .arg(&tampered_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(!tampered_out.exists());
}

#[test]
fn openpgp_cli_signed_symmetric_requires_matching_certificate() {
    let dir = tempfile::tempdir().unwrap();
    let (alice_sec, alice_pub) = make_key(11, "Alice Sym Signer");
    let (_, carol_pub) = make_key(12, "Carol Other");
    let alice_sec_path = dir.path().join("alice.sec");
    let alice_pub_path = dir.path().join("alice.pub");
    let carol_pub_path = dir.path().join("carol.pub");
    write_file(&alice_sec_path, &alice_sec);
    write_file(&alice_pub_path, &alice_pub);
    write_file(&carol_pub_path, &carol_pub);
    let plain = dir.path().join("message.txt");
    let content = b"Signed password-based OpenPGP message\n";
    write_file(&plain, content);
    let msg_pw = dir.path().join("message.pass");
    write_passphrase(&msg_pw, b"message password for symmetric test");
    let other_pw = dir.path().join("other.pass");
    write_passphrase(&other_pw, b"not the message password");

    // With --sign-key, --passphrase* belongs to the signing key; the message
    // password must come from --message-passphrase*.
    assert_failed(
        &sable()
            .args(["openpgp-encrypt"])
            .arg(&plain)
            .arg("--symmetric")
            .arg("--sign-key")
            .arg(&alice_sec_path)
            .arg("--passphrase-file")
            .arg(&msg_pw)
            .arg("-o")
            .arg(dir.path().join("missing-msg-pw.gpg"))
            .output()
            .unwrap(),
    );

    let encrypted = dir.path().join("signed-symmetric.gpg");
    let out = sable()
        .args(["openpgp-encrypt"])
        .arg(&plain)
        .arg("--symmetric")
        .arg("--message-passphrase-file")
        .arg(&msg_pw)
        .arg("--sign-key")
        .arg(&alice_sec_path)
        .arg("-o")
        .arg(&encrypted)
        .output()
        .unwrap();
    assert_ok(&out);
    assert!(text(&out.stdout).contains("OpenPGP imzası eklendi"));

    // Without --verify-key the message decrypts but the signature is not
    // verified; the caller must warn about it.
    let unverified = dir.path().join("unverified.out");
    let out = sable()
        .args(["openpgp-decrypt"])
        .arg(&encrypted)
        .arg("--symmetric")
        .arg("--passphrase-file")
        .arg(&msg_pw)
        .arg("-o")
        .arg(&unverified)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&unverified).unwrap(), content);
    assert!(text(&out.stdout).contains("DOĞRULANMADI"));

    // The matching certificate verifies the embedded signature.
    let verified = dir.path().join("verified.out");
    let out = sable()
        .args(["openpgp-decrypt"])
        .arg(&encrypted)
        .arg("--symmetric")
        .arg("--passphrase-file")
        .arg(&msg_pw)
        .arg("--verify-key")
        .arg(&alice_pub_path)
        .arg("-o")
        .arg(&verified)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&verified).unwrap(), content);
    assert!(text(&out.stdout).contains("imzası doğrulandı"));

    // A different certificate fails and leaves no output.
    let wrong = dir.path().join("wrong-cert.out");
    let out = sable()
        .args(["openpgp-decrypt"])
        .arg(&encrypted)
        .arg("--symmetric")
        .arg("--passphrase-file")
        .arg(&msg_pw)
        .arg("--verify-key")
        .arg(&carol_pub_path)
        .arg("-o")
        .arg(&wrong)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(!wrong.exists());

    // A wrong message password fails even when the signing certificate is
    // supplied, and the output is not published.
    let wrong_pw_out = dir.path().join("wrong-pw.out");
    let out = sable()
        .args(["openpgp-decrypt"])
        .arg(&encrypted)
        .arg("--symmetric")
        .arg("--passphrase-file")
        .arg(&other_pw)
        .arg("--verify-key")
        .arg(&alice_pub_path)
        .arg("-o")
        .arg(&wrong_pw_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(!wrong_pw_out.exists());
}
