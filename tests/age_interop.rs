//! CLI tests for the age v1 interoperability path (X25519, scrypt, ssh-ed25519).

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use ed25519_dalek::SigningKey;
use ssh_key::private::{Ed25519Keypair, Ed25519PrivateKey};
use ssh_key::public::Ed25519PublicKey;
use ssh_key::PrivateKey;

fn sable() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sable"))
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn assert_ok(output: &Output) {
    assert!(
        output.status.success(),
        "command failed (exit {:?})\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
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

fn write_file(path: &Path, bytes: &[u8]) {
    fs::write(path, bytes).unwrap();
}

/// Passphrase files must be private; Sable rejects group/world-readable ones on Unix.
fn write_secret_file(path: &Path, bytes: &[u8]) {
    fs::write(path, bytes).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    }
}

/// Builds a throwaway OpenSSH Ed25519 key pair in memory; no private key
/// fixture is stored in the repository.
fn test_ssh_keys(seed: [u8; 32]) -> (String, String) {
    let signing = SigningKey::from_bytes(&seed);
    let keypair = Ed25519Keypair {
        public: Ed25519PublicKey::from(&signing.verifying_key()),
        private: Ed25519PrivateKey::from_bytes(&seed),
    };
    let private = PrivateKey::from(keypair);
    let public = private.public_key().to_openssh().unwrap();
    (
        private
            .to_openssh(ssh_key::LineEnding::LF)
            .unwrap()
            .to_string(),
        public,
    )
}

#[test]
fn age_classic_x25519_roundtrip_and_tamper_rejection() {
    // Public test vector from the age specification (not a real secret).
    let recipient = "age1zvkyg2lqzraa2lnjvqej32nkuu0ues2s82hzrye869xeexvn73equnujwj";
    let identity = "AGE-SECRET-KEY-1GFPYYSJZGFPYYSJZGFPYYSJZGFPYYSJZGFPYYSJZGFPYYSJZGFPQ4EGAEX";
    let dir = tempfile::tempdir().unwrap();
    let key = dir.path().join("age-key.txt");
    write_file(&key, format!("# created by test\n{identity}\n").as_bytes());
    let plain = dir.path().join("plain.bin");
    let data: Vec<u8> = (0..70_000usize).map(|i| (i % 251) as u8).collect();
    write_file(&plain, &data);
    let age_file = dir.path().join("plain.bin.age");
    assert_ok(
        &sable()
            .args(["age-encrypt"])
            .arg(&plain)
            .arg("-r")
            .arg(recipient)
            .arg("-o")
            .arg(&age_file)
            .output()
            .unwrap(),
    );
    let age_bytes = fs::read(&age_file).unwrap();
    assert!(age_bytes.starts_with(b"age-encryption.org/v1\n"));

    let decoded = dir.path().join("decoded.bin");
    assert_ok(
        &sable()
            .args(["age-decrypt"])
            .arg(&age_file)
            .arg("--age-identity")
            .arg(&key)
            .arg("-o")
            .arg(&decoded)
            .output()
            .unwrap(),
    );
    assert_eq!(fs::read(&decoded).unwrap(), data);

    // Tampered payload must fail and leave no output behind.
    let mut tampered = age_bytes.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 1;
    let bad = dir.path().join("tampered.age");
    write_file(&bad, &tampered);
    let bad_out = dir.path().join("bad.bin");
    assert_failed(
        &sable()
            .args(["age-decrypt"])
            .arg(&bad)
            .arg("--age-identity")
            .arg(&key)
            .arg("-o")
            .arg(&bad_out)
            .output()
            .unwrap(),
    );
    assert!(!bad_out.exists());
}

#[test]
fn age_rejects_post_quantum_age1pq1_records() {
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("plain.txt");
    write_file(&plain, b"pq age must be explicit");
    let pq_recipient = "age1pq1this-is-not-a-real-key";
    let out = sable()
        .args(["age-encrypt"])
        .arg(&plain)
        .arg("-r")
        .arg(pq_recipient)
        .arg("-o")
        .arg(dir.path().join("pq.age"))
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("age1pq1"));

    let pq_identity = dir.path().join("pq-key.txt");
    write_file(
        &pq_identity,
        b"AGE-SECRET-KEY-PQ-1RRCGSS5MD7VD7UF4HK3M9JMQ9NCRH2EDD6FPHETW0ZCC6JA2P23QHPK2VQ\n",
    );
    let pq_file = dir.path().join("pq.age");
    write_file(&pq_file, b"placeholder");
    let out = sable()
        .args(["age-decrypt"])
        .arg(&pq_file)
        .arg("--age-identity")
        .arg(&pq_identity)
        .arg("-o")
        .arg(dir.path().join("pq.out"))
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("PQ"));
}

