//! Freeze candidate for Sable's machine-readable CLI JSON contract (vB-0.8).

use std::collections::BTreeSet;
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

fn object_with_exact_keys(
    output: &Output,
    expected: &[&str],
) -> serde_json::Map<String, serde_json::Value> {
    assert_ok(output);
    assert!(
        output.stderr.is_empty(),
        "success JSON commands must keep stderr empty"
    );
    let value: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("machine output must be valid JSON");
    let object = value
        .as_object()
        .expect("machine output must be a JSON object");
    let actual: BTreeSet<&str> = object.keys().map(String::as_str).collect();
    let expected: BTreeSet<&str> = expected.iter().copied().collect();
    assert_eq!(actual, expected, "JSON object keys changed");
    object.clone()
}

fn assert_hex(value: &serde_json::Value, chars: usize, field: &str) {
    let text = value
        .as_str()
        .unwrap_or_else(|| panic!("{field} must be a string"));
    assert_eq!(text.len(), chars, "{field} length changed");
    assert!(
        text.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "{field} must be lowercase hex"
    );
}

#[test]
fn json_contract_fields_types_and_failure_shape_are_stable() {
    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();
    let pass = base.join("pass.txt");
    fs::write(&pass, "json-contract-test-passphrase").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&pass, fs::Permissions::from_mode(0o600)).unwrap();
    }
    let key = base.join("alice.sdrk");
    let pubkey = base.join("alice.sdrpub");
    let sigpub = base.join("alice.sigpub");

    let out = sable()
        .arg("keygen")
        .arg("--out")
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
        ])
        .output()
        .unwrap();
    assert_ok(&out);
    fs::write(base.join("plain.bin"), b"json contract fixture").unwrap();
    let signed = base.join("signed.sdr");
    let out = sable()
        .arg("encrypt")
        .arg(base.join("plain.bin"))
        .arg("--to")
        .arg(&pubkey)
        .arg("--sign")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(&signed)
        .output()
        .unwrap();
    assert_ok(&out);

    let recipient = object_with_exact_keys(
        &sable()
            .arg("identity")
            .arg(&pubkey)
            .args(["--json"])
            .output()
            .unwrap(),
        &["kind", "recipient_id_hex", "fingerprint_hex", "size_bytes"],
    );
    assert_eq!(recipient["kind"], "recipient");
    assert!(recipient["kind"].is_string());
    assert_hex(&recipient["recipient_id_hex"], 32, "recipient_id_hex");
    assert_hex(&recipient["fingerprint_hex"], 64, "fingerprint_hex");
    assert_eq!(recipient["size_bytes"], 1216);
    assert!(recipient["size_bytes"].is_number());

    let signer = object_with_exact_keys(
        &sable()
            .arg("identity")
            .arg(&sigpub)
            .args(["--json"])
            .output()
            .unwrap(),
        &["kind", "fingerprint_hex", "size_bytes"],
    );
    assert_eq!(signer["kind"], "signer");
    assert!(signer["kind"].is_string());
    assert_hex(&signer["fingerprint_hex"], 64, "signer fingerprint_hex");
    assert_eq!(signer["size_bytes"], 1984);
    assert!(signer["size_bytes"].is_number());
    assert!(!signer.contains_key("recipient_id_hex"));

    let inspect = object_with_exact_keys(
        &sable()
            .arg("inspect")
            .arg(&signed)
            .args(["--json"])
            .output()
            .unwrap(),
        &[
            "version",
            "suite",
            "chunk_size",
            "file_id_hex",
            "recipients",
            "signature_present",
            "signature_verified",
        ],
    );
    assert_eq!(inspect["version"], 2);
    assert!(inspect["version"].is_number());
    assert_eq!(inspect["suite"], 1);
    assert!(inspect["suite"].is_number());
    assert_eq!(inspect["chunk_size"], 65536);
    assert!(inspect["chunk_size"].is_number());
    assert_hex(&inspect["file_id_hex"], 32, "file_id_hex");
    let recipients = inspect["recipients"].as_array().unwrap();
    assert_eq!(recipients.len(), 1);
    let recipient_entry = recipients[0].as_object().unwrap();
    assert_eq!(recipient_entry.len(), 1);
    assert_hex(
        &recipient_entry["recipient_id_hex"],
        32,
        "recipients[0].recipient_id_hex",
    );
    assert!(inspect["signature_present"].is_boolean());
    assert_eq!(inspect["signature_present"], true);
    // v1.2: inspect never verifies signatures, so this value is null ("not checked").
    // A boolean `true` only appears in verify --json / decrypt --json success output.
    assert!(inspect["signature_verified"].is_null());

    let verify = object_with_exact_keys(
        &sable()
            .arg("verify")
            .arg(&signed)
            .arg("--from")
            .arg(&sigpub)
            .args(["--json"])
            .output()
            .unwrap(),
        &[
            "format_version",
            "signature_verified",
            "signer_fingerprint_hex",
            "signer_pinned",
        ],
    );
    assert_eq!(verify["format_version"], 2);
    assert!(verify["format_version"].is_number());
    assert_eq!(verify["signature_verified"], true);
    assert!(verify["signature_verified"].is_boolean());
    assert_hex(
        &verify["signer_fingerprint_hex"],
        64,
        "signer_fingerprint_hex",
    );
    assert_eq!(verify["signer_pinned"], true);
    assert!(verify["signer_pinned"].is_boolean());

    let unpinned = object_with_exact_keys(
        &sable()
            .arg("verify")
            .arg(&signed)
            .args(["--json"])
            .output()
            .unwrap(),
        &[
            "format_version",
            "signature_verified",
            "signer_fingerprint_hex",
            "signer_pinned",
        ],
    );
    assert_eq!(unpinned["signer_pinned"], false);
    assert!(unpinned["signer_pinned"].is_boolean());

    // Unsigned v1: inspect reports version 1 / no signature; verify refuses it.
    let unsigned = base.join("unsigned.sdr");
    let out = sable()
        .arg("encrypt")
        .arg(base.join("plain.bin"))
        .arg("--to")
        .arg(&pubkey)
        .arg("--output")
        .arg(&unsigned)
        .output()
        .unwrap();
    assert_ok(&out);
    let unsigned_inspect = object_with_exact_keys(
        &sable()
            .arg("inspect")
            .arg(&unsigned)
            .args(["--json"])
            .output()
            .unwrap(),
        &[
            "version",
            "suite",
            "chunk_size",
            "file_id_hex",
            "recipients",
            "signature_present",
            "signature_verified",
        ],
    );
    assert_eq!(unsigned_inspect["version"], 1);
    assert!(unsigned_inspect["version"].is_number());
    assert_eq!(unsigned_inspect["signature_present"], false);
    assert!(unsigned_inspect["signature_present"].is_boolean());
    // Same rule as the signed case: inspect does not verify, so the value is null.
    assert!(unsigned_inspect["signature_verified"].is_null());
    let v1_verify = sable()
        .arg("verify")
        .arg(&unsigned)
        .args(["--json"])
        .output()
        .unwrap();
    assert!(
        !v1_verify.status.success(),
        "verify must refuse unsigned v1"
    );
    assert!(
        v1_verify.stdout.is_empty(),
        "v1 verify failure must not print JSON"
    );
    assert!(!v1_verify.stderr.is_empty());

    // CLI input errors keep the same stdout/stderr shape.
    for bad_out in [
        sable()
            .arg("inspect")
            .arg(base.join("missing.sdr"))
            .args(["--json"])
            .output()
            .unwrap(),
        sable()
            .arg("identity")
            .arg(base.join("missing.sdrpub"))
            .args(["--json"])
            .output()
            .unwrap(),
    ] {
        assert!(!bad_out.status.success());
        assert!(
            bad_out.stdout.is_empty(),
            "input failure must not print success JSON"
        );
        assert!(!bad_out.stderr.is_empty());
    }

    // Failures keep stdout empty (no success JSON) and explain the failure on stderr.
    let mut tampered = fs::read(&signed).unwrap();
    let middle = tampered.len() / 2;
    tampered[middle] ^= 0x01;
    let bad = base.join("tampered.sdr");
    fs::write(&bad, &tampered).unwrap();
    let failed = sable()
        .arg("verify")
        .arg(&bad)
        .args(["--json"])
        .output()
        .unwrap();
    assert!(!failed.status.success(), "tampered verify must fail");
    assert!(
        failed.stdout.is_empty(),
        "failure must not print success JSON"
    );
    assert!(
        !failed.stderr.is_empty(),
        "failure must explain itself on stderr"
    );
    let stderr = text(&failed.stderr);
    assert!(
        !stderr.contains("gönderen imzası doğrulanamadı: gönderen imzası doğrulanamadı"),
        "verify error prefix must not be duplicated"
    );
}

