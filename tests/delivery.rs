//! v1.3 delivery UX tests: `sable doctor` and `sable quickstart`.

use std::process::Command;

use tempfile::tempdir;

fn sable() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sable"))
}

#[test]
fn doctor_json_reports_healthy_environment() {
    let output = sable()
        .args(["doctor", "--json"])
        .output()
        .expect("run doctor");
    assert!(output.status.success(), "doctor failed: {output:?}");
    assert!(
        output.stderr.is_empty(),
        "doctor wrote stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("doctor --json must be valid JSON");
    assert_eq!(report["command"], "doctor");
    assert_eq!(report["ok"], true);
    assert_eq!(report["status"], "Format-Frozen, Unaudited");
    assert!(
        report["checks"].as_array().is_some_and(|checks| checks
            .iter()
            .any(|c| c["name"] == "temp_dir" && c["ok"] == true)),
        "doctor must check temp_dir: {report}"
    );
}

#[test]
fn doctor_rejects_missing_passphrase_file() {
    let dir = tempdir().expect("tempdir");
    let missing = dir.path().join("does-not-exist.txt");
    let output = sable()
        .args(["doctor", "--json", "--passphrase-file"])
        .arg(&missing)
        .output()
        .expect("run doctor");
    assert!(
        !output.status.success(),
        "missing passphrase file must fail"
    );
    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("doctor JSON on failure");
    assert_eq!(report["ok"], false);
    assert!(
        report["checks"].as_array().is_some_and(|checks| checks
            .iter()
            .any(|c| c["name"] == "passphrase_file" && c["ok"] == false)),
        "must report passphrase_file failure: {report}"
    );
    assert!(!output.stderr.is_empty());
}

#[cfg(unix)]
#[test]
fn doctor_rejects_world_readable_passphrase_file() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let dir = tempdir().expect("tempdir");
    let pass = dir.path().join("pass.txt");
    fs::write(&pass, "delivery-test-pass\n").expect("write pass file");
    fs::set_permissions(&pass, fs::Permissions::from_mode(0o644)).expect("chmod");
    let output = sable()
        .args(["doctor", "--json", "--passphrase-file"])
        .arg(&pass)
        .output()
        .expect("run doctor");
    assert!(!output.status.success(), "0644 passphrase file must fail");
    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("doctor JSON on failure");
    assert_eq!(report["ok"], false);
}

#[test]
fn quickstart_runs_the_full_signed_flow() {
    let output = sable().arg("quickstart").output().expect("run quickstart");
    assert!(
        output.status.success(),
        "quickstart failed: {output:?}\nSTDOUT:\n{}\nSTDERR:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Quickstart tamamlandı"),
        "quickstart success marker missing: {stdout}"
    );
    assert!(
        stdout.contains("Gönderen imzası doğrulandı"),
        "quickstart must verify the sender signature: {stdout}"
    );
}