#[test]
fn age_scrypt_passphrase_roundtrip_and_wrong_passphrase() {
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("secret.txt");
    let data = b"age scrypt passphrase interop test payload\n";
    write_file(&plain, data);
    let pass = dir.path().join("pass.txt");
    write_secret_file(&pass, b"correct horse battery staple\n");
    let wrong = dir.path().join("wrong.txt");
    write_secret_file(&wrong, b"incorrect passphrase\n");
    let age_file = dir.path().join("secret.txt.age");
    assert_ok(
        &sable()
            .args(["age-encrypt"])
            .arg(&plain)
            .arg("--passphrase-file")
            .arg(&pass)
            .arg("--work-factor")
            .arg("10")
            .arg("-o")
            .arg(&age_file)
            .output()
            .unwrap(),
    );
    let bytes = fs::read(&age_file).unwrap();
    assert!(bytes.starts_with(b"age-encryption.org/v1\n-> scrypt "));
    assert!(
        String::from_utf8_lossy(&bytes[..200]).contains(" 10\n"),
        "work factor should be recorded in the header"
    );

    let decoded = dir.path().join("decoded.txt");
    assert_ok(
        &sable()
            .args(["age-decrypt"])
            .arg(&age_file)
            .arg("--passphrase-file")
            .arg(&pass)
            .arg("-o")
            .arg(&decoded)
            .output()
            .unwrap(),
    );
    assert_eq!(fs::read(&decoded).unwrap(), data);

    let bad_out = dir.path().join("bad.txt");
    assert_failed(
        &sable()
            .args(["age-decrypt"])
            .arg(&age_file)
            .arg("--passphrase-file")
            .arg(&wrong)
            .arg("-o")
            .arg(&bad_out)
            .output()
            .unwrap(),
    );
    assert!(!bad_out.exists());

    // No identity and no passphrase must fail instead of guessing.
    assert_failed(
        &sable()
            .args(["age-decrypt"])
            .arg(&age_file)
            .arg("-o")
            .arg(dir.path().join("none.txt"))
            .output()
            .unwrap(),
    );
    // A passphrase cannot be combined with recipients.
    assert_failed(
        &sable()
            .args(["age-encrypt"])
            .arg(&plain)
            .arg("-r")
            .arg("age1zvkyg2lqzraa2lnjvqej32nkuu0ues2s82hzrye869xeexvn73equnujwj")
            .arg("--passphrase-file")
            .arg(&pass)
            .arg("-o")
            .arg(dir.path().join("mixed.age"))
            .output()
            .unwrap(),
    );
}

#[test]
fn age_ssh_ed25519_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let (private, public) = test_ssh_keys([0x5au8; 32]);
    let private_path = dir.path().join("id_ed25519");
    let public_path = dir.path().join("id_ed25519.pub");
    write_file(&private_path, private.as_bytes());
    write_file(&public_path, format!("{public}\n").as_bytes());
    let plain = dir.path().join("ssh-plain.bin");
    let data: Vec<u8> = (0..70_000usize).map(|i| (i % 251) as u8).collect();
    write_file(&plain, &data);
    let age_file = dir.path().join("ssh-plain.bin.age");
    assert_ok(
        &sable()
            .args(["age-encrypt"])
            .arg(&plain)
            .arg("--ssh-key")
            .arg(&public_path)
            .arg("-o")
            .arg(&age_file)
            .output()
            .unwrap(),
    );
    let bytes = fs::read(&age_file).unwrap();
    assert!(bytes.starts_with(b"age-encryption.org/v1\n-> ssh-ed25519 "));
    let decoded = dir.path().join("ssh-decoded.bin");
    assert_ok(
        &sable()
            .args(["age-decrypt"])
            .arg(&age_file)
            .arg("--age-identity")
            .arg(&private_path)
            .arg("-o")
            .arg(&decoded)
            .output()
            .unwrap(),
    );
    assert_eq!(fs::read(&decoded).unwrap(), data);

    // A different SSH key must not open the file.
    let (other_private, _) = test_ssh_keys([0x13u8; 32]);
    let other_path = dir.path().join("other_ed25519");
    write_file(&other_path, other_private.as_bytes());
    let bad_out = dir.path().join("ssh-bad.bin");
    assert_failed(
        &sable()
            .args(["age-decrypt"])
            .arg(&age_file)
            .arg("--age-identity")
            .arg(&other_path)
            .arg("-o")
            .arg(&bad_out)
            .output()
            .unwrap(),
    );
    assert!(!bad_out.exists());
}

