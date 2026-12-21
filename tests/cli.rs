//! Sable CLI duman (smoke) testleri: gerçek `sable` ikilisini süreç olarak çalıştırır.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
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
        "komut başarısız (exit {:?})\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        text(&output.stdout),
        text(&output.stderr)
    );
}

fn assert_failed(output: &Output) {
    assert!(
        !output.status.success(),
        "komut başarılı olmamalıydı\nstdout:\n{}\nstderr:\n{}",
        text(&output.stdout),
        text(&output.stderr)
    );
}

fn write_pass(path: &Path, value: &str) {
    // v1.2'den itibaren CLI, Unix'te başkalarınca okunabilir parola dosyalarını
    // reddediyor; bu yüzden test yardımcıları 0600 izinle yazar.
    fs::write(path, value).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    }
}

/// Parola dosyasını Unix'te 0600 ile yazar; CLI artık dünyaca okunabilir
/// parola dosyalarını reddettiği için yeni testler özel (0600) izin kullanır.
#[cfg(unix)]
fn write_private_pass(path: &Path, value: &str) {
    use std::os::unix::fs::PermissionsExt;
    fs::write(path, value).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
}

#[cfg(not(unix))]
fn write_private_pass(path: &Path, value: &str) {
    fs::write(path, value).unwrap();
}

fn leftover_backups(base: &Path) -> Vec<String> {
    fs::read_dir(base)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(".sable-backup-"))
        .collect()
}

fn leftover_temp_outputs(base: &Path) -> Vec<String> {
    fs::read_dir(base)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(".sable-out-"))
        .collect()
}

fn keygen(base: &Path, pass: &Path, name: &str) {
    let key = base.join(format!("{name}.sdrk"));
    let out = sable()
        .args(["keygen", "--out"])
        .arg(&key)
        .arg("--passphrase-file")
        .arg(pass)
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
    assert!(key.is_file());
}

