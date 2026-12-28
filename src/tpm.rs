//! TPM 2.0-sealed passphrase files (optional hardware-bound convenience).
//!
//! This module lets a Sable identity passphrase be sealed to the local TPM 2.0
//! through the `hardwareseal` crate (Windows TPM Base Services, Linux
//! `/dev/tpmrm0`). The CLI accepts the resulting file wherever a passphrase file
//! is accepted. This is a **machine-bound secret store, not a hardware-backed
//! Sable key**: the identity and its X25519/ML-KEM/Ed25519/ML-DSA operations
//! remain in software; only the passphrase at rest is sealed.
//!
//! `AccessPolicy::None` is used: hardware possession is sufficient and there is
//! no user-presence/biometric ceremony. Any process able to use the same TPM and
//! label can unseal the passphrase, so this does not protect against malware
//! running as the user. TPM clearing or moving the file to another machine makes
//! it unopenable. Keep the original passphrase backed up separately.
//!
//! KMS/HSM integration, ssh-agent and hardware key operations are not
//! implemented. Beta / Experimental; no independent audit.

use std::fmt;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use zeroize::Zeroizing;

use crate::error::{Error, Result};

/// Opening marker of a Sable TPM-sealed passphrase file.
pub const TPM_PASSPHRASE_BEGIN: &str = "-----BEGIN SABLE TPM SEALED PASSPHRASE-----";
/// Closing marker of a Sable TPM-sealed passphrase file.
pub const TPM_PASSPHRASE_END: &str = "-----END SABLE TPM SEALED PASSPHRASE-----";

const TPM_FILE_VERSION: &str = "1";
const TPM_POLICY_HARDWARE: &str = "hardware";
const TPM_LABEL_PREFIX: &str = "sable-passphrase-";
const TPM_FILE_LIMIT: usize = 16 * 1024;
const TPM_ENVELOPE_LIMIT: usize = 8 * 1024;
const TPM_LABEL_LIMIT: usize = 128;
const TPM_MAX_SECRET: usize = 64;

/// Returns true when the bytes begin with the Sable TPM-sealed passphrase marker.
pub fn is_tpm_passphrase(bytes: &[u8]) -> bool {
    bytes.starts_with(TPM_PASSPHRASE_BEGIN.as_bytes())
}

fn valid_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= TPM_LABEL_LIMIT
        && label
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

/// Builds the TPM label for an identity from its recipient-id hex.
pub fn label_for_identity(recipient_id_hex: &str) -> Result<String> {
    if recipient_id_hex.is_empty()
        || recipient_id_hex.len() > 100
        || !recipient_id_hex
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(Error::Key("TPM etiketi için alıcı kimliği geçersiz"));
    }
    let label = format!(
        "{TPM_LABEL_PREFIX}{}",
        recipient_id_hex.to_ascii_lowercase()
    );
    if !valid_label(&label) {
        return Err(Error::Key("TPM etiketi geçersiz"));
    }
    Ok(label)
}

struct TpmPassphraseFile {
    label: String,
    envelope: Vec<u8>,
}

fn format_error(message: &'static str) -> Error {
    Error::Format(message)
}