#[test]
fn age_mixed_x25519_and_ssh_recipients_open_with_either_identity() {
    let recipient = "age1zvkyg2lqzraa2lnjvqej32nkuu0ues2s82hzrye869xeexvn73equnujwj";
    let identity = "AGE-SECRET-KEY-1GFPYYSJZGFPYYSJZGFPYYSJZGFPYYSJZGFPYYSJZGFPYYSJZGFPQ4EGAEX";
    let dir = tempfile::tempdir().unwrap();
    let age_key = dir.path().join("age-key.txt");
    write_file(&age_key, format!("{identity}\n").as_bytes());
    let (private, public) = test_ssh_keys([0x77u8; 32]);
    let ssh_private = dir.path().join("id_ed25519");
    let ssh_public = dir.path().join("id_ed25519.pub");
    write_file(&ssh_private, private.as_bytes());
    write_file(&ssh_public, format!("{public}\n").as_bytes());
    let plain = dir.path().join("mixed.bin");
    let data: Vec<u8> = (0..40_000usize).map(|i| (i % 253) as u8).collect();
    write_file(&plain, &data);
    let age_file = dir.path().join("mixed.bin.age");
    assert_ok(
        &sable()
            .args(["age-encrypt"])
            .arg(&plain)
            .arg("-r")
            .arg(recipient)
            .arg("--ssh-key")
            .arg(&ssh_public)
            .arg("-o")
            .arg(&age_file)
            .output()
            .unwrap(),
    );
    let header = String::from_utf8_lossy(&fs::read(&age_file).unwrap()).into_owned();
    assert!(header.contains("-> X25519 "));
    assert!(header.contains("-> ssh-ed25519 "));

    // Either identity alone opens the file.
    for (label, key) in [("age", &age_key), ("ssh", &ssh_private)] {
        let out = dir.path().join(format!("decoded-{label}.bin"));
        assert_ok(
            &sable()
                .args(["age-decrypt"])
                .arg(&age_file)
                .arg("--age-identity")
                .arg(key)
                .arg("-o")
                .arg(&out)
                .output()
                .unwrap(),
        );
        assert_eq!(fs::read(&out).unwrap(), data, "identity {label}");
    }

    // Repeating --age-identity also works.
    let both = dir.path().join("decoded-both.bin");
    assert_ok(
        &sable()
            .args(["age-decrypt"])
            .arg(&age_file)
            .arg("--age-identity")
            .arg(&age_key)
            .arg("--age-identity")
            .arg(&ssh_private)
            .arg("-o")
            .arg(&both)
            .output()
            .unwrap(),
    );
    assert_eq!(fs::read(&both).unwrap(), data);
}