#[test]
fn cli_keygen_encrypt_decrypt_inspect_workflow() {
    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();

    let alice_pass = base.join("alice.pass");
    let bob_pass = base.join("bob.pass");
    let wrong_pass = base.join("wrong.pass");
    write_pass(&alice_pass, "alice-parola-1234");
    write_pass(&bob_pass, "bob-parola-5678");
    write_pass(&wrong_pass, "yanlis-parola-0000");

    let alice_key = base.join("alice.sdrk");
    let alice_pub = base.join("alice.sdrpub");
    let alice_sigpub = base.join("alice.sigpub");
    let bob_key = base.join("bob.sdrk");
    let bob_pub = base.join("bob.sdrpub");

    // --- keygen ---
    let out = sable()
        .args(["keygen", "--out"])
        .arg(&alice_key)
        .arg("--passphrase-file")
        .arg(&alice_pass)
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
    assert!(text(&out.stdout).contains("Kimlik oluşturuldu."));
    assert!(text(&out.stderr).contains("UYARI"));
    assert!(alice_key.is_file());
    assert!(
        alice_pub.is_file(),
        "varsayılan açık anahtar yolu alice.sdrpub olmalı"
    );
    assert!(
        alice_sigpub.is_file(),
        "varsayılan imza açık anahtarı yolu alice.sigpub olmalı"
    );
    let secret_bytes = fs::read(&alice_key).unwrap();
    assert_eq!(&secret_bytes[..4], b"SBLK");
    assert_eq!(secret_bytes.len(), 2562);
    let public_text = fs::read_to_string(&alice_pub).unwrap();
    assert!(public_text.starts_with("sable-pub-v1:"));
    let own_public_len = public_text.trim_end().len();
    assert_eq!(own_public_len, "sable-pub-v1:".len() + 1216 * 2);
    let signer_text = fs::read_to_string(&alice_sigpub).unwrap();
    assert!(signer_text.starts_with("sable-sign-pub-v1:"));
    assert_eq!(
        signer_text.trim_end().len(),
        "sable-sign-pub-v1:".len() + 1984 * 2
    );

    let out = sable()
        .args(["keygen", "--out"])
        .arg(&bob_key)
        .arg("--passphrase-file")
        .arg(&bob_pass)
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
    assert!(bob_pub.is_file());

    // Var olan gizli anahtarın üzerine sessizce yazılmamalı.
    let out = sable()
        .args(["keygen", "--out"])
        .arg(&alice_key)
        .arg("--passphrase-file")
        .arg(&alice_pass)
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
    assert_failed(&out);
    assert_eq!(fs::read(&alice_key).unwrap(), secret_bytes);

    // --- identity ---
    let out = sable().arg("identity").arg(&alice_pub).output().unwrap();
    assert_ok(&out);
    let identity_stdout = text(&out.stdout);
    assert!(identity_stdout.contains("Alıcı kimliği (recipient id): "));
    assert!(identity_stdout.contains("Açık anahtar boyutu         : 1216 bayt"));

    let out = sable()
        .args(["identity", "--json"])
        .arg(&alice_pub)
        .output()
        .unwrap();
    assert_ok(&out);
    let identity_json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("identity --json geçerli JSON olmalı");
    assert_eq!(identity_json["kind"], "recipient");
    assert_eq!(identity_json["size_bytes"], 1216);
    let recipient_id_hex = identity_json["recipient_id_hex"].as_str().unwrap();
    assert_eq!(recipient_id_hex.len(), 32);
    assert!(recipient_id_hex
        .bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    let recipient_fingerprint = identity_json["fingerprint_hex"].as_str().unwrap();
    assert_eq!(recipient_fingerprint.len(), 64);
    assert!(recipient_fingerprint
        .bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));

    // --- encrypt (iki alıcı, varsayılan çıktı adı) ---
    let input = base.join("veri.bin");
    let plaintext: Vec<u8> = (0..(2 * 65536 + 123)).map(|i| (i % 251) as u8).collect();
    fs::write(&input, &plaintext).unwrap();
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&alice_pub)
        .arg("--to")
        .arg(&bob_pub)
        .output()
        .unwrap();
    assert_ok(&out);
    assert!(text(&out.stdout).contains("Alıcı sayısı: 2"));
    let container = base.join("veri.bin.sdr");
    assert!(container.is_file());
    let container_bytes = fs::read(&container).unwrap();
    assert_eq!(&container_bytes[..4], b"SBLE");
    assert!(container_bytes.len() > 2 * 1196 + 39);

    // --- inspect ---
    let out = sable().arg("inspect").arg(&container).output().unwrap();
    assert_ok(&out);
    let inspect_stdout = text(&out.stdout);
    assert!(inspect_stdout.contains("Sable konteyneri"));
    assert!(inspect_stdout.contains("Biçim sürümü   : 1"));
    assert!(inspect_stdout.contains("Alıcı sayısı   : 2"));
    assert!(inspect_stdout.contains("AES-256-GCM"));
    assert!(inspect_stdout.contains("ML-KEM-768"));

    let out = sable()
        .args(["inspect", "--json"])
        .arg(&container)
        .output()
        .unwrap();
    assert_ok(&out);
    let inspect_json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("inspect --json geçerli JSON olmalı");
    assert_eq!(inspect_json["version"], 1);
    assert_eq!(inspect_json["suite"], 1);
    assert_eq!(inspect_json["chunk_size"], 65536);
    assert_eq!(inspect_json["recipients"].as_array().unwrap().len(), 2);
    assert_eq!(inspect_json["signature_present"], false);
    // v1.2: inspect imza doğrulaması yapmaz; değer null'dır (kontrol edilmedi).
    assert_eq!(inspect_json["signature_verified"], serde_json::Value::Null);
    let file_id_hex = inspect_json["file_id_hex"].as_str().unwrap();
    assert_eq!(file_id_hex.len(), 32);
    assert!(file_id_hex
        .bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    for recipient in inspect_json["recipients"].as_array().unwrap() {
        let id = recipient["recipient_id_hex"].as_str().unwrap();
        assert_eq!(id.len(), 32);
        assert!(id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    }

    // --- her iki alıcı da çözebilmeli ---
    let alice_out = base.join("alice-out.bin");
    let bob_out = base.join("bob-out.bin");
    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&alice_key)
        .arg("--passphrase-file")
        .arg(&alice_pass)
        .arg("--output")
        .arg(&alice_out)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&alice_out).unwrap(), plaintext);

    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&bob_key)
        .arg("--passphrase-file")
        .arg(&bob_pass)
        .arg("--output")
        .arg(&bob_out)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&bob_out).unwrap(), plaintext);

    // --- yanlış parola: çıkış dosyası oluşmamalı ---
    let wrong_out = base.join("wrong-out.bin");
    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&alice_key)
        .arg("--passphrase-file")
        .arg(&wrong_pass)
        .arg("--output")
        .arg(&wrong_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("kimlik doğrulama başarısız"));
    assert!(!wrong_out.exists());

    // --- var olan çıktının üzerine --force olmadan yazılmamalı ---
    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&alice_key)
        .arg("--passphrase-file")
        .arg(&alice_pass)
        .arg("--output")
        .arg(&alice_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("zaten var"));
    assert_eq!(fs::read(&alice_out).unwrap(), plaintext);

    // --- --force ile üzerine yazılabilmeli ---
    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&alice_key)
        .arg("--passphrase-file")
        .arg(&alice_pass)
        .arg("--output")
        .arg(&alice_out)
        .arg("--force")
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&alice_out).unwrap(), plaintext);

    // --- --force normal olmayan çıktıyı (dizin/bağlantı) yedekleyip değiştirmemeli ---
    let existing_dir = base.join("mevcut-dizin");
    fs::create_dir(&existing_dir).unwrap();
    let sentinel = existing_dir.join("koru.txt");
    fs::write(&sentinel, b"keep").unwrap();
    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&alice_key)
        .arg("--passphrase-file")
        .arg(&alice_pass)
        .arg("--output")
        .arg(&existing_dir)
        .arg("--force")
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("normal dosya değil"));
    assert!(existing_dir.is_dir());
    assert_eq!(fs::read(&sentinel).unwrap(), b"keep");
    let backups: Vec<String> = fs::read_dir(base)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(".sable-backup-"))
        .collect();
    assert!(
        backups.is_empty(),
        "dizin yedeği oluşturulmamalı: {backups:?}"
    );

    let encrypt_dir = base.join("mevcut-encrypt-dizini");
    fs::create_dir(&encrypt_dir).unwrap();
    let encrypt_sentinel = encrypt_dir.join("koru.txt");
    fs::write(&encrypt_sentinel, b"keep encrypt").unwrap();
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&alice_pub)
        .arg("--output")
        .arg(&encrypt_dir)
        .arg("--force")
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("normal dosya değil"));
    assert!(encrypt_dir.is_dir());
    assert_eq!(fs::read(&encrypt_sentinel).unwrap(), b"keep encrypt");
    let backups: Vec<String> = fs::read_dir(base)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(".sable-backup-"))
        .collect();
    assert!(
        backups.is_empty(),
        "encrypt dizin yedeği bırakmamalı: {backups:?}"
    );

    // Symlink-to-file outputs must also be rejected without touching the target.
    let link_target = base.join("symlink-target.txt");
    fs::write(&link_target, b"symlink target").unwrap();
    let link_path = base.join("symlink-output");
    #[cfg(unix)]
    let linked = {
        std::os::unix::fs::symlink(&link_target, &link_path).unwrap();
        true
    };
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_file(&link_target, &link_path).is_ok();
    #[cfg(not(any(unix, windows)))]
    let linked = false;
    if linked {
        let out = sable()
            .arg("decrypt")
            .arg(&container)
            .arg("--key")
            .arg(&alice_key)
            .arg("--passphrase-file")
            .arg(&alice_pass)
            .arg("--output")
            .arg(&link_path)
            .arg("--force")
            .output()
            .unwrap();
        assert_failed(&out);
        assert!(text(&out.stderr).contains("normal dosya değil"));
        assert_eq!(fs::read(&link_target).unwrap(), b"symlink target");
        assert!(fs::symlink_metadata(&link_path)
            .unwrap()
            .file_type()
            .is_symlink());
    }
}

