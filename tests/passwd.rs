//! `sable passwd`: in-place passphrase change for an encrypted identity file.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn sable() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sable"))
}

fn assert_ok(output: &Output) {
    assert!(
        output.status.success(),
        "command failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn assert_failed(output: &Output) {
    assert!(
        !output.status.success(),
        "command unexpectedly succeeded\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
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

#[test]
fn passwd_changes_passphrase_without_changing_identity() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("old.txt");
    let new = dir.path().join("new.txt");
    write_pass(&old, "old-passphrase-123\n");
    write_pass(&new, "new-passphrase-456\n");
    let key = dir.path().join("alice.sdrk");
    let public_before = {
        assert_ok(
            &sable()
                .args(["keygen", "--out"])
                .arg(&key)
                .arg("--passphrase-file")
                .arg(&old)
                .output()
                .unwrap(),
        );
        fs::read(dir.path().join("alice.sdrpub")).unwrap()
    };
    let plain = dir.path().join("plain.txt");
    fs::write(&plain, b"passwd roundtrip").unwrap();
    let container = dir.path().join("msg.sdr");
    assert_ok(
        &sable()
            .args(["encrypt"])
            .arg(&plain)
            .arg("--to")
            .arg(dir.path().join("alice.sdrpub"))
            .arg("-o")
            .arg(&container)
            .output()
            .unwrap(),
    );

    // Wrong old passphrase must fail and leave the file usable with the old pass.
    assert_failed(
        &sable()
            .args(["passwd", "--key"])
            .arg(&key)
            .arg("--old-passphrase-file")
            .arg(&new)
            .arg("--new-passphrase-file")
            .arg(&old)
            .output()
            .unwrap(),
    );
    let before = fs::read(&key).unwrap();
    assert_eq!(fs::read(&key).unwrap(), before);

    assert_ok(
        &sable()
            .args(["passwd", "--key"])
            .arg(&key)
            .arg("--old-passphrase-file")
            .arg(&old)
            .arg("--new-passphrase-file")
            .arg(&new)
            .output()
            .unwrap(),
    );
    assert_eq!(
        fs::read(dir.path().join("alice.sdrpub")).unwrap(),
        public_before,
        "public files must stay unchanged"
    );

    // Old passphrase no longer works; new one does.
    let decoded = dir.path().join("decoded.txt");
    assert_failed(
        &sable()
            .args(["decrypt"])
            .arg(&container)
            .arg("--key")
            .arg(&key)
            .arg("--passphrase-file")
            .arg(&old)
            .arg("-o")
            .arg(&decoded)
            .output()
            .unwrap(),
    );
    assert_ok(
        &sable()
            .args(["decrypt"])
            .arg(&container)
            .arg("--key")
            .arg(&key)
            .arg("--passphrase-file")
            .arg(&new)
            .arg("-o")
            .arg(&decoded)
            .output()
            .unwrap(),
    );
    assert_eq!(fs::read(&decoded).unwrap(), b"passwd roundtrip");
}

#[test]
fn passwd_rejects_short_new_passphrase() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("old.txt");
    let short = dir.path().join("short.txt");
    write_pass(&old, "old-passphrase-123\n");
    write_pass(&short, "short\n");
    let key = dir.path().join("alice.sdrk");
    assert_ok(
        &sable()
            .args(["keygen", "--out"])
            .arg(&key)
            .arg("--passphrase-file")
            .arg(&old)
            .output()
            .unwrap(),
    );
    assert_failed(
        &sable()
            .args(["passwd", "--key"])
            .arg(&key)
            .arg("--old-passphrase-file")
            .arg(&old)
            .arg("--new-passphrase-file")
            .arg(&short)
            .output()
            .unwrap(),
    );
    // Old passphrase still works after the rejected change.
    let marker = dir.path().join("marker.txt");
    fs::write(&marker, b"still old").unwrap();
    let out = dir.path().join("msg.sdr");
    assert_ok(
        &sable()
            .args(["encrypt"])
            .arg(&marker)
            .arg("--to")
            .arg(dir.path().join("alice.sdrpub"))
            .arg("-o")
            .arg(&out)
            .output()
            .unwrap(),
    );
    let dec = dir.path().join("dec.txt");
    assert_ok(
        &sable()
            .args(["decrypt"])
            .arg(&out)
            .arg("--key")
            .arg(&key)
            .arg("--passphrase-file")
            .arg(&old)
            .arg("-o")
            .arg(&dec)
            .output()
            .unwrap(),
    );
}
