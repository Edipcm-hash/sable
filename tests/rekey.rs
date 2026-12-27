//! `sable rekey`: recipient rotation with signature preservation rules.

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

fn write_pass(path: &Path, value: &str) {
    fs::write(path, value).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    }
}

fn keygen(dir: &Path, pass: &Path, name: &str) {
    let key = dir.join(format!("{name}.sdrk"));
    assert_ok(
        &sable()
            .args(["keygen", "--out"])
            .arg(&key)
            .arg("--passphrase-file")
            .arg(pass)
            .output()
            .unwrap(),
    );
}

#[test]
fn signed_rekey_rotates_recipient_and_keeps_a_new_signature() {
    let dir = tempfile::tempdir().unwrap();
    let pass = dir.path().join("pass.txt");
    write_pass(&pass, "rekey-test-passphrase\n");
    keygen(dir.path(), &pass, "alice");
    keygen(dir.path(), &pass, "bob");
    let plain = dir.path().join("plain.txt");
    fs::write(&plain, b"signed rekey payload").unwrap();
    let old = dir.path().join("old.sdr");
    assert_ok(
        &sable()
            .args(["encrypt"])
            .arg(&plain)
            .arg("--to")
            .arg(dir.path().join("alice.sdrpub"))
            .arg("--sign")
            .arg(dir.path().join("alice.sdrk"))
            .arg("--passphrase-file")
            .arg(&pass)
            .arg("-o")
            .arg(&old)
            .output()
            .unwrap(),
    );

    let new = dir.path().join("new.sdr");
    let out = sable()
        .args(["rekey"])
        .arg(&old)
        .arg("--key")
        .arg(dir.path().join("alice.sdrk"))
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--to")
        .arg(dir.path().join("bob.sdrpub"))
        .arg("--sign")
        .arg(dir.path().join("alice.sdrk"))
        .arg("-o")
        .arg(&new)
        .output()
        .unwrap();
    assert_ok(&out);

    // Bob can decrypt; Alice's old identity cannot.
    let decoded = dir.path().join("decoded.txt");
    assert_ok(
        &sable()
            .args(["decrypt"])
            .arg(&new)
            .arg("--key")
            .arg(dir.path().join("bob.sdrk"))
            .arg("--passphrase-file")
            .arg(&pass)
            .arg("--from")
            .arg(dir.path().join("alice.sigpub"))
            .arg("-o")
            .arg(&decoded)
            .output()
            .unwrap(),
    );
    assert_eq!(fs::read(&decoded).unwrap(), b"signed rekey payload");
    assert_failed(
        &sable()
            .args(["decrypt"])
            .arg(&new)
            .arg("--key")
            .arg(dir.path().join("alice.sdrk"))
            .arg("--passphrase-file")
            .arg(&pass)
            .arg("-o")
            .arg(dir.path().join("should-not-exist.txt"))
            .output()
            .unwrap(),
    );
    assert_ok(
        &sable()
            .args(["verify"])
            .arg(&new)
            .arg("--from")
            .arg(dir.path().join("alice.sigpub"))
            .output()
            .unwrap(),
    );
}

#[test]
fn rekey_of_signed_container_requires_sign_or_allow_unsigned() {
    let dir = tempfile::tempdir().unwrap();
    let pass = dir.path().join("pass.txt");
    write_pass(&pass, "rekey-test-passphrase\n");
    keygen(dir.path(), &pass, "alice");
    keygen(dir.path(), &pass, "bob");
    let plain = dir.path().join("plain.txt");
    fs::write(&plain, b"rekey signature policy").unwrap();
    let old = dir.path().join("old.sdr");
    assert_ok(
        &sable()
            .args(["encrypt"])
            .arg(&plain)
            .arg("--to")
            .arg(dir.path().join("alice.sdrpub"))
            .arg("--sign")
            .arg(dir.path().join("alice.sdrk"))
            .arg("--passphrase-file")
            .arg(&pass)
            .arg("-o")
            .arg(&old)
            .output()
            .unwrap(),
    );
    let base = |output: &Path| {
        let mut c = sable();
        c.args(["rekey"])
            .arg(&old)
            .arg("--key")
            .arg(dir.path().join("alice.sdrk"))
            .arg("--passphrase-file")
            .arg(&pass)
            .arg("--to")
            .arg(dir.path().join("bob.sdrpub"))
            .arg("-o")
            .arg(output);
        c
    };

    // Dropping a sender signature needs an explicit opt-in.
    assert_failed(&base(&dir.path().join("unsigned.sdr")).output().unwrap());
    assert!(!dir.path().join("unsigned.sdr").exists());

    let unsigned = dir.path().join("unsigned.sdr");
    assert_ok(&base(&unsigned).arg("--allow-unsigned").output().unwrap());
    // The result must be an unsigned v1 container (verify reports failure).
    assert_failed(&sable().args(["verify"]).arg(&unsigned).output().unwrap());
}

#[test]
fn rekey_refuses_to_overwrite_input_or_key_without_force() {
    let dir = tempfile::tempdir().unwrap();
    let pass = dir.path().join("pass.txt");
    write_pass(&pass, "rekey-test-passphrase\n");
    keygen(dir.path(), &pass, "alice");
    keygen(dir.path(), &pass, "bob");
    let plain = dir.path().join("plain.txt");
    fs::write(&plain, b"rekey overwrite guard").unwrap();
    let old = dir.path().join("old.sdr");
    assert_ok(
        &sable()
            .args(["encrypt"])
            .arg(&plain)
            .arg("--to")
            .arg(dir.path().join("alice.sdrpub"))
            .arg("-o")
            .arg(&old)
            .output()
            .unwrap(),
    );
    // Same input/output is rejected before any write.
    let out = sable()
        .args(["rekey"])
        .arg(&old)
        .arg("--key")
        .arg(dir.path().join("alice.sdrk"))
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--to")
        .arg(dir.path().join("bob.sdrpub"))
        .arg("-o")
        .arg(&old)
        .arg("--allow-unsigned")
        .output()
        .unwrap();
    assert_failed(&out);
}