#[test]
fn cli_wrong_key_tamper_and_truncation_never_publish_output() {
    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();
    let pass = base.join("pass.txt");
    write_pass(&pass, "cli-test-parola-123");
    let key_path = base.join("id.sdrk");
    let pub_path = base.join("id.sdrpub");

    let out = sable()
        .args(["keygen", "--out"])
        .arg(&key_path)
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

    let input = base.join("kucuk.txt");
    fs::write(&input, b"kucuk ama gercek bir duz metin").unwrap();
    let container = base.join("kucuk.txt.sdr");
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&pub_path)
        .arg("--output")
        .arg(&container)
        .output()
        .unwrap();
    assert_ok(&out);

    // Yanlış kimlik: başka bir gizli anahtar.
    let other_key = base.join("other.sdrk");
    let other_pass = base.join("other.pass");
    write_pass(&other_pass, "baska-parola-9876");
    let out = sable()
        .args(["keygen", "--out"])
        .arg(&other_key)
        .arg("--passphrase-file")
        .arg(&other_pass)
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
    let wrong_key_out = base.join("wrongkey.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&other_key)
        .arg("--passphrase-file")
        .arg(&other_pass)
        .arg("--output")
        .arg(&wrong_key_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("kimlik doğrulama başarısız"));
    assert!(!wrong_key_out.exists());

    let good_bytes = fs::read(&container).unwrap();

    // Şifreli gövdede tek bit değişikliği.
    let mut tampered = good_bytes.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0x01;
    let tampered_path = base.join("bozuk.sdr");
    fs::write(&tampered_path, &tampered).unwrap();
    let tampered_out = base.join("bozuk.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&tampered_path)
        .arg("--key")
        .arg(&key_path)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(&tampered_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("kimlik doğrulama başarısız"));
    assert!(!tampered_out.exists(), "bozuk çıktı yayınlanmamalı");

    // Kesilmiş konteyner.
    let truncated_path = base.join("kesik.sdr");
    fs::write(&truncated_path, &good_bytes[..good_bytes.len() - 3]).unwrap();
    let truncated_out = base.join("kesik.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&truncated_path)
        .arg("--key")
        .arg(&key_path)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(&truncated_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(!truncated_out.exists());

    // Girdi ile çıktı aynı dosya olamaz: girdi korunmalı.
    let before = fs::read(&container).unwrap();
    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&key_path)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(&container)
        .arg("--force")
        .output()
        .unwrap();
    assert_failed(&out);
    assert_eq!(fs::read(&container).unwrap(), before);

    // Çıktı gizli anahtarın üzerine yazılmamalı.
    let key_before = fs::read(&key_path).unwrap();
    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&key_path)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(&key_path)
        .arg("--force")
        .output()
        .unwrap();
    assert_failed(&out);
    assert_eq!(fs::read(&key_path).unwrap(), key_before);
}

#[test]
fn cli_encrypt_rejects_missing_input_and_bad_public_key() {
    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();
    let out_of_nowhere = PathBuf::from("olmayan-dosya.txt");
    let out = sable()
        .arg("encrypt")
        .arg(base.join("yok.txt"))
        .arg("--to")
        .arg(out_of_nowhere)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(!text(&out.stderr).is_empty());

    let bad_pub = base.join("bozuk.sdrpub");
    fs::write(&bad_pub, "sable-pub-v1:zzzz").unwrap();
    let input = base.join("girdi.txt");
    fs::write(&input, b"abc").unwrap();
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&bad_pub)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(!base.join("girdi.txt.sdr").exists());

    let out = sable()
        .args(["identity", "--json"])
        .arg(&bad_pub)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(out.stdout.is_empty(), "hata halinde JSON basılmamalı");
}

