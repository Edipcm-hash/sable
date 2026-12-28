//! CLI tests for `sable recovery-split` / `recovery-combine`.
//!
//! These are functional checks of the offline threshold recovery shares; they
//! are not an audit of the secret-sharing implementation.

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

fn write_private(path: &Path, bytes: &[u8]) {
    fs::write(path, bytes).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    }
}

/// Creates an identity and returns (key, public key, signer public key).
fn make_identity(
    dir: &Path,
    name: &str,
    passphrase: &str,
) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
    let secret = dir.join(format!("{name}.sdrk"));
    let public = dir.join(format!("{name}.sdrpub"));
    let signer = dir.join(format!("{name}.sigpub"));
    let pass = dir.join(format!("{name}-pass.txt"));
    write_private(&pass, passphrase.as_bytes());
    let out = sable()
        .args(["keygen", "--out"])
        .arg(&secret)
        .arg("--passphrase-file")
        .arg(&pass)
        .output()
        .unwrap();
    assert_ok(&out);
    (secret, public, signer)
}

fn split(
    key: &Path,
    pass_file: &Path,
    out_dir: &Path,
    shares: u8,
    threshold: u8,
    force: bool,
) -> Output {
    let mut cmd = sable();
    cmd.args(["recovery-split", "--key"])
        .arg(key)
        .arg("--passphrase-file")
        .arg(pass_file)
        .arg("--shares")
        .arg(shares.to_string())
        .arg("--threshold")
        .arg(threshold.to_string())
        .arg("--out-dir")
        .arg(out_dir);
    if force {
        cmd.arg("--force");
    }
    cmd.output().unwrap()
}

fn combine(key: &Path, shares: &[&Path], output: &Path, force: bool) -> Output {
    let mut cmd = sable();
    cmd.args(["recovery-combine", "--key"]).arg(key);
    for share in shares {
        cmd.arg("--share").arg(share);
    }
    cmd.arg("-o").arg(output);
    if force {
        cmd.arg("--force");
    }
    cmd.output().unwrap()
}

#[test]
fn recovery_cli_roundtrip_and_recovered_passphrase_opens_identity() {
    let dir = tempfile::tempdir().unwrap();
    let passphrase = "correct horse battery staple";
    let (key, public, _signer) = make_identity(dir.path(), "alice", passphrase);
    let pass_file = dir.path().join("alice-pass.txt");
    let shares_dir = dir.path().join("shares");

    let out = split(&key, &pass_file, &shares_dir, 5, 3, false);
    assert_ok(&out);
    assert!(text(&out.stdout).contains("Kurtarma paylaşımları yazıldı"));
    assert!(text(&out.stdout).contains("eşik 3"));

    let share_paths: Vec<_> = (1..=5)
        .map(|i| shares_dir.join(format!("share-{i}-of-5.sable-recovery")))
        .collect();
    for path in &share_paths {
        assert!(path.is_file(), "missing share {}", path.display());
        let body = fs::read_to_string(path).unwrap();
        assert!(body.starts_with("-----BEGIN SABLE RECOVERY SHARE-----\n"));
        assert!(body.contains("threshold: 3\n"));
        assert!(body.contains("shares: 5\n"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(path).unwrap().permissions().mode();
            assert_eq!(mode & 0o077, 0, "share file must be owner-only");
        }
    }

    // Any three shares reconstruct the passphrase; use a non-prefix subset.
    let recovered = dir.path().join("recovered-pass.txt");
    let out = combine(
        &key,
        &[&share_paths[0], &share_paths[2], &share_paths[4]],
        &recovered,
        false,
    );
    assert_ok(&out);
    assert!(text(&out.stdout).contains("Kurtarılan parola yazıldı"));
    assert_eq!(fs::read(&recovered).unwrap(), passphrase.as_bytes());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&recovered).unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0, "recovered passphrase must be owner-only");
    }

    // The recovered passphrase is the same secret: it opens real containers.
    let plain = dir.path().join("message.txt");
    fs::write(&plain, b"recovered passphrase roundtrip").unwrap();
    let encrypted = dir.path().join("message.sdr");
    let out = sable()
        .args(["encrypt"])
        .arg(&plain)
        .arg("--to")
        .arg(&public)
        .arg("-o")
        .arg(&encrypted)
        .output()
        .unwrap();
    assert_ok(&out);
    let decrypted = dir.path().join("message.out");
    let out = sable()
        .args(["decrypt"])
        .arg(&encrypted)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&recovered)
        .arg("-o")
        .arg(&decrypted)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(
        fs::read(&decrypted).unwrap(),
        b"recovered passphrase roundtrip"
    );

    // Supplying all five shares also works.
    let all_output = dir.path().join("all-shares-pass.txt");
    let all_refs: Vec<&Path> = share_paths.iter().map(|p| p.as_path()).collect();
    let out = combine(&key, &all_refs, &all_output, false);
    assert_ok(&out);
    assert_eq!(fs::read(&all_output).unwrap(), passphrase.as_bytes());

    // Splitting again into the same directory with the same names is refused
    // without --force and succeeds with --force.
    let out = split(&key, &pass_file, &shares_dir, 5, 3, false);
    assert_failed(&out);
    let out = split(&key, &pass_file, &shares_dir, 5, 3, true);
    assert_ok(&out);

    // Existing output files are not overwritten without --force.
    let out = combine(
        &key,
        &[&share_paths[0], &share_paths[1], &share_paths[2]],
        &recovered,
        false,
    );
    assert_failed(&out);
    let out = combine(
        &key,
        &[&share_paths[0], &share_paths[1], &share_paths[2]],
        &recovered,
        true,
    );
    assert_ok(&out);
    assert_eq!(fs::read(&recovered).unwrap(), passphrase.as_bytes());
}

