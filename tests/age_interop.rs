//! CLI tests for the classical age v1 X25519 interoperability path.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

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