#[test]
fn cli_signed_container_verify_from_and_tamper() {
    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();
    let pass = base.join("alice.pass");
    write_pass(&pass, "alice-alpha-parola-123");
    let key = base.join("alice.sdrk");
    let pubkey = base.join("alice.sdrpub");
    let sigpub = base.join("alice.sigpub");

    let out = sable()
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
        ])
        .output()
        .unwrap();
    assert_ok(&out);
    assert!(sigpub.is_file());

    let out = sable().arg("identity").arg(&sigpub).output().unwrap();
    assert_ok(&out);
    assert!(text(&out.stdout).contains("İmza açık anahtarı (Ed25519 + ML-DSA-65)"));

    let out = sable()
        .args(["identity", "--json"])
        .arg(&sigpub)
        .output()
        .unwrap();
    assert_ok(&out);
    let signer_identity_json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("identity --json geçerli JSON olmalı");
    assert_eq!(signer_identity_json["kind"], "signer");
    assert_eq!(signer_identity_json["size_bytes"], 1984);
    assert!(
        signer_identity_json.get("recipient_id_hex").is_none(),
        "signer JSON'u recipient_id_hex içermemeli"
    );
    let signer_fingerprint = signer_identity_json["fingerprint_hex"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(signer_fingerprint.len(), 64);
    assert!(signer_fingerprint
        .bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));

    let input = base.join("mesaj.txt");
    fs::write(&input, b"imzali gizli mesaj").unwrap();
    let signed = base.join("mesaj.txt.sdr");
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&pubkey)
        .arg("--sign")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .output()
        .unwrap();
    assert_ok(&out);
    assert!(text(&out.stdout).contains("İmza: Ed25519 + ML-DSA-65 (v2)"));
    assert!(signed.is_file());

    let out = sable().arg("inspect").arg(&signed).output().unwrap();
    assert_ok(&out);
    assert!(text(&out.stdout).contains("Biçim sürümü   : 2"));
    assert!(text(&out.stdout).contains("v2 imza footer'ı"));

    let out = sable()
        .args(["inspect", "--json"])
        .arg(&signed)
        .output()
        .unwrap();
    assert_ok(&out);
    let signed_json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("inspect --json geçerli JSON olmalı");
    assert_eq!(signed_json["version"], 2);
    assert_eq!(signed_json["suite"], 1);
    assert_eq!(signed_json["chunk_size"], 65536);
    assert_eq!(signed_json["recipients"].as_array().unwrap().len(), 1);
    let signed_file_id = signed_json["file_id_hex"].as_str().unwrap();
    assert_eq!(signed_file_id.len(), 32);
    assert!(signed_file_id
        .bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    assert_eq!(signed_json["signature_present"], true);
    // v1.2: inspect imza doğrulaması yapmaz; değer null'dır (kontrol edilmedi).
    assert_eq!(signed_json["signature_verified"], serde_json::Value::Null);

    // verify, şifre çözmeden imzayı doğrular; parmak izi gösterir ve --from ile sabitlenir.
    let out = sable().arg("verify").arg(&signed).output().unwrap();
    assert_ok(&out);
    let stdout = text(&out.stdout);
    assert!(stdout.contains("Gönderen imzası doğrulandı (Ed25519 + ML-DSA-65)."));
    assert!(stdout.contains("İmza parmak izi: "));
    assert!(stdout.contains("--from <sigpub>"));

    let out = sable()
        .args(["verify", "--json"])
        .arg(&signed)
        .output()
        .unwrap();
    assert_ok(&out);
    let verify_json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("verify --json geçerli JSON olmalı");
    assert_eq!(verify_json["format_version"], 2);
    assert_eq!(verify_json["signature_verified"], true);
    assert_eq!(verify_json["signer_pinned"], false);
    assert_eq!(
        verify_json["signer_fingerprint_hex"].as_str().unwrap(),
        signer_fingerprint
    );

    let out = sable()
        .arg("verify")
        .arg(&signed)
        .arg("--from")
        .arg(&sigpub)
        .output()
        .unwrap();
    assert_ok(&out);
    assert!(text(&out.stdout).contains("Beklenen imza anahtarıyla eşleşiyor."));

    let out = sable()
        .args(["verify", "--json"])
        .arg(&signed)
        .arg("--from")
        .arg(&sigpub)
        .output()
        .unwrap();
    assert_ok(&out);
    let pinned_json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("verify --json geçerli JSON olmalı");
    assert_eq!(pinned_json["signature_verified"], true);
    assert_eq!(pinned_json["signer_pinned"], true);
    assert_eq!(
        pinned_json["signer_fingerprint_hex"].as_str().unwrap(),
        signer_fingerprint
    );

    let clear = base.join("cikti.txt");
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
        .arg(&clear)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&clear).unwrap(), b"imzali gizli mesaj");
    let stdout = text(&out.stdout);
    assert!(stdout.contains("Gönderen imzası doğrulandı"));
    assert!(stdout.contains("Beklenen imza anahtarıyla eşleşiyor."));

    // --from olmadan imza geçerliliği doğrulanır ama anahtarın sahibi sabitlenmiş sayılmaz.
    let unpinned = base.join("sabitlenmemis.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&signed)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(&unpinned)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&unpinned).unwrap(), b"imzali gizli mesaj");
    let stdout = text(&out.stdout);
    assert!(stdout.contains("ancak gönderen anahtarı sabitlenmedi"));
    assert!(!stdout.contains("Gönderen imzası doğrulandı"));

    // Başka bir kimliğin imza açık anahtarı beklenen gönderen olarak verilirse reddedilmeli.
    let other_pass = base.join("bob.pass");
    write_pass(&other_pass, "bob-alpha-parola-456");
    let other_key = base.join("bob.sdrk");
    let out = sable()
        .args(["keygen", "--out"])
        .arg(&other_key)
        .arg("--passphrase-file")
        .arg(&other_pass)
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
    let wrong_out = base.join("yanlis-gonderen.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&signed)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--from")
        .arg(base.join("bob.sigpub"))
        .arg("--output")
        .arg(&wrong_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("imzalayan beklenen anahtar değil"));

    let out = sable()
        .args(["verify", "--json"])
        .arg(&signed)
        .arg("--from")
        .arg(base.join("bob.sigpub"))
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(
        out.stdout.is_empty(),
        "hata halinde başarı JSON'u basılmamalı"
    );
    assert!(!wrong_out.exists());

    let out = sable()
        .arg("verify")
        .arg(&signed)
        .arg("--from")
        .arg(base.join("bob.sigpub"))
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("imzalayan beklenen anahtar değil"));

    // İmzasız konteyner --from ile reddedilmeli.
    let unsigned = base.join("imzasiz.sdr");
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&pubkey)
        .arg("--output")
        .arg(&unsigned)
        .output()
        .unwrap();
    assert_ok(&out);
    let unsigned_out = base.join("imzasiz-cikti.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&unsigned)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--from")
        .arg(&sigpub)
        .arg("--output")
        .arg(&unsigned_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("konteyner imzasız"));
    assert!(!unsigned_out.exists());

    let out = sable().arg("verify").arg(&unsigned).output().unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("imzasız"));

    let out = sable()
        .args(["verify", "--json"])
        .arg(&unsigned)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(
        out.stdout.is_empty(),
        "hata halinde başarı JSON'u basılmamalı"
    );

    // İmza footer'ında tek bit bozulması çıktı yayımlamamalı.
    let mut bad = fs::read(&signed).unwrap();
    let last = bad.len() - 1;
    bad[last] ^= 1;
    let tampered = base.join("bozuk-imza.sdr");
    fs::write(&tampered, &bad).unwrap();
    let tampered_out = base.join("bozuk-imza.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&tampered)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(&tampered_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("gönderen imzası doğrulanamadı"));
    assert!(!tampered_out.exists());

    let out = sable().arg("verify").arg(&tampered).output().unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("gönderen imzası doğrulanamadı"));

    let out = sable()
        .args(["verify", "--json"])
        .arg(&tampered)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(
        out.stdout.is_empty(),
        "hata halinde başarı JSON'u basılmamalı"
    );

    // Eksik footer da reddedilmeli.
    let truncated = base.join("kesik-imza.sdr");
    fs::write(&truncated, &bad[..bad.len() - 10]).unwrap();
    let truncated_out = base.join("kesik-imza.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&truncated)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(&truncated_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(!truncated_out.exists());

    let out = sable().arg("verify").arg(&truncated).output().unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("gönderen imzası doğrulanamadı"));

    // verify; fazladan veri, geçersiz çerçeve ve kesik parçayı da reddetmeli.
    let signed_bytes = fs::read(&signed).unwrap();
    let first_frame = 39 + 1196;

    let mut trailing_bytes = signed_bytes.clone();
    trailing_bytes.push(0);
    let trailing = base.join("fazla-veri.sdr");
    fs::write(&trailing, &trailing_bytes).unwrap();
    let out = sable().arg("verify").arg(&trailing).output().unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("fazladan veri"));

    let mut bad_len = signed_bytes.clone();
    bad_len[first_frame..first_frame + 4].copy_from_slice(&0u32.to_le_bytes());
    let bad_len_path = base.join("gecersiz-uzunluk.sdr");
    fs::write(&bad_len_path, &bad_len).unwrap();
    let out = sable().arg("verify").arg(&bad_len_path).output().unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("uzunluğu geçersiz"));

    let mut bad_flag = signed_bytes.clone();
    bad_flag[first_frame + 4] = 2;
    let bad_flag_path = base.join("gecersiz-bayrak.sdr");
    fs::write(&bad_flag_path, &bad_flag).unwrap();
    let out = sable().arg("verify").arg(&bad_flag_path).output().unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("son-parça bayrağı geçersiz"));

    let partial_chunk = base.join("kesik-parca.sdr");
    fs::write(&partial_chunk, &signed_bytes[..first_frame + 5 + 8]).unwrap();
    let out = sable().arg("verify").arg(&partial_chunk).output().unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("şifreli parça"));
}