#[test]
fn json_contract_decrypt_json_success_field_set_is_exact() {
    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();
    let pass = base.join("pass.txt");
    fs::write(&pass, "json-contract-decrypt-parola").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&pass, fs::Permissions::from_mode(0o600)).unwrap();
    }
    let key = base.join("alice.sdrk");
    let pubkey = base.join("alice.sdrpub");
    let sigpub = base.join("alice.sigpub");

    let out = sable()
        .arg("keygen")
        .arg("--out")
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
        ])
        .output()
        .unwrap();
    assert_ok(&out);

    fs::write(base.join("plain.bin"), b"decrypt json contract fixture").unwrap();
    let signed = base.join("signed.sdr");
    let out = sable()
        .arg("encrypt")
        .arg(base.join("plain.bin"))
        .arg("--to")
        .arg(&pubkey)
        .arg("--sign")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(&signed)
        .output()
        .unwrap();
    assert_ok(&out);
    let unsigned = base.join("unsigned.sdr");
    let out = sable()
        .arg("encrypt")
        .arg(base.join("plain.bin"))
        .arg("--to")
        .arg(&pubkey)
        .arg("--output")
        .arg(&unsigned)
        .output()
        .unwrap();
    assert_ok(&out);

    let expected: BTreeSet<&str> = BTreeSet::from([
        "format_version",
        "signature_verified",
        "signer_fingerprint_hex",
        "signer_pinned",
    ]);

    // v2 imzalı + --from: sabitlenmiş gönderen. (decrypt --json başarıda
    // stderr'e uyarı yazabilir; bu yüzden yalnızca stdout JSON'u denetlenir.)
    let out = sable()
        .arg("decrypt")
        .arg(&signed)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--from")
        .arg(&sigpub)
        .arg("--output")
        .arg(base.join("clear-v2.bin"))
        .arg("--json")
        .output()
        .unwrap();
    assert_ok(&out);
    let value: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("decrypt --json must be valid JSON");
    let object = value
        .as_object()
        .expect("decrypt --json must be a JSON object");
    let actual: BTreeSet<&str> = object.keys().map(String::as_str).collect();
    assert_eq!(actual, expected, "decrypt --json (v2) object keys changed");
    assert_eq!(object["format_version"], 2);
    assert!(object["format_version"].is_number());
    assert_eq!(object["signature_verified"], true);
    assert!(object["signature_verified"].is_boolean());
    assert_eq!(object["signer_pinned"], true);
    assert!(object["signer_pinned"].is_boolean());
    assert_hex(
        &object["signer_fingerprint_hex"],
        64,
        "signer_fingerprint_hex",
    );

    // v1 imzasız: başarılı çözme, imza alanları yok/sabit.
    let out = sable()
        .arg("decrypt")
        .arg(&unsigned)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(base.join("clear-v1.bin"))
        .arg("--json")
        .output()
        .unwrap();
    assert_ok(&out);
    let value: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("decrypt --json must be valid JSON");
    let object = value
        .as_object()
        .expect("decrypt --json must be a JSON object");
    let actual: BTreeSet<&str> = object.keys().map(String::as_str).collect();
    assert_eq!(actual, expected, "decrypt --json (v1) object keys changed");
    assert_eq!(object["format_version"], 1);
    assert!(object["format_version"].is_number());
    assert_eq!(object["signature_verified"], false);
    assert!(object["signature_verified"].is_boolean());
    assert_eq!(object["signer_pinned"], false);
    assert!(object["signer_pinned"].is_boolean());
    assert!(
        object["signer_fingerprint_hex"].is_null(),
        "v1 decrypt --json fingerprint must be null"
    );

    // Hata yolunda stdout boş kalmalı.
    let mut tampered = fs::read(&signed).unwrap();
    let middle = tampered.len() / 2;
    tampered[middle] ^= 0x01;
    let bad = base.join("tampered.sdr");
    fs::write(&bad, &tampered).unwrap();
    let failed = sable()
        .arg("decrypt")
        .arg(&bad)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(base.join("clear-bad.bin"))
        .arg("--json")
        .output()
        .unwrap();
    assert!(!failed.status.success(), "tampered decrypt must fail");
    assert!(
        failed.stdout.is_empty(),
        "failure must not print success JSON"
    );
    assert!(
        !failed.stderr.is_empty(),
        "failure must explain itself on stderr"
    );
}
