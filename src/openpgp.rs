//! Native OpenPGP (RFC 4880 / RFC 9580-style v4 keys) interoperability using
//! the `pgp` (rpgp) crate.
//!
//! This bridge encrypts to explicitly supplied OpenPGP public-key certificates
//! and decrypts with explicitly supplied OpenPGP secret keys. It produces an
//! OpenPGP encrypted message (SEIPD v1, AES-256, public-key recipient packets),
//! not a Sable container. It does **not** sign messages or verify OpenPGP
//! signatures, does not implement a web of trust, and does **not** support
//! symmetric (password-only) OpenPGP messages. None of the OpenPGP algorithms
//! used here is post-quantum; Sable's hybrid ML-KEM path applies only to Sable
//! containers.
//!
//! Beta / Experimental; no independent audit. Interoperability was tested
//! locally against GnuPG 2.4.9.

use std::fmt::Debug;
use std::io::{BufReader, Read, Seek, SeekFrom, Write};

use pgp::composed::{
    ArmorOptions, CleartextSignedMessage, Deserializable, DetachedSignature, Message,
    MessageBuilder, SignedPublicKey, SignedPublicSubKey, SignedSecretKey, TheRing,
    VerificationResult,
};
use pgp::crypto::sym::SymmetricKeyAlgorithm;
use pgp::types::{KeyDetails, Password, VerifyingKey};

use crate::error::{Error, Result};

/// One OpenPGP recipient certificate (public key) for encryption.
pub struct OpenPgpRecipient {
    cert: SignedPublicKey,
}

impl OpenPgpRecipient {
    /// Parses a single ASCII-armored or binary OpenPGP public-key certificate
    /// and verifies its self-signatures.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let (cert, _headers) = SignedPublicKey::from_reader_single(bytes).map_err(|_| {
            Error::Key(
                "OpenPGP açık anahtarı okunamadı (tek bir ASCII zırhlı veya ikili sertifika bekleniyor)",
            )
        })?;
        cert.verify_bindings().map_err(|_| {
            Error::Key("OpenPGP açık anahtarı kendinden imza doğrulamasından geçmedi")
        })?;
        Ok(Self { cert })
    }

    /// Returns the certificate fingerprint as uppercase hexadecimal.
    pub fn fingerprint(&self) -> String {
        self.cert.fingerprint().to_string()
    }
}

/// One OpenPGP secret key (with its public certificate) for decryption.
pub struct OpenPgpIdentity {
    key: SignedSecretKey,
}

impl OpenPgpIdentity {
    /// Parses a single ASCII-armored or binary OpenPGP secret key and verifies
    /// its self-signatures. A passphrase-protected key can still be parsed; the
    /// passphrase is supplied to [`decrypt_openpgp`].
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let (key, _headers) = SignedSecretKey::from_reader_single(bytes).map_err(|_| {
            Error::Key(
                "OpenPGP gizli anahtarı okunamadı (tek bir ASCII zırhlı veya ikili gizli anahtar bekleniyor)",
            )
        })?;
        key.verify_bindings().map_err(|_| {
            Error::Key("OpenPGP gizli anahtarı kendinden imza doğrulamasından geçmedi")
        })?;
        Ok(Self { key })
    }
}

fn flags_allow_encryption(key_flags: &pgp::packet::KeyFlags) -> bool {
    key_flags.encrypt_comms() || key_flags.encrypt_storage()
}

fn primary_has_encryption_flag(cert: &SignedPublicKey) -> bool {
    if !cert.algorithm().can_encrypt() {
        return false;
    }
    cert.details
        .direct_signatures
        .iter()
        .chain(
            cert.details
                .users
                .iter()
                .flat_map(|user| user.signatures.iter()),
        )
        .any(|sig| flags_allow_encryption(&sig.key_flags()))
}

fn subkey_has_encryption_flag(subkey: &SignedPublicSubKey) -> bool {
    if !subkey.algorithm().can_encrypt() {
        return false;
    }
    subkey
        .signatures
        .iter()
        .any(|sig| flags_allow_encryption(&sig.key_flags()))
}