#[test]
fn cli_encrypt_force_overwrites_without_backup_leftovers() {
    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();
    let pass = base.join("pass.txt");
    write_private_pass(&pass, "force-encrypt-parola-123");
    keygen(base, &pass, "id");
    let pubkey = base.join("id.sdrpub");

    let input = base.join("veri.txt");
    let container = base.join("veri.txt.sdr");
    fs::write(&input, b"ilk icerik").unwrap();
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&pubkey)
        .arg("--output")
        .arg(&container)
        .output()
        .unwrap();
    assert_ok(&out);
    let first = fs::read(&container).unwrap();

    // --force olmadan üzerine yazma reddedilir; içerik korunur.
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&pubkey)
        .arg("--output")
        .arg(&container)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("zaten var"));
    assert_eq!(fs::read(&container).unwrap(), first);

    // Girdi değişince --force ile üzerine yazılır; yedek kalıntısı kalmaz.
    fs::write(&input, b"degismis icerik").unwrap();
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&pubkey)
        .arg("--output")
        .arg(&container)
        .arg("--force")
        .output()
        .unwrap();
    assert_ok(&out);
    let second = fs::read(&container).unwrap();
    assert_ne!(second, first, "--force sonrası içerik değişmeli");
    assert_eq!(&second[..4], b"SBLE");
    let backups = leftover_backups(base);
    assert!(
        backups.is_empty(),
        "encrypt --force yedek kalıntısı bırakmamalı: {backups:?}"
    );
}