fn parse_tpm_passphrase_file(bytes: &[u8]) -> Result<TpmPassphraseFile> {
    if bytes.len() > TPM_FILE_LIMIT {
        return Err(format_error("TPM parola dosyası 16 KiB sınırından büyük"));
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|_| format_error("TPM parola dosyası geçerli UTF-8 değil"))?;
    let trimmed = text.trim_end_matches(['\r', '\n']);
    let mut lines = trimmed.lines();
    if lines.next() != Some(TPM_PASSPHRASE_BEGIN) {
        return Err(format_error("TPM parola dosyası başlığı geçersiz"));
    }
    let mut version: Option<String> = None;
    let mut label: Option<String> = None;
    let mut policy: Option<String> = None;
    let mut payload: Option<String> = None;
    let mut ended = false;
    for line in lines {
        if ended {
            return Err(format_error(
                "TPM parola dosyası bitiş satırından sonra veri var",
            ));
        }
        if line == TPM_PASSPHRASE_END {
            ended = true;
            continue;
        }
        let (key, value) = line
            .split_once(": ")
            .ok_or_else(|| format_error("TPM parola dosyası satırı geçersiz"))?;
        let slot = match key {
            "version" => &mut version,
            "label" => &mut label,
            "policy" => &mut policy,
            "payload" => &mut payload,
            _ => return Err(format_error("TPM parola dosyasında bilinmeyen alan var")),
        };
        if slot.replace(value.to_owned()).is_some() {
            return Err(format_error("TPM parola dosyasında yinelenen alan var"));
        }
    }
    if !ended {
        return Err(format_error("TPM parola dosyası bitiş satırı eksik"));
    }
    if version.as_deref() != Some(TPM_FILE_VERSION) {
        return Err(format_error("desteklenmeyen TPM parola dosyası sürümü"));
    }
    if policy.as_deref() != Some(TPM_POLICY_HARDWARE) {
        return Err(format_error("desteklenmeyen TPM erişim politikası"));
    }
    let label = label.ok_or_else(|| format_error("TPM parola dosyasında etiket yok"))?;
    if !valid_label(&label) {
        return Err(format_error("TPM parola dosyası etiketi geçersiz"));
    }
    let payload = payload.ok_or_else(|| format_error("TPM parola dosyasında yük yok"))?;
    let envelope = STANDARD
        .decode(payload.as_bytes())
        .map_err(|_| format_error("TPM parola dosyası yükü base64 değil"))?;
    if envelope.is_empty() || envelope.len() > TPM_ENVELOPE_LIMIT {
        return Err(format_error("TPM parola dosyası yükü geçersiz"));
    }
    if STANDARD.encode(&envelope) != payload {
        return Err(format_error("TPM parola dosyası yükü kanonik base64 değil"));
    }
    Ok(TpmPassphraseFile { label, envelope })
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
fn seal_to_hardware(label: &str, secret: &[u8]) -> std::result::Result<Vec<u8>, &'static str> {
    let protector = hardwareseal::Protector::open(label, hardwareseal::AccessPolicy::None)
        .map_err(|_| "TPM 2.0 kullanılamıyor veya erişilemiyor")?;
    protector
        .seal(secret)
        .map_err(|_| "TPM 2.0 mühürleme başarısız")
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn seal_to_hardware(_label: &str, _secret: &[u8]) -> std::result::Result<Vec<u8>, &'static str> {
    Err("TPM 2.0 bu platformda desteklenmiyor")
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
fn unseal_from_hardware(
    label: &str,
    envelope: &[u8],
) -> std::result::Result<Zeroizing<Vec<u8>>, &'static str> {
    let protector = hardwareseal::Protector::open(label, hardwareseal::AccessPolicy::None)
        .map_err(|_| "TPM 2.0 kullanılamıyor veya erişilemiyor")?;
    protector
        .unseal(envelope)
        .map_err(|_| "TPM mührü açılamadı (TPM değişmiş, temizlenmiş veya dosya bozuk olabilir)")
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn unseal_from_hardware(
    _label: &str,
    _envelope: &[u8],
) -> std::result::Result<Zeroizing<Vec<u8>>, &'static str> {
    Err("TPM 2.0 bu platformda desteklenmiyor")
}

/// Seals a passphrase to the local TPM 2.0 under `label` and returns the
/// text representation of a Sable TPM-sealed passphrase file.
///
/// The passphrase must be non-empty and at most 64 bytes. On unsupported
/// platforms or when no usable TPM is available, this fails; it never falls
/// back to software-only storage.
pub fn seal_passphrase(label: &str, passphrase: &str) -> Result<String> {
    if !valid_label(label) {
        return Err(Error::Key("TPM etiketi geçersiz"));
    }
    if passphrase.is_empty() {
        return Err(Error::Passphrase("TPM ile mühürlenecek parola boş olamaz"));
    }
    if passphrase.len() > TPM_MAX_SECRET {
        return Err(Error::Passphrase(
            "TPM ile mühürlenecek parola en fazla 64 bayt olabilir",
        ));
    }
    let envelope = seal_to_hardware(label, passphrase.as_bytes()).map_err(Error::Hardware)?;
    let encoded = STANDARD.encode(&envelope);
    Ok(format!(
        "{TPM_PASSPHRASE_BEGIN}\nversion: {TPM_FILE_VERSION}\nlabel: {label}\npolicy: {TPM_POLICY_HARDWARE}\npayload: {encoded}\n{TPM_PASSPHRASE_END}\n"
    ))
}