/// Encrypts a stream to one or more OpenPGP certificates as a SEIPD v1
/// (AES-256) message. Key flags are honored when present; certificates without
/// key-flag subpackets fall back to algorithm-level encryption capability.
/// `armor` writes ASCII-armored output instead of binary.
pub fn encrypt_openpgp<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    recipients: &[OpenPgpRecipient],
    armor: bool,
) -> Result<()> {
    if recipients.is_empty() {
        return Err(Error::Key("en az bir OpenPGP alıcı sertifikası gerekli"));
    }
    let mut rng = rand::rng();
    let mut builder =
        MessageBuilder::from_reader("", input).seipd_v1(&mut rng, SymmetricKeyAlgorithm::AES256);
    for recipient in recipients {
        let mut chosen = false;
        if primary_has_encryption_flag(&recipient.cert) {
            builder
                .encrypt_to_key(&mut rng, &recipient.cert)
                .map_err(|_| Error::Crypto("OpenPGP birincil anahtarına şifreleme başarısız"))?;
            chosen = true;
        }
        for subkey in &recipient.cert.public_subkeys {
            if subkey_has_encryption_flag(subkey) {
                builder
                    .encrypt_to_key(&mut rng, subkey)
                    .map_err(|_| Error::Crypto("OpenPGP alt anahtarına şifreleme başarısız"))?;
                chosen = true;
            }
        }
        if !chosen {
            // Old certificates may omit key flags. Prefer any algorithm-level
            // encryption subkey, then the primary key.
            for subkey in &recipient.cert.public_subkeys {
                if subkey.algorithm().can_encrypt() {
                    builder
                        .encrypt_to_key(&mut rng, subkey)
                        .map_err(|_| Error::Crypto("OpenPGP alt anahtarına şifreleme başarısız"))?;
                    chosen = true;
                }
            }
        }
        if !chosen && recipient.cert.algorithm().can_encrypt() {
            builder
                .encrypt_to_key(&mut rng, &recipient.cert)
                .map_err(|_| Error::Crypto("OpenPGP birincil anahtarına şifreleme başarısız"))?;
            chosen = true;
        }
        if !chosen {
            return Err(Error::Key(
                "OpenPGP sertifikasında şifreleme için uygun bir anahtar bulunamadı",
            ));
        }
    }
    if armor {
        builder
            .to_armored_writer(&mut rng, ArmorOptions::default(), output)
            .map_err(|_| Error::Crypto("OpenPGP zırhlı çıktı yazılamadı"))?;
    } else {
        builder
            .to_writer(&mut rng, output)
            .map_err(|_| Error::Crypto("OpenPGP şifreli çıktı yazılamadı"))?;
    }
    Ok(())
}

/// Describes what the decrypted OpenPGP message contained.
#[derive(Debug, Clone, Default)]
pub struct OpenPgpDecryptInfo {
    /// The message carried an OpenPGP signature. Without `--verify-key` it was
    /// not verified; see `verified_by`.
    pub signed: bool,
    /// The message had a compression layer that was decompressed.
    pub compressed: bool,
    /// Fingerprints of supplied verification certificates whose primary key or
    /// signing subkey validated an embedded signature. Empty when no
    /// verification certificates were supplied (or when no signature verified).
    pub verified_by: Vec<String>,
}

/// Decrypts an OpenPGP message using one or more secret keys and an optional
/// passphrase (for passphrase-protected secret keys). The plaintext is written
/// to `output`; OpenPGP signatures, if present, are not verified and the
/// caller must warn about that. Use [`decrypt_openpgp_verified`] to require
/// embedded signatures to verify against explicit certificates.
pub fn decrypt_openpgp<R: Read + Debug + Send, W: Write>(
    input: &mut R,
    output: &mut W,
    identities: &[OpenPgpIdentity],
    passphrase: Option<&str>,
) -> Result<OpenPgpDecryptInfo> {
    decrypt_openpgp_inner(input, output, identities, passphrase, &[])
}

/// Decrypts an OpenPGP message and requires its embedded signature to verify
/// against at least one of the supplied certificates.
///
/// Primary keys and signing-capable subkeys of the supplied certificates are
/// considered. If the message is unsigned, or no supplied key validates a
/// signature, this fails with [`Error::OpenPgp`]. The output stream receives the
/// decrypted bytes before the final verification result is known; callers that
/// must not expose unverified plaintext should write to a temporary file and
/// publish it only after this function returns `Ok` (the CLI does this).
pub fn decrypt_openpgp_verified<R: Read + Debug + Send, W: Write>(
    input: &mut R,
    output: &mut W,
    identities: &[OpenPgpIdentity],
    passphrase: Option<&str>,
    verify_keys: &[OpenPgpRecipient],
) -> Result<OpenPgpDecryptInfo> {
    if verify_keys.is_empty() {
        return Err(Error::Key(
            "en az bir OpenPGP doğrulama sertifikası gerekli",
        ));
    }
    decrypt_openpgp_inner(input, output, identities, passphrase, verify_keys)
}