#[test]
fn recovery_cli_rejects_bad_parameters_wrong_shares_and_unsafe_outputs() {
    let dir = tempfile::tempdir().unwrap();
    let passphrase = "correct horse battery staple";
    let (key, _public, _signer) = make_identity(dir.path(), "alice", passphrase);
    let pass_file = dir.path().join("alice-pass.txt");
    let shares_dir = dir.path().join("shares");
    let out = split(&key, &pass_file, &shares_dir, 5, 3, false);
    assert_ok(&out);
    let share_paths: Vec<_> = (1..=5)
        .map(|i| shares_dir.join(format!("share-{i}-of-5.sable-recovery")))
        .collect();

    // Fewer than threshold shares fail and leave no output.
    let short = dir.path().join("short.txt");
    let out = combine(&key, &[&share_paths[0], &share_paths[1]], &short, false);
    assert_failed(&out);
    assert!(!short.exists());

    // Duplicate share is rejected.
    let duplicate = dir.path().join("duplicate.txt");
    let out = combine(
        &key,
        &[&share_paths[0], &share_paths[0], &share_paths[1]],
        &duplicate,
        false,
    );
    assert_failed(&out);
    assert!(!duplicate.exists());

    // A tampered share yields a wrong passphrase, which the .sdrk check rejects.
    let tampered_dir = dir.path().join("tampered");
    fs::create_dir_all(&tampered_dir).unwrap();
    let mut tampered_paths = Vec::new();
    for (i, path) in share_paths.iter().enumerate() {
        let target = tampered_dir.join(format!("share-{}.txt", i + 1));
        let mut body = fs::read_to_string(path).unwrap();
        if i == 0 {
            let marker = "data: ";
            let start = body.find(marker).unwrap() + marker.len();
            // Keep the first data byte (share index) intact and change a payload nibble.
            let pos = start + 2;
            let replacement = if body.as_bytes()[pos] == b'0' {
                '1'
            } else {
                '0'
            };
            body.replace_range(pos..pos + 1, &replacement.to_string());
        }
        fs::write(&target, body).unwrap();
        tampered_paths.push(target);
    }
    let tampered_out = dir.path().join("tampered-out.txt");
    let out = combine(
        &key,
        &[&tampered_paths[0], &tampered_paths[1], &tampered_paths[2]],
        &tampered_out,
        false,
    );
    assert_failed(&out);
    assert!(!tampered_out.exists());

    // Malformed share format is rejected before any output.
    let bad_format = tampered_dir.join("bad-format.txt");
    let body = fs::read_to_string(&share_paths[1]).unwrap();
    fs::write(&bad_format, body.replace("version: 1", "version: 2")).unwrap();
    let bad_format_out = dir.path().join("bad-format-out.txt");
    let out = combine(
        &key,
        &[&share_paths[0], &bad_format, &share_paths[2]],
        &bad_format_out,
        false,
    );
    assert_failed(&out);
    assert!(!bad_format_out.exists());

    // Mixing two different sets of the same identity is rejected.
    let second_dir = dir.path().join("shares-b");
    let out = split(&key, &pass_file, &second_dir, 5, 3, false);
    assert_ok(&out);
    let second_share = second_dir.join("share-2-of-5.sable-recovery");
    let mixed = dir.path().join("mixed.txt");
    let out = combine(
        &key,
        &[&share_paths[0], &second_share, &share_paths[2]],
        &mixed,
        false,
    );
    assert_failed(&out);
    assert!(!mixed.exists());

    // Shares for one identity do not open a different identity.
    let (bob_key, _bob_public, _bob_signer) =
        make_identity(dir.path(), "bob", "another strong passphrase");
    let wrong_identity = dir.path().join("wrong-identity.txt");
    let out = combine(
        &bob_key,
        &[&share_paths[0], &share_paths[1], &share_paths[2]],
        &wrong_identity,
        false,
    );
    assert_failed(&out);
    assert!(!wrong_identity.exists());

    // Output must not overwrite the identity file or a share file.
    let key_before = fs::read(&key).unwrap();
    let out = combine(
        &key,
        &[&share_paths[0], &share_paths[1], &share_paths[2]],
        &key,
        true,
    );
    assert_failed(&out);
    assert_eq!(fs::read(&key).unwrap(), key_before);
    let share_before = fs::read(&share_paths[0]).unwrap();
    let out = combine(
        &key,
        &[&share_paths[0], &share_paths[1], &share_paths[2]],
        &share_paths[0],
        true,
    );
    assert_failed(&out);
    assert_eq!(fs::read(&share_paths[0]).unwrap(), share_before);

    // Invalid split parameters fail without creating the output directory.
    for (shares, threshold) in [(1u8, 2u8), (5, 1), (5, 6), (33, 3)] {
        let out_dir = dir.path().join(format!("bad-{shares}-{threshold}"));
        let out = split(&key, &pass_file, &out_dir, shares, threshold, false);
        assert_failed(&out);
        assert!(
            !out_dir.exists(),
            "out dir should not exist for {shares}/{threshold}"
        );
    }

    // A wrong passphrase is rejected before creating shares.
    let wrong_pass = dir.path().join("wrong-pass.txt");
    write_private(&wrong_pass, b"not the identity passphrase");
    let wrong_out_dir = dir.path().join("wrong-pass-shares");
    let out = split(&key, &wrong_pass, &wrong_out_dir, 5, 3, false);
    assert_failed(&out);
    assert!(!wrong_out_dir.exists());
}