#[test]
fn age_armor_roundtrip_crlf_and_rejection() {
    let recipient = "age1zvkyg2lqzraa2lnjvqej32nkuu0ues2s82hzrye869xeexvn73equnujwj";
    let identity = "AGE-SECRET-KEY-1GFPYYSJZGFPYYSJZGFPYYSJZGFPYYSJZGFPYYSJZGFPYYSJZGFPQ4EGAEX";
    let dir = tempfile::tempdir().unwrap();
    let key = dir.path().join("age-key.txt");
    write_file(&key, format!("# armor test\n{identity}\n").as_bytes());
    let plain = dir.path().join("plain.bin");
    let data: Vec<u8> = (0..70_000usize).map(|i| (i % 251) as u8).collect();
    write_file(&plain, &data);

    let armored = dir.path().join("plain.bin.age");
    assert_ok(
        &sable()
            .args(["age-encrypt"])
            .arg(&plain)
            .arg("-r")
            .arg(recipient)
            .arg("--armor")
            .arg("-o")
            .arg(&armored)
            .output()
            .unwrap(),
    );
    let bytes = fs::read(&armored).unwrap();
    assert!(bytes.starts_with(b"-----BEGIN AGE ENCRYPTED FILE-----\n"));
    let text = String::from_utf8(bytes.clone()).unwrap();
    assert!(text
        .trim_end()
        .ends_with("-----END AGE ENCRYPTED FILE-----"));

    let decoded = dir.path().join("decoded.bin");
    assert_ok(
        &sable()
            .args(["age-decrypt"])
            .arg(&armored)
            .arg("--age-identity")
            .arg(&key)
            .arg("-o")
            .arg(&decoded)
            .output()
            .unwrap(),
    );
    assert_eq!(fs::read(&decoded).unwrap(), data);

    // CRLF line endings and whitespace outside the armor block are accepted.
    let crlf = dir.path().join("crlf.age");
    write_file(&crlf, text.replace('\n', "\r\n").as_bytes());
    let crlf_out = dir.path().join("crlf.bin");
    assert_ok(
        &sable()
            .args(["age-decrypt"])
            .arg(&crlf)
            .arg("--age-identity")
            .arg(&key)
            .arg("-o")
            .arg(&crlf_out)
            .output()
            .unwrap(),
    );
    assert_eq!(fs::read(&crlf_out).unwrap(), data);
    let padded = dir.path().join("padded.age");
    let mut padded_bytes = b"\n  \t\n".to_vec();
    padded_bytes.extend_from_slice(&bytes);
    padded_bytes.extend_from_slice(b"\n \t\n");
    write_file(&padded, &padded_bytes);
    let padded_out = dir.path().join("padded.bin");
    assert_ok(
        &sable()
            .args(["age-decrypt"])
            .arg(&padded)
            .arg("--age-identity")
            .arg(&key)
            .arg("-o")
            .arg(&padded_out)
            .output()
            .unwrap(),
    );
    assert_eq!(fs::read(&padded_out).unwrap(), data);

    // Trailing garbage and a blank line inside the armor block are rejected.
    let mut trailing = bytes.clone();
    trailing.extend_from_slice(b"garbage\n");
    let trailing_path = dir.path().join("trailing.age");
    write_file(&trailing_path, &trailing);
    let bad_out = dir.path().join("trailing.bin");
    assert_failed(
        &sable()
            .args(["age-decrypt"])
            .arg(&trailing_path)
            .arg("--age-identity")
            .arg(&key)
            .arg("-o")
            .arg(&bad_out)
            .output()
            .unwrap(),
    );
    assert!(!bad_out.exists());
    let body_start = text.find('\n').unwrap() + 1;
    let first_body_end = body_start + text[body_start..].find('\n').unwrap() + 1;
    let mut blank_inside = text.clone();
    blank_inside.insert(first_body_end, '\n');
    let blank_path = dir.path().join("blank.age");
    write_file(&blank_path, blank_inside.as_bytes());
    let blank_out = dir.path().join("blank.bin");
    assert_failed(
        &sable()
            .args(["age-decrypt"])
            .arg(&blank_path)
            .arg("--age-identity")
            .arg(&key)
            .arg("-o")
            .arg(&blank_out)
            .output()
            .unwrap(),
    );
    assert!(!blank_out.exists());

    // Armored scrypt output also round-trips.
    let pass = dir.path().join("pass.txt");
    write_secret_file(&pass, b"armor-passphrase-123\n");
    let scrypt_armored = dir.path().join("scrypt.age");
    assert_ok(
        &sable()
            .args(["age-encrypt"])
            .arg(&plain)
            .arg("--passphrase-file")
            .arg(&pass)
            .arg("--work-factor")
            .arg("10")
            .arg("--armor")
            .arg("-o")
            .arg(&scrypt_armored)
            .output()
            .unwrap(),
    );
    let scrypt_out = dir.path().join("scrypt.bin");
    assert_ok(
        &sable()
            .args(["age-decrypt"])
            .arg(&scrypt_armored)
            .arg("--passphrase-file")
            .arg(&pass)
            .arg("-o")
            .arg(&scrypt_out)
            .output()
            .unwrap(),
    );
    assert_eq!(fs::read(&scrypt_out).unwrap(), data);
}