fn decrypt_openpgp_inner<R: Read + Debug + Send, W: Write>(
    input: &mut R,
    output: &mut W,
    identities: &[OpenPgpIdentity],
    passphrase: Option<&str>,
    verify_keys: &[OpenPgpRecipient],
) -> Result<OpenPgpDecryptInfo> {
    if identities.is_empty() {
        return Err(Error::Key("en az bir OpenPGP gizli anahtarı gerekli"));
    }
    let password = match passphrase {
        Some(value) => Password::from(value.to_owned()),
        None => Password::empty(),
    };
    let (msg, _headers) = Message::from_reader(BufReader::new(input)).map_err(|_| {
        Error::Format("OpenPGP mesajı okunamadı (zırhlı veya ikili mesaj bekleniyor)")
    })?;
    let ring = TheRing {
        secret_keys: identities.iter().map(|identity| &identity.key).collect(),
        key_passwords: vec![&password; identities.len()],
        ..Default::default()
    };
    let (mut msg, _result) = msg
        .decrypt_the_ring(ring, true)
        .map_err(|_| Error::Authentication)?;
    let mut compressed = false;
    while msg.is_compressed() {
        compressed = true;
        msg = msg
            .decompress()
            .map_err(|_| Error::Format("OpenPGP sıkıştırılmış mesaj açılamadı"))?;
    }
    let signed = msg.is_signed();
    std::io::copy(&mut msg, output)?;
    let verified_by = if verify_keys.is_empty() {
        Vec::new()
    } else {
        if !signed {
            return Err(Error::OpenPgp(
                "OpenPGP mesajı imza taşımıyor; --verify-key ile imza zorunludur",
            ));
        }
        verify_embedded_signature(&msg, verify_keys)?
    };
    Ok(OpenPgpDecryptInfo {
        signed,
        compressed,
        verified_by,
    })
}

fn verify_embedded_signature(msg: &Message<'_>, keys: &[OpenPgpRecipient]) -> Result<Vec<String>> {
    let mut refs: Vec<&dyn VerifyingKey> = Vec::new();
    let mut owners: Vec<usize> = Vec::new();
    for (index, key) in keys.iter().enumerate() {
        if key.cert.primary_key.algorithm().can_sign() {
            refs.push(&key.cert as &dyn VerifyingKey);
            owners.push(index);
        }
        for subkey in &key.cert.public_subkeys {
            if subkey.algorithm().can_sign() {
                refs.push(subkey as &dyn VerifyingKey);
                owners.push(index);
            }
        }
    }
    if refs.is_empty() {
        return Err(Error::OpenPgp(
            "OpenPGP doğrulama sertifikasında imza için uygun anahtar yok",
        ));
    }
    let results = msg
        .verify_nested(&refs)
        .map_err(|_| Error::OpenPgp("OpenPGP imzası doğrulanamadı"))?;
    let mut matched = vec![false; keys.len()];
    for (owner, result) in owners.iter().zip(results.iter()) {
        if matches!(result, VerificationResult::Valid(_)) {
            matched[*owner] = true;
        }
    }
    let verified: Vec<String> = keys
        .iter()
        .zip(matched)
        .filter(|(_, ok)| *ok)
        .map(|(key, _)| key.fingerprint())
        .collect();
    if verified.is_empty() {
        return Err(Error::OpenPgp(
            "OpenPGP imzası verilen doğrulama anahtarlarının hiçbiriyle doğrulanamadı",
        ));
    }
    Ok(verified)
}

/// Kind of standalone OpenPGP verification performed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OpenPgpVerifyKind {
    /// A signed-only OpenPGP message (not encrypted).
    #[default]
    SignedMessage,
    /// A clearsigned (`-----BEGIN PGP SIGNED MESSAGE-----`) text message.
    Clearsigned,
    /// A detached signature over a separate data file.
    Detached,
}

/// Result of a successful standalone OpenPGP verification.
#[derive(Debug, Clone, Default)]
pub struct OpenPgpVerifyInfo {
    /// Which kind of signature was verified.
    pub kind: OpenPgpVerifyKind,
    /// Fingerprints of supplied certificates that validated the signature.
    pub verified_by: Vec<String>,
}