#[test]
fn cli_decrypt_force_leaves_no_backup_leftovers() {
    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();
    let pass = base.join("pass.txt");
    write_private_pass(&pass, "force-decrypt-parola-123");
    keygen(base, &pass, "id");
    let key = base.join("id.sdrk");
    let pubkey = base.join("id.sdrpub");

    let input = base.join("veri.txt");
    let plaintext = b"force ile tekrar tekrar cozulen icerik";
    fs::write(&input, plaintext).unwrap();
    let container = base.join("veri.txt.sdr");
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&pubkey)
        .arg("--output")
        .arg(&container)
        .output()
        .unwrap();
    assert_ok(&out);

    let clear = base.join("cikti.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(&clear)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&clear).unwrap(), plaintext);

    // --force olmadan üzerine yazma reddedilir.
    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(&clear)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(text(&out.stderr).contains("zaten var"));

    // --force ile üzerine yazılır; başarı yolunda yedek kalıntısı kalmaz.
    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(&clear)
        .arg("--force")
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&clear).unwrap(), plaintext);
    let backups = leftover_backups(base);
    assert!(
        backups.is_empty(),
        "decrypt --force yedek kalıntısı bırakmamalı: {backups:?}"
    );
}

#[test]
fn cli_unsigned_encrypt_warns_on_stderr() {
    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();
    let pass = base.join("pass.txt");
    write_private_pass(&pass, "imzasiz-uyari-parola-123");
    keygen(base, &pass, "id");
    let pubkey = base.join("id.sdrpub");

    let input = base.join("veri.txt");
    fs::write(&input, b"imzasiz sifrelenecek icerik").unwrap();
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&pubkey)
        .arg("--output")
        .arg(base.join("veri.txt.sdr"))
        .output()
        .unwrap();
    assert_ok(&out);
    assert!(
        text(&out.stderr).contains("imzasız"),
        "imzasız şifreleme stderr'de uyarı içermeli:\n{}",
        text(&out.stderr)
    );
}

