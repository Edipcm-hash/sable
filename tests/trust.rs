//! v1.4 local trust-store tests.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::tempdir;

fn sable() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sable"))
}

fn run_ok(command: &mut Command) -> Output {
    let output = command.output().expect("run sable");
    assert!(
        output.status.success(),
        "command failed: {output:?}\nSTDOUT:\n{}\nSTDERR:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn pass_file(dir: &Path) -> std::path::PathBuf {
    let pass = dir.join("pass.txt");
    fs::write(&pass, "trust-store-test-passphrase\n").expect("write passphrase");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&pass, fs::Permissions::from_mode(0o600)).expect("chmod");
    }
    pass
}

#[test]
fn trust_add_check_remove_and_trusted_verify_decrypt() {
    let dir = tempdir().expect("tempdir");
    let pass = pass_file(dir.path());
    let store = dir.path().join("trusted.tsv");
    let key = dir.path().join("alice.sdrk");
    let pubkey = dir.path().join("alice.sdrpub");
    let sigpub = dir.path().join("alice.sigpub");
    let plain = dir.path().join("plain.txt");
    let container = dir.path().join("plain.txt.sdr");
    let restored = dir.path().join("restored.txt");
    fs::write(&plain, b"trust-store test payload\n").expect("write plain");

    run_ok(
        sable()
            .args(["keygen", "--out"])
            .arg(&key)
            .arg("--passphrase-file")
            .arg(&pass)
            .args([
                "--argon-mem-kib",
                "8192",
                "--argon-t",
                "1",
                "--argon-p",
                "1",
            ]),
    );
    assert!(pubkey.is_file() && sigpub.is_file());

    run_ok(
        sable()
            .arg("encrypt")
            .arg(&plain)
            .arg("--to")
            .arg(&pubkey)
            .arg("--sign")
            .arg(&key)
            .arg("--passphrase-file")
            .arg(&pass)
            .arg("--output")
            .arg(&container),
    );

    let base = |args: &[&str]| {
        let mut command = sable();
        command.env("SABLE_TRUST_STORE", &store);
        command.args(args);
        command
    };

    // Unknown signer must fail before any plaintext is published.
    let untrusted = base(&["verify", "--trusted", "--json"])
        .arg(&container)
        .output()
        .expect("untrusted verify");
    assert!(!untrusted.status.success());
    assert!(
        untrusted.stdout.is_empty(),
        "failed verify must not print JSON"
    );
    assert!(!untrusted.stderr.is_empty());

    let checked = run_ok(base(&["trust", "check", "--json"]).arg(&sigpub));
    let checked: serde_json::Value = serde_json::from_slice(&checked.stdout).expect("check JSON");
    assert_eq!(checked["trusted"], false);
    let fingerprint = checked["fingerprint_hex"]
        .as_str()
        .expect("fingerprint")
        .to_string();
    assert_eq!(fingerprint.len(), 64);

    run_ok(
        base(&["trust", "add"])
            .arg(&sigpub)
            .args(["--label", "Alice (test)"]),
    );
    let listed = run_ok(&mut base(&["trust", "list", "--json"]));
    let listed: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("list JSON");
    assert_eq!(listed["trusted"].as_array().map(Vec::len), Some(1));
    assert_eq!(listed["trusted"][0]["fingerprint_hex"], fingerprint);
    assert_eq!(listed["trusted"][0]["label"], "Alice (test)");

    let checked = run_ok(base(&["trust", "check", "--json"]).arg(&sigpub));
    let checked: serde_json::Value = serde_json::from_slice(&checked.stdout).expect("check JSON");
    assert_eq!(checked["trusted"], true);

    let verified = run_ok(base(&["verify", "--trusted", "--json"]).arg(&container));
    let verdict: serde_json::Value = serde_json::from_slice(&verified.stdout).expect("verify JSON");
    assert_eq!(verdict["signature_verified"], true);
    assert_eq!(verdict["signer_pinned"], true);
    assert_eq!(verdict["signer_fingerprint_hex"], fingerprint);

    let decrypted = run_ok(
        base(&[
            "decrypt",
            "--key",
            key.to_str().expect("key path"),
            "--passphrase-file",
            pass.to_str().expect("pass path"),
            "--trusted",
            "--json",
            "--output",
            restored.to_str().expect("out path"),
        ])
        .arg(&container),
    );
    let decrypted: serde_json::Value =
        serde_json::from_slice(&decrypted.stdout).expect("decrypt JSON");
    assert_eq!(decrypted["signature_verified"], true);
    assert_eq!(decrypted["signer_pinned"], true);
    assert_eq!(
        fs::read(&restored).expect("restored"),
        b"trust-store test payload\n"
    );

    run_ok(&mut base(&["trust", "remove", &fingerprint]));
    let mut verified_again = base(&["verify", "--trusted", "--json"]);
    verified_again.arg(&container);
    let failed = verified_again.output().expect("verify after remove");
    assert!(!failed.status.success());
    assert!(failed.stdout.is_empty());
    let listed = run_ok(&mut base(&["trust", "list", "--json"]));
    let listed: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("list JSON");
    assert_eq!(listed["trusted"].as_array().map(Vec::len), Some(0));
}

#[test]
fn corrupt_trust_store_fails_closed() {
    let dir = tempdir().expect("tempdir");
    let pass = pass_file(dir.path());
    let store = dir.path().join("trusted.tsv");
    fs::write(&store, "not-a-valid-fingerprint\tAlice\n").expect("write corrupt store");
    let sigpub = dir.path().join("alice.sigpub");
    run_ok(
        sable()
            .args(["keygen", "--out"])
            .arg(dir.path().join("alice.sdrk"))
            .arg("--passphrase-file")
            .arg(&pass)
            .args([
                "--argon-mem-kib",
                "8192",
                "--argon-t",
                "1",
                "--argon-p",
                "1",
            ]),
    );
    let output = sable()
        .env("SABLE_TRUST_STORE", &store)
        .args(["trust", "check"])
        .arg(&sigpub)
        .output()
        .expect("run trust check");
    assert!(!output.status.success(), "corrupt store must fail closed");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("güven deposu bozuk"),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