/// Verifies a signed-only OpenPGP message (binary or ASCII armor), writing
/// the embedded literal data to `output`. Encrypted messages, unsigned
/// messages and signatures that no supplied certificate validates are
/// rejected. A primary key or signing subkey of a supplied certificate must
/// validate at least one signature.
pub fn verify_signed_openpgp<R: Read + Debug + Send, W: Write>(
    input: &mut R,
    output: &mut W,
    keys: &[OpenPgpRecipient],
) -> Result<OpenPgpVerifyInfo> {
    if keys.is_empty() {
        return Err(Error::Key(
            "en az bir OpenPGP doğrulama sertifikası gerekli",
        ));
    }
    let (mut msg, _headers) = Message::from_reader(BufReader::new(input))
        .map_err(|_| Error::OpenPgp("OpenPGP imzalı mesajı okunamadı"))?;
    while msg.is_compressed() {
        msg = msg
            .decompress()
            .map_err(|_| Error::OpenPgp("OpenPGP sıkıştırılmış mesaj açılamadı"))?;
    }
    if msg.is_encrypted() {
        return Err(Error::OpenPgp(
            "OpenPGP mesajı şifreli; openpgp-decrypt --verify-key kullanın",
        ));
    }
    if !msg.is_signed() {
        return Err(Error::OpenPgp("OpenPGP mesajı imza taşımıyor"));
    }
    std::io::copy(&mut msg, output)?;
    let verified_by = verify_embedded_signature(&msg, keys)?;
    Ok(OpenPgpVerifyInfo {
        kind: OpenPgpVerifyKind::SignedMessage,
        verified_by,
    })
}

/// Verifies a clearsigned OpenPGP text message against supplied certificates.
/// The clearsigned plaintext is not extracted by this function.
pub fn verify_clearsigned_openpgp(
    text: &str,
    keys: &[OpenPgpRecipient],
) -> Result<OpenPgpVerifyInfo> {
    if keys.is_empty() {
        return Err(Error::Key(
            "en az bir OpenPGP doğrulama sertifikası gerekli",
        ));
    }
    let (clearsigned, _headers) = CleartextSignedMessage::from_string(text)
        .map_err(|_| Error::OpenPgp("clearsigned OpenPGP mesajı okunamadı"))?;
    let mut verified_by = Vec::new();
    for key in keys {
        let mut valid = false;
        if key.cert.primary_key.algorithm().can_sign() && clearsigned.verify(&key.cert).is_ok() {
            valid = true;
        }
        if !valid {
            for subkey in &key.cert.public_subkeys {
                if subkey.algorithm().can_sign() && clearsigned.verify(subkey).is_ok() {
                    valid = true;
                    break;
                }
            }
        }
        if valid {
            verified_by.push(key.fingerprint());
        }
    }
    if verified_by.is_empty() {
        return Err(Error::OpenPgp(
            "clearsigned OpenPGP imzası verilen doğrulama anahtarlarının hiçbiriyle doğrulanamadı",
        ));
    }
    Ok(OpenPgpVerifyInfo {
        kind: OpenPgpVerifyKind::Clearsigned,
        verified_by,
    })
}