#[test]
fn cli_passphrase_file_bom_is_stripped() {
    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();

    // BOM (EF BB BF) ile başlayan parola dosyası: BOM kırpılmalı.
    let bom_pass = base.join("bom.pass");
    let mut bom = vec![0xEF, 0xBB, 0xBF];
    bom.extend_from_slice(b"bom-parola-123\r\n");
    fs::write(&bom_pass, &bom).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&bom_pass, fs::Permissions::from_mode(0o600)).unwrap();
    }
    let plain_pass = base.join("plain.pass");
    write_private_pass(&plain_pass, "bom-parola-123\n");

    let key = base.join("id.sdrk");
    let out = sable()
        .args(["keygen", "--out"])
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&bom_pass)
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
    let pubkey = base.join("id.sdrpub");

    let input = base.join("mesaj.txt");
    let plaintext = b"bom ile muhurlendi, duz parolayla acilsin";
    fs::write(&input, plaintext).unwrap();
    let container = base.join("mesaj.txt.sdr");
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&pubkey)
        .arg("--output")
        .arg(&container)
        .output()
        .unwrap();
    assert_ok(&out);

    // BOM'suz dosyadaki AYNI parola kimliği açmalı (BOM kırpıldığı için).
    let clear = base.join("cikti.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&plain_pass)
        .arg("--output")
        .arg(&clear)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&clear).unwrap(), plaintext);
}

#[cfg(unix)]
#[test]
fn cli_passphrase_file_permissions_are_enforced_on_unix() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();
    let pass = base.join("pass.txt");
    fs::write(&pass, "acik-izinli-parola-123\n").unwrap();
    fs::set_permissions(&pass, fs::Permissions::from_mode(0o644)).unwrap();

    // Dünyaca okunabilir parola dosyası reddedilmeli.
    let key = base.join("id.sdrk");
    let out = sable()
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
        ])
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(
        text(&out.stderr).contains("izinleri"),
        "hata izinleri belirtmeli:\n{}",
        text(&out.stderr)
    );
    assert!(!key.exists(), "reddedilen keygen anahtar yazmamalı");

    // 0600 ile aynı parola dosyası kabul edilmeli.
    fs::set_permissions(&pass, fs::Permissions::from_mode(0o600)).unwrap();
    let out = sable()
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
        ])
        .output()
        .unwrap();
    assert_ok(&out);
    assert!(key.is_file());
}

#[test]
fn cli_decrypt_json_reports_format_and_signature_status() {
    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();
    let pass = base.join("pass.txt");
    write_private_pass(&pass, "json-decrypt-parola-123");
    keygen(base, &pass, "alice");
    let key = base.join("alice.sdrk");
    let pubkey = base.join("alice.sdrpub");
    let sigpub = base.join("alice.sigpub");
    assert!(sigpub.is_file());

    let signer_fingerprint = {
        let out = sable()
            .args(["identity", "--json"])
            .arg(&sigpub)
            .output()
            .unwrap();
        assert_ok(&out);
        let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        json["fingerprint_hex"].as_str().unwrap().to_string()
    };

    let input = base.join("mesaj.txt");
    let plaintext = b"json ciktili decrypt icerigi";
    fs::write(&input, plaintext).unwrap();

    let signed = base.join("signed.sdr");
    let out = sable()
        .arg("encrypt")
        .arg(&input)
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
        .arg(&input)
        .arg("--to")
        .arg(&pubkey)
        .arg("--output")
        .arg(&unsigned)
        .output()
        .unwrap();
    assert_ok(&out);

    let expected_keys: BTreeSet<&str> = BTreeSet::from([
        "format_version",
        "signature_verified",
        "signer_fingerprint_hex",
        "signer_pinned",
    ]);

    // v2 imzalı + --from: sabitlenmiş gönderen.
    let out_v2 = base.join("cikti-v2.txt");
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
        .arg(&out_v2)
        .arg("--json")
        .output()
        .unwrap();
    assert_ok(&out);
    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("decrypt --json geçerli JSON olmalı");
    let keys: BTreeSet<&str> = json
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, expected_keys, "v2 --json alan kümesi değişti");
    assert_eq!(json["format_version"], 2);
    assert_eq!(json["signature_verified"], true);
    assert_eq!(json["signer_pinned"], true);
    assert_eq!(
        json["signer_fingerprint_hex"].as_str().unwrap(),
        signer_fingerprint
    );
    assert_eq!(fs::read(&out_v2).unwrap(), plaintext);

    // v1 imzasız: başarılı çözme, imza yok.
    let out_v1 = base.join("cikti-v1.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&unsigned)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(&out_v1)
        .arg("--json")
        .output()
        .unwrap();
    assert_ok(&out);
    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("decrypt --json geçerli JSON olmalı");
    let keys: BTreeSet<&str> = json
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, expected_keys, "v1 --json alan kümesi değişti");
    assert_eq!(json["format_version"], 1);
    assert_eq!(json["signature_verified"], false);
    assert_eq!(json["signer_pinned"], false);
    assert!(json["signer_fingerprint_hex"].is_null());
    assert_eq!(fs::read(&out_v1).unwrap(), plaintext);

    // Başarısız çözmede stdout boş kalmalı.
    let mut tampered = fs::read(&signed).unwrap();
    let last = tampered.len() - 1;
    tampered[last] ^= 0x01;
    let bad = base.join("bozuk.sdr");
    fs::write(&bad, &tampered).unwrap();
    let out = sable()
        .arg("decrypt")
        .arg(&bad)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(base.join("bozuk-cikti.txt"))
        .arg("--json")
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(
        out.stdout.is_empty(),
        "başarısız decrypt --json stdout'a JSON yazmamalı"
    );
    assert!(!base.join("bozuk-cikti.txt").exists());
}