/// Parses a Sable TPM-sealed passphrase file and unseals its passphrase with
/// the local TPM 2.0. Fails closed if the TPM is unavailable or the envelope
/// cannot be unsealed; there is no software fallback.
pub fn unseal_passphrase(bytes: &[u8]) -> Result<Zeroizing<String>> {
    let parsed = parse_tpm_passphrase_file(bytes)?;
    let secret = unseal_from_hardware(&parsed.label, &parsed.envelope).map_err(Error::Hardware)?;
    let text = std::str::from_utf8(&secret)
        .map_err(|_| format_error("TPM'den açılan parola geçerli UTF-8 değil"))?;
    if text.is_empty() {
        return Err(Error::Passphrase("TPM'den açılan parola boş"));
    }
    if text.len() > TPM_MAX_SECRET {
        return Err(format_error(
            "TPM'den açılan parola 64 bayt sınırından büyük",
        ));
    }
    Ok(Zeroizing::new(text.to_owned()))
}

impl fmt::Debug for TpmPassphraseFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TpmPassphraseFile")
            .field("label", &self.label)
            .field("envelope_len", &self.envelope.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_text(label: &str, payload: &str) -> String {
        format!(
            "{TPM_PASSPHRASE_BEGIN}\nversion: 1\nlabel: {label}\npolicy: hardware\npayload: {payload}\n{TPM_PASSPHRASE_END}\n"
        )
    }

    #[test]
    fn label_and_marker_validation() {
        assert!(is_tpm_passphrase(sample_text("x", "AA==").as_bytes()));
        assert!(!is_tpm_passphrase(b"plain passphrase\n"));
        let label = label_for_identity("0123456789ABCDEF0123456789abcdef").unwrap();
        assert_eq!(label, "sable-passphrase-0123456789abcdef0123456789abcdef");
        assert_eq!(label.len(), 17 + 32);
        assert!(label_for_identity("not-hex").is_err());
        assert!(label_for_identity("").is_err());
    }

    #[test]
    fn parses_valid_format_and_rejects_malformed_files() {
        let payload = STANDARD.encode([7u8; 270]);
        let text = sample_text("sable-passphrase-abc", &payload);
        let parsed = parse_tpm_passphrase_file(text.as_bytes()).unwrap();
        assert_eq!(parsed.label, "sable-passphrase-abc");
        assert_eq!(parsed.envelope, vec![7u8; 270]);

        let mut bad = text.clone();
        bad = bad.replace("version: 1", "version: 2");
        assert!(parse_tpm_passphrase_file(bad.as_bytes()).is_err());
        let mut bad = text.clone();
        bad = bad.replace("policy: hardware", "policy: biometric");
        assert!(parse_tpm_passphrase_file(bad.as_bytes()).is_err());
        let mut bad = text.clone();
        bad = bad.replace("label: sable-passphrase-abc", "label: bad label");
        assert!(parse_tpm_passphrase_file(bad.as_bytes()).is_err());
        let mut bad = text.clone();
        bad = bad.replace(&payload, "not-base64!");
        assert!(parse_tpm_passphrase_file(bad.as_bytes()).is_err());
        let mut bad = text.clone();
        bad = bad.replacen(TPM_PASSPHRASE_END, "", 1);
        assert!(parse_tpm_passphrase_file(bad.as_bytes()).is_err());
        let mut bad = text.clone();
        bad.push_str("extra\n");
        assert!(parse_tpm_passphrase_file(bad.as_bytes()).is_err());
        let mut bad = text;
        bad = bad.replace(
            "label: sable-passphrase-abc\n",
            "label: sable-passphrase-abc\nlabel: other\n",
        );
        assert!(parse_tpm_passphrase_file(bad.as_bytes()).is_err());
        // Too-long labels, oversized files and unknown fields fail closed.
        assert!(
            parse_tpm_passphrase_file(sample_text(&"a".repeat(129), &payload).as_bytes()).is_err()
        );
        assert!(parse_tpm_passphrase_file(&vec![b'x'; TPM_FILE_LIMIT + 1]).is_err());
        let bad = sample_text("abc", &payload).replace("policy:", "extra: 1\npolicy:");
        assert!(parse_tpm_passphrase_file(bad.as_bytes()).is_err());
    }
}