/// Verifies a detached OpenPGP signature over data read from `data` (which
/// must be seekable so each candidate key can be tried from the start).
/// `signature` may be binary or ASCII-armored OpenPGP signature data.
pub fn verify_detached_openpgp<R: Read + Seek>(
    data: &mut R,
    signature: &[u8],
    keys: &[OpenPgpRecipient],
) -> Result<OpenPgpVerifyInfo> {
    if keys.is_empty() {
        return Err(Error::Key(
            "en az bir OpenPGP doğrulama sertifikası gerekli",
        ));
    }
    let (detached, _headers) = DetachedSignature::from_reader_single(signature)
        .map_err(|_| Error::OpenPgp("ayrık OpenPGP imzası okunamadı"))?;
    let mut verified_by = Vec::new();
    for key in keys {
        let mut valid = false;
        if key.cert.primary_key.algorithm().can_sign() {
            data.seek(SeekFrom::Start(0))?;
            if detached.signature.verify(&key.cert, &mut *data).is_ok() {
                valid = true;
            }
        }
        if !valid {
            for subkey in &key.cert.public_subkeys {
                if subkey.algorithm().can_sign() {
                    data.seek(SeekFrom::Start(0))?;
                    if detached.signature.verify(subkey, &mut *data).is_ok() {
                        valid = true;
                        break;
                    }
                }
            }
        }
        if valid {
            verified_by.push(key.fingerprint());
        }
    }
    if verified_by.is_empty() {
        return Err(Error::OpenPgp(
            "ayrık OpenPGP imzası verilen doğrulama anahtarlarının hiçbiriyle doğrulanamadı",
        ));
    }
    Ok(OpenPgpVerifyInfo {
        kind: OpenPgpVerifyKind::Detached,
        verified_by,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pgp::composed::{
        EncryptionCaps, KeyType, SecretKeyParamsBuilder, SignedPublicKey as PgpPublicKey,
        SubkeyParamsBuilder,
    };
    use pgp::crypto::ecc_curve::ECCCurve;
    use pgp::ser::Serialize;

    /// Generates a throwaway OpenPGP key pair in memory (Ed25519 primary +
    /// Curve25519 encryption subkey) so no private key fixture is committed.
    fn test_key(seed: u8) -> (Vec<u8>, Vec<u8>) {
        let mut signing = SubkeyParamsBuilder::default();
        signing
            .key_type(KeyType::Ed25519Legacy)
            .can_sign(true)
            .can_encrypt(EncryptionCaps::None)
            .can_authenticate(false);
        let mut encryption = SubkeyParamsBuilder::default();
        encryption
            .key_type(KeyType::ECDH(ECCCurve::Curve25519Legacy))
            .can_sign(false)
            .can_encrypt(EncryptionCaps::All)
            .can_authenticate(false);
        let mut params = SecretKeyParamsBuilder::default();
        params
            .key_type(KeyType::Ed25519Legacy)
            .can_certify(true)
            .can_sign(false)
            .can_encrypt(EncryptionCaps::None)
            .primary_user_id(format!("Sable Test {seed} <test{seed}@example.invalid>"))
            .subkeys(vec![signing.build().unwrap(), encryption.build().unwrap()]);
        let mut rng = rand::rng();
        let secret = params.build().unwrap().generate(&mut rng).unwrap();
        let public = PgpPublicKey::from(secret.clone());
        let mut secret_bytes = Vec::new();
        secret.to_writer(&mut secret_bytes).unwrap();
        let mut public_bytes = Vec::new();
        public.to_writer(&mut public_bytes).unwrap();
        (secret_bytes, public_bytes)
    }

    #[test]
    fn openpgp_roundtrip_and_wrong_key_rejection() {
        let (secret, public) = test_key(1);
        let recipient = OpenPgpRecipient::parse(&public).unwrap();
        assert!(!recipient.fingerprint().is_empty());
        let plain: Vec<u8> = (0..70_000usize).map(|i| (i % 251) as u8).collect();
        let mut ct = Vec::new();
        encrypt_openpgp(&mut &plain[..], &mut ct, &[recipient], false).unwrap();
        assert!(!ct.starts_with(b"-----BEGIN PGP MESSAGE-----"));
        let identity = OpenPgpIdentity::parse(&secret).unwrap();
        let mut out = Vec::new();
        let info = decrypt_openpgp(&mut &ct[..], &mut out, &[identity], None).unwrap();
        assert_eq!(out, plain);
        assert!(!info.signed);
        assert!(info.verified_by.is_empty());

        // Wrong key must fail.
        let (other_secret, _) = test_key(2);
        let other = OpenPgpIdentity::parse(&other_secret).unwrap();
        let mut wrong = Vec::new();
        assert!(decrypt_openpgp(&mut &ct[..], &mut wrong, &[other], None).is_err());
    }

    #[test]
    fn openpgp_armored_output_roundtrips() {
        let (secret, public) = test_key(3);
        let recipient = OpenPgpRecipient::parse(&public).unwrap();
        let mut ct = Vec::new();
        encrypt_openpgp(&mut &b"armored openpgp"[..], &mut ct, &[recipient], true).unwrap();
        assert!(ct.starts_with(b"-----BEGIN PGP MESSAGE-----"));
        let identity = OpenPgpIdentity::parse(&secret).unwrap();
        let mut out = Vec::new();
        decrypt_openpgp(&mut &ct[..], &mut out, &[identity], None).unwrap();
        assert_eq!(out, b"armored openpgp");
    }
}