#[test]
fn cli_decrypt_require_signature_enforces_signatures() {
    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();
    let pass = base.join("pass.txt");
    write_private_pass(&pass, "require-signature-parola-123");
    keygen(base, &pass, "alice");
    let key = base.join("alice.sdrk");
    let pubkey = base.join("alice.sdrpub");
    let sigpub = base.join("alice.sigpub");

    let input = base.join("mesaj.txt");
    let plaintext = b"imza zorunlulugu test icerigi";
    fs::write(&input, plaintext).unwrap();
    let unsigned = base.join("unsigned.sdr");
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&pubkey)
        .arg("--output")
        .arg(&unsigned)
        .output()
        .unwrap();
    assert_ok(&out);
    let signed = base.join("signed.sdr");
    let out = sable()
        .arg("encrypt")
        .arg(&input)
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

    // v1 + --require-signature: reddedilmeli, çıktı oluşmamalı.
    let v1_out = base.join("v1-cikti.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&unsigned)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--require-signature")
        .arg("--output")
        .arg(&v1_out)
        .output()
        .unwrap();
    assert_failed(&out);
    assert!(
        !v1_out.exists(),
        "imzasız konteyner --require-signature ile yayımlanmamalı"
    );

    // v2 + --require-signature: başarılı.
    let v2_out = base.join("v2-cikti.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&signed)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--require-signature")
        .arg("--output")
        .arg(&v2_out)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&v2_out).unwrap(), plaintext);

    // v2 + --require-signature + --from: başarılı.
    let v2_pinned_out = base.join("v2-pinned-cikti.txt");
    let out = sable()
        .arg("decrypt")
        .arg(&signed)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--require-signature")
        .arg("--from")
        .arg(&sigpub)
        .arg("--output")
        .arg(&v2_pinned_out)
        .output()
        .unwrap();
    assert_ok(&out);
    assert_eq!(fs::read(&v2_pinned_out).unwrap(), plaintext);
}

#[test]
fn cli_failed_decrypt_leaves_no_temp_files() {
    let dir = tempfile::tempdir().unwrap();
    let base: &Path = dir.path();
    let pass = base.join("pass.txt");
    write_private_pass(&pass, "temp-temizlik-parola-123");
    keygen(base, &pass, "id");
    let key = base.join("id.sdrk");
    let pubkey = base.join("id.sdrpub");

    let input = base.join("veri.txt");
    fs::write(&input, b"temp dosyasi temizligi testi").unwrap();
    let container = base.join("veri.txt.sdr");
    let out = sable()
        .arg("encrypt")
        .arg(&input)
        .arg("--to")
        .arg(&pubkey)
        .arg("--output")
        .arg(&container)
        .output()
        .unwrap();
    assert_ok(&out);

    // Gövdede tek bit bozulması: çözme başarısız; geçici çıktı temizlenmeli.
    let mut tampered = fs::read(&container).unwrap();
    let last = tampered.len() - 1;
    tampered[last] ^= 0x01;
    fs::write(&container, &tampered).unwrap();
    let out = sable()
        .arg("decrypt")
        .arg(&container)
        .arg("--key")
        .arg(&key)
        .arg("--passphrase-file")
        .arg(&pass)
        .arg("--output")
        .arg(base.join("cikti.txt"))
        .output()
        .unwrap();
    assert_failed(&out);
    let leftovers = leftover_temp_outputs(base);
    assert!(
        leftovers.is_empty(),
        "başarısız decrypt sonrası .sable-out- geçici dosyası kalmamalı: {leftovers:?}"
    );
}
