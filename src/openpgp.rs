//! Native OpenPGP (RFC 4880 / RFC 9580-style v4 keys) interoperability using
//! the `pgp` (rpgp) crate.
//!
//! This bridge encrypts to explicitly supplied OpenPGP public-key certificates,
//! decrypts and verifies signatures with explicitly supplied OpenPGP secret
//! keys/certificates, and signs with an explicitly supplied secret key. It
//! produces OpenPGP messages (SEIPD v1, AES-256, public-key recipient packets,
//! optionally signed before encryption), detached signatures, clearsigned text
//! and signed-only messages, not Sable containers. Key signing capability comes
//! from OpenPGP key flags, with an algorithm-level fallback for old keys without
//! key flags. Password-based (symmetric-only) messages are produced with
//! SKESK v4 and SEIPD v1 (AES-256) and can optionally be signed; a web of trust
//! and revocation/expiry policy are not implemented. None of the OpenPGP
//! algorithms used here is post-quantum; Sable's hybrid ML-KEM path applies
//! only to Sable containers.
//!
//! Beta / Experimental; no independent audit. Interoperability was tested
//! locally against GnuPG 2.4.9.

use std::fmt::Debug;
use std::io::{BufReader, Read, Seek, SeekFrom, Write};

use pgp::composed::{
    ArmorOptions, CleartextSignedMessage, Deserializable, DetachedSignature, Message,
    MessageBuilder, SignedPublicKey, SignedPublicSubKey, SignedSecretKey, SignedSecretSubKey,
    TheRing, VerificationResult,
};
use pgp::crypto::hash::HashAlgorithm;
use pgp::crypto::sym::SymmetricKeyAlgorithm;
use pgp::ser::Serialize;
use pgp::types::{KeyDetails, Password, SigningKey, StringToKey, VerifyingKey};

use crate::error::{Error, Result};

/// One OpenPGP recipient certificate (public key) for encryption and verification.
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

/// One OpenPGP secret key (with its public certificate) for decryption and signing.
pub struct OpenPgpIdentity {
    key: SignedSecretKey,
}

impl OpenPgpIdentity {
    /// Parses a single ASCII-armored or binary OpenPGP secret key and verifies
    /// its self-signatures. A passphrase-protected key can still be parsed; the
    /// passphrase is supplied to [`decrypt_openpgp`] or the signing functions.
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

const OPENPGP_SIGN_HASH: HashAlgorithm = HashAlgorithm::Sha256;

/// Shape of the OpenPGP signature produced by [`sign_openpgp_detached`],
/// [`sign_openpgp_clearsigned`] and [`sign_openpgp_inline`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenPgpSignKind {
    /// A detached binary or ASCII-armored signature over a separate file.
    Detached,
    /// A clearsigned text message (`-----BEGIN PGP SIGNED MESSAGE-----`).
    Clearsigned,
    /// A signed-only OpenPGP message containing a literal data packet.
    SignedMessage,
}

/// Describes which key produced an OpenPGP signature.
#[derive(Debug, Clone)]
pub struct OpenPgpSignInfo {
    /// Shape of the generated signature.
    pub kind: OpenPgpSignKind,
    /// Fingerprint of the primary key or signing subkey that signed.
    pub signer_fingerprint: String,
    /// True when a signing subkey was used instead of the primary key.
    pub signer_is_subkey: bool,
}

fn openpgp_password(passphrase: Option<&str>) -> Password {
    match passphrase {
        Some(value) => Password::from(value.to_owned()),
        None => Password::empty(),
    }
}

fn signature_key_flags(signature: &pgp::packet::Signature) -> Option<pgp::packet::KeyFlags> {
    signature.config().and_then(|config| {
        config
            .hashed_subpackets()
            .find_map(|packet| match &packet.data {
                pgp::packet::SubpacketData::KeyFlags(flags) => Some(flags.clone()),
                _ => None,
            })
    })
}

fn primary_signing_flags(key: &SignedSecretKey) -> (bool, bool) {
    let mut present = false;
    let mut allows = false;
    for signature in key.details.direct_signatures.iter().chain(
        key.details
            .users
            .iter()
            .flat_map(|user| user.signatures.iter()),
    ) {
        if let Some(flags) = signature_key_flags(signature) {
            present = true;
            if flags.sign() {
                allows = true;
            }
        }
    }
    (present, allows && key.algorithm().can_sign())
}

fn subkey_signing_flags(subkey: &SignedSecretSubKey) -> (bool, bool) {
    let mut present = false;
    let mut allows = false;
    for signature in &subkey.signatures {
        if let Some(flags) = signature_key_flags(signature) {
            present = true;
            if flags.sign() {
                allows = true;
            }
        }
    }
    (present, allows && subkey.algorithm().can_sign())
}

/// Picks a signing-capable key. Explicit OpenPGP key flags win; signing
/// subkeys are preferred over the primary key. Keys with no key-flag
/// subpackets at all fall back to algorithm capability. Revocation and
/// expiration are not evaluated here, matching the explicit-certificate
/// verification policy.
// rpgp's signing functions take `&impl SigningKey` (Sized); boxing the trait
// object keeps one code path for primary keys and signing subkeys.
#[allow(clippy::redundant_allocation)]
fn signing_key(identity: &OpenPgpIdentity) -> Result<Box<&dyn SigningKey>> {
    let mut any_flags = false;
    for subkey in identity.key.secret_subkeys.iter().rev() {
        let (present, allows) = subkey_signing_flags(subkey);
        any_flags |= present;
        if allows {
            return Ok(Box::new(&subkey.key as &dyn SigningKey));
        }
    }
    let (primary_present, primary_allows) = primary_signing_flags(&identity.key);
    any_flags |= primary_present;
    if primary_allows {
        return Ok(Box::new(&identity.key.primary_key as &dyn SigningKey));
    }
    if !any_flags {
        if let Some(subkey) = identity
            .key
            .secret_subkeys
            .iter()
            .rev()
            .find(|subkey| subkey.algorithm().can_sign())
        {
            return Ok(Box::new(&subkey.key as &dyn SigningKey));
        }
        if identity.key.algorithm().can_sign() {
            return Ok(Box::new(&identity.key.primary_key as &dyn SigningKey));
        }
    }
    Err(Error::Key(
        "OpenPGP gizli anahtarında imzalama yetkili bir (alt) anahtar bulunamadı",
    ))
}

fn sign_info(
    identity: &OpenPgpIdentity,
    signer: &impl SigningKey,
    kind: OpenPgpSignKind,
) -> OpenPgpSignInfo {
    OpenPgpSignInfo {
        kind,
        signer_fingerprint: signer.fingerprint().to_string(),
        signer_is_subkey: signer.fingerprint() != identity.key.primary_key.fingerprint(),
    }
}

fn sign_error(what: &'static str) -> Error {
    Error::OpenPgp(what)
}

/// Produces a detached OpenPGP signature (binary by default, ASCII-armored
/// when `armor` is true) with SHA-256 over `input`. The signing subkey (or
/// primary key) is selected by [`signing_key`]; the passphrase applies to that
/// key. Output must be written to a temporary file by callers that require
/// all-or-nothing publication.
pub fn sign_openpgp_detached<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    identity: &OpenPgpIdentity,
    passphrase: Option<&str>,
    armor: bool,
) -> Result<OpenPgpSignInfo> {
    let signer = signing_key(identity)?;
    let password = openpgp_password(passphrase);
    let mut rng = rand::rng();
    let detached = DetachedSignature::sign_binary_data(
        &mut rng,
        &signer,
        &password,
        OPENPGP_SIGN_HASH,
        input,
    )
    .map_err(|_| {
        sign_error(
            "OpenPGP ayrık imzası üretilemedi (gizli anahtar parola korumalıysa doğru parolayı verin)",
        )
    })?;
    if armor {
        detached
            .to_armored_writer(output, ArmorOptions::default())
            .map_err(|_| {
                sign_error(
                    "OpenPGP ayrık imzası yazılamadı (gizli anahtar parola korumalıysa doğru parolayı verin)",
                )
            })?;
    } else {
        detached.to_writer(output).map_err(|_| {
            sign_error(
                "OpenPGP ayrık imzası yazılamadı (gizli anahtar parola korumalıysa doğru parolayı verin)",
            )
        })?;
    }
    Ok(sign_info(identity, &signer, OpenPgpSignKind::Detached))
}

/// Produces a clearsigned OpenPGP text message. The whole input must be valid
/// UTF-8 text; line endings are normalized by rpgp for hashing, as required by
/// the OpenPGP cleartext signature framework. Output is always ASCII-armored.
pub fn sign_openpgp_clearsigned<W: Write>(
    text: &str,
    output: &mut W,
    identity: &OpenPgpIdentity,
    passphrase: Option<&str>,
) -> Result<OpenPgpSignInfo> {
    let signer = signing_key(identity)?;
    let password = openpgp_password(passphrase);
    let mut rng = rand::rng();
    let message = CleartextSignedMessage::sign(&mut rng, text, &signer, &password).map_err(|_| {
        sign_error(
            "OpenPGP clearsigned mesajı üretilemedi (gizli anahtar parola korumalıysa doğru parolayı verin)",
        )
    })?;
    message
        .to_armored_writer(output, ArmorOptions::default())
        .map_err(|_| {
            sign_error(
                "OpenPGP clearsigned mesajı yazılamadı (gizli anahtar parola korumalıysa doğru parolayı verin)",
            )
        })?;
    Ok(sign_info(identity, &signer, OpenPgpSignKind::Clearsigned))
}

/// Produces a signed-only OpenPGP message (binary by default, ASCII-armored
/// when `armor` is true) carrying the input as literal data. `input` is read
/// through rpgp's message builder; callers choose the output type.
pub fn sign_openpgp_inline<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    identity: &OpenPgpIdentity,
    passphrase: Option<&str>,
    armor: bool,
) -> Result<OpenPgpSignInfo> {
    let signer = signing_key(identity)?;
    let password = openpgp_password(passphrase);
    let mut rng = rand::rng();
    let mut builder = MessageBuilder::from_reader("", input);
    builder.sign(&signer, password, OPENPGP_SIGN_HASH);
    if armor {
        builder
            .to_armored_writer(&mut rng, ArmorOptions::default(), output)
            .map_err(|_| {
                sign_error(
                    "OpenPGP imzalı mesajı üretilemedi (gizli anahtar parola korumalıysa doğru parolayı verin)",
                )
            })?;
    } else {
        builder
            .to_writer(&mut rng, output)
            .map_err(|_| {
                sign_error(
                    "OpenPGP imzalı mesajı üretilemedi (gizli anahtar parola korumalıysa doğru parolayı verin)",
                )
            })?;
    }
    Ok(sign_info(identity, &signer, OpenPgpSignKind::SignedMessage))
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

/// Describes whether an OpenPGP encrypted message also carries a signature.
#[derive(Debug, Clone, Default)]
pub struct OpenPgpEncryptInfo {
    /// True when an OpenPGP signature was added before encryption.
    pub signed: bool,
    /// Fingerprint of the signing key, when signed.
    pub signer_fingerprint: Option<String>,
    /// True when a signing subkey was used instead of the primary key.
    pub signer_is_subkey: bool,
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
    encrypt_openpgp_inner(
        input,
        output,
        OpenPgpEncryptionTarget::Recipients(recipients),
        None,
        armor,
    )
    .map(|_| ())
}

/// Encrypts to the supplied certificates and adds an OpenPGP signature from
/// `signer` before encryption (sign-then-encrypt). The signature is verified
/// only when the recipient passes verification certificates to
/// [`decrypt_openpgp_verified`] or the CLI's `--verify-key`; otherwise decryption
/// succeeds with an explicit warning. Signing uses SHA-256 and the same key
/// selection as [`sign_openpgp_detached`].
pub fn encrypt_openpgp_signed<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    recipients: &[OpenPgpRecipient],
    signer: &OpenPgpIdentity,
    passphrase: Option<&str>,
    armor: bool,
) -> Result<OpenPgpEncryptInfo> {
    encrypt_openpgp_inner(
        input,
        output,
        OpenPgpEncryptionTarget::Recipients(recipients),
        Some((signer, passphrase)),
        armor,
    )
}

enum OpenPgpEncryptionTarget<'a> {
    Recipients(&'a [OpenPgpRecipient]),
    Password(&'a str),
}

/// Encrypts a stream with a message password (SKESK v4 + SEIPD v1, AES-256)
/// instead of recipient certificates. The string-to-key specifier is
/// iterated-and-salted SHA-256, which GnuPG 2.4.x can read; it is not a
/// memory-hard KDF, so the message password must be strong. `armor` writes
/// ASCII-armored output instead of binary.
pub fn encrypt_openpgp_password<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    message_password: &str,
    armor: bool,
) -> Result<()> {
    encrypt_openpgp_inner(
        input,
        output,
        OpenPgpEncryptionTarget::Password(message_password),
        None,
        armor,
    )
    .map(|_| ())
}

/// Encrypts a stream with a message password and adds an OpenPGP signature
/// from `signer` before encryption (sign-then-encrypt). The signature is
/// verified only when the recipient passes verification certificates to
/// [`decrypt_openpgp_password_verified`] or the CLI's `--verify-key`.
pub fn encrypt_openpgp_password_signed<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    message_password: &str,
    signer: &OpenPgpIdentity,
    signer_passphrase: Option<&str>,
    armor: bool,
) -> Result<OpenPgpEncryptInfo> {
    encrypt_openpgp_inner(
        input,
        output,
        OpenPgpEncryptionTarget::Password(message_password),
        Some((signer, signer_passphrase)),
        armor,
    )
}

fn encrypt_openpgp_inner<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    target: OpenPgpEncryptionTarget<'_>,
    signer: Option<(&OpenPgpIdentity, Option<&str>)>,
    armor: bool,
) -> Result<OpenPgpEncryptInfo> {
    match &target {
        OpenPgpEncryptionTarget::Recipients([]) => {
            return Err(Error::Key("en az bir OpenPGP alıcı sertifikası gerekli"));
        }
        OpenPgpEncryptionTarget::Password("") => {
            return Err(Error::Passphrase("OpenPGP mesaj parolası boş olamaz"));
        }
        _ => {}
    }
    let mut rng = rand::rng();
    let mut signer_key = None;
    let mut signer_password = None;
    let mut signer_fingerprint = None;
    let mut signer_is_subkey = false;
    if let Some((identity, passphrase)) = signer {
        let key = signing_key(identity)?;
        signer_fingerprint = Some(key.fingerprint().to_string());
        signer_is_subkey = key.fingerprint() != identity.key.primary_key.fingerprint();
        signer_password = Some(openpgp_password(passphrase));
        signer_key = Some(key);
    }
    let mut builder =
        MessageBuilder::from_reader("", input).seipd_v1(&mut rng, SymmetricKeyAlgorithm::AES256);
    if let (Some(key), Some(password)) = (&signer_key, signer_password) {
        builder.sign(key, password, OPENPGP_SIGN_HASH);
    }
    if let OpenPgpEncryptionTarget::Password(password) = &target {
        let s2k = StringToKey::new_default(&mut rng);
        builder
            .encrypt_with_password(s2k, &openpgp_password(Some(password)))
            .map_err(|_| Error::Crypto("OpenPGP simetrik şifreleme başarısız"))?;
    }
    let recipients: &[OpenPgpRecipient] = match &target {
        OpenPgpEncryptionTarget::Recipients(recipients) => recipients,
        OpenPgpEncryptionTarget::Password(_) => &[],
    };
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
    Ok(OpenPgpEncryptInfo {
        signed: signer_fingerprint.is_some(),
        signer_fingerprint,
        signer_is_subkey,
    })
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
    decrypt_openpgp_inner(
        input,
        output,
        OpenPgpDecryptSource::Keys {
            identities,
            passphrase,
        },
        &[],
    )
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
    decrypt_openpgp_inner(
        input,
        output,
        OpenPgpDecryptSource::Keys {
            identities,
            passphrase,
        },
        verify_keys,
    )
}

/// Decrypts a password-based OpenPGP message (SKESK + SEIPD) and writes the
/// plaintext to `output`. OpenPGP signatures, if present, are not verified;
/// use [`decrypt_openpgp_password_verified`] to require them to verify.
pub fn decrypt_openpgp_password<R: Read + Debug + Send, W: Write>(
    input: &mut R,
    output: &mut W,
    message_password: &str,
) -> Result<OpenPgpDecryptInfo> {
    decrypt_openpgp_inner(
        input,
        output,
        OpenPgpDecryptSource::Password(message_password),
        &[],
    )
}

/// Decrypts a password-based OpenPGP message and requires its embedded
/// signature to verify against at least one supplied certificate. The output
/// stream receives plaintext before the final verification result is known;
/// the CLI writes to a temporary file and publishes it only after success.
pub fn decrypt_openpgp_password_verified<R: Read + Debug + Send, W: Write>(
    input: &mut R,
    output: &mut W,
    message_password: &str,
    verify_keys: &[OpenPgpRecipient],
) -> Result<OpenPgpDecryptInfo> {
    if verify_keys.is_empty() {
        return Err(Error::Key(
            "en az bir OpenPGP doğrulama sertifikası gerekli",
        ));
    }
    decrypt_openpgp_inner(
        input,
        output,
        OpenPgpDecryptSource::Password(message_password),
        verify_keys,
    )
}

enum OpenPgpDecryptSource<'a> {
    Keys {
        identities: &'a [OpenPgpIdentity],
        passphrase: Option<&'a str>,
    },
    Password(&'a str),
}

fn decrypt_openpgp_inner<R: Read + Debug + Send, W: Write>(
    input: &mut R,
    output: &mut W,
    source: OpenPgpDecryptSource<'_>,
    verify_keys: &[OpenPgpRecipient],
) -> Result<OpenPgpDecryptInfo> {
    match &source {
        OpenPgpDecryptSource::Keys { identities: [], .. } => {
            return Err(Error::Key("en az bir OpenPGP gizli anahtarı gerekli"));
        }
        OpenPgpDecryptSource::Password("") => {
            return Err(Error::Passphrase("OpenPGP mesaj parolası boş olamaz"));
        }
        _ => {}
    }
    let (msg, _headers) = Message::from_reader(BufReader::new(input)).map_err(|_| {
        Error::Format("OpenPGP mesajı okunamadı (zırhlı veya ikili mesaj bekleniyor)")
    })?;
    let mut msg = match &source {
        OpenPgpDecryptSource::Keys {
            identities,
            passphrase,
        } => {
            let password = match passphrase {
                Some(value) => Password::from((*value).to_owned()),
                None => Password::empty(),
            };
            let ring = TheRing {
                secret_keys: identities.iter().map(|identity| &identity.key).collect(),
                key_passwords: vec![&password; identities.len()],
                ..Default::default()
            };
            let (decrypted, _result) = msg
                .decrypt_the_ring(ring, true)
                .map_err(|_| Error::Authentication)?;
            decrypted
        }
        OpenPgpDecryptSource::Password(message_password) => msg
            .decrypt_with_password(&openpgp_password(Some(message_password)))
            .map_err(|_| Error::Authentication)?,
    };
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

    #[test]
    fn openpgp_sign_detached_clearsigned_and_inline_roundtrip() {
        use std::io::Cursor;

        let (secret, public) = test_key(4);
        let identity = OpenPgpIdentity::parse(&secret).unwrap();
        let (_, other_public) = test_key(5);
        let recipient = || OpenPgpRecipient::parse(&public).unwrap();
        let other_recipient = || OpenPgpRecipient::parse(&other_public).unwrap();
        let plain: Vec<u8> = (0..40_000usize).map(|i| (i % 251) as u8).collect();

        // Detached binary signature, verified by the matching certificate only.
        let mut signature = Vec::new();
        let info =
            sign_openpgp_detached(&mut &plain[..], &mut signature, &identity, None, false).unwrap();
        assert_eq!(info.kind, OpenPgpSignKind::Detached);
        assert!(info.signer_is_subkey);
        assert!(!signature.starts_with(b"-----BEGIN PGP SIGNATURE-----"));
        let verified =
            verify_detached_openpgp(&mut Cursor::new(&plain), &signature, &[recipient()]).unwrap();
        assert_eq!(verified.kind, OpenPgpVerifyKind::Detached);
        assert!(verify_detached_openpgp(
            &mut Cursor::new(&plain),
            &signature,
            &[other_recipient()]
        )
        .is_err());
        let mut tampered = plain.clone();
        tampered[123] ^= 1;
        assert!(
            verify_detached_openpgp(&mut Cursor::new(&tampered), &signature, &[recipient()])
                .is_err()
        );

        // Armored detached signature.
        let mut armored = Vec::new();
        let info =
            sign_openpgp_detached(&mut &plain[..], &mut armored, &identity, None, true).unwrap();
        assert_eq!(info.kind, OpenPgpSignKind::Detached);
        assert!(armored.starts_with(b"-----BEGIN PGP SIGNATURE-----"));
        verify_detached_openpgp(&mut Cursor::new(&plain), &armored, &[recipient()]).unwrap();

        // Clearsigned text preserves dash-escaped lines and is verified by the
        // same certificate; another certificate must be rejected.
        let text = "OpenPGP sign test\n- dash-prefixed line\nİkinci satır.\n";
        let mut clearsigned = Vec::new();
        let info = sign_openpgp_clearsigned(text, &mut clearsigned, &identity, None).unwrap();
        assert_eq!(info.kind, OpenPgpSignKind::Clearsigned);
        let clearsigned = String::from_utf8(clearsigned).unwrap();
        assert!(clearsigned.starts_with("-----BEGIN PGP SIGNED MESSAGE-----"));
        let verified = verify_clearsigned_openpgp(&clearsigned, &[recipient()]).unwrap();
        assert_eq!(verified.kind, OpenPgpVerifyKind::Clearsigned);
        assert!(verify_clearsigned_openpgp(&clearsigned, &[other_recipient()]).is_err());

        // Signed-only message, binary and armored, extracts the original bytes.
        for armor in [false, true] {
            let mut inline = Vec::new();
            let info =
                sign_openpgp_inline(&mut &plain[..], &mut inline, &identity, None, armor).unwrap();
            assert_eq!(info.kind, OpenPgpSignKind::SignedMessage);
            if armor {
                assert!(inline.starts_with(b"-----BEGIN PGP MESSAGE-----"));
            }
            let mut extracted = Vec::new();
            let verified =
                verify_signed_openpgp(&mut &inline[..], &mut extracted, &[recipient()]).unwrap();
            assert_eq!(verified.kind, OpenPgpVerifyKind::SignedMessage);
            assert_eq!(extracted, plain);
        }
    }

    #[test]
    fn openpgp_signed_encryption_roundtrip_and_verification() {
        let (signer_secret, signer_public) = test_key(6);
        let (recipient_secret, recipient_public) = test_key(7);
        let (_, wrong_public) = test_key(8);
        let signer = OpenPgpIdentity::parse(&signer_secret).unwrap();
        let plain: Vec<u8> = (0..70_000usize).map(|i| (i % 251) as u8).collect();
        let recipient_identity = || OpenPgpIdentity::parse(&recipient_secret).unwrap();
        let signer_cert = || OpenPgpRecipient::parse(&signer_public).unwrap();

        let mut ciphertext = Vec::new();
        let info = encrypt_openpgp_signed(
            &mut &plain[..],
            &mut ciphertext,
            &[OpenPgpRecipient::parse(&recipient_public).unwrap()],
            &signer,
            None,
            false,
        )
        .unwrap();
        assert!(info.signed);
        assert!(info.signer_fingerprint.is_some());
        assert!(info.signer_is_subkey);
        assert!(!ciphertext.starts_with(b"-----BEGIN PGP MESSAGE-----"));

        // With the signer's certificate the embedded signature is required and
        // verified; the plaintext matches.
        let mut verified_plain = Vec::new();
        let decrypt_info = decrypt_openpgp_verified(
            &mut &ciphertext[..],
            &mut verified_plain,
            &[recipient_identity()],
            None,
            &[signer_cert()],
        )
        .unwrap();
        assert_eq!(verified_plain, plain);
        assert!(decrypt_info.signed);
        assert_eq!(decrypt_info.verified_by.len(), 1);

        // Without verification certificates decryption succeeds but reports the
        // signature as unverified.
        let mut unverified_plain = Vec::new();
        let decrypt_info = decrypt_openpgp(
            &mut &ciphertext[..],
            &mut unverified_plain,
            &[recipient_identity()],
            None,
        )
        .unwrap();
        assert_eq!(unverified_plain, plain);
        assert!(decrypt_info.signed);
        assert!(decrypt_info.verified_by.is_empty());

        // A different certificate must not validate the signature.
        let mut wrong_plain = Vec::new();
        assert!(decrypt_openpgp_verified(
            &mut &ciphertext[..],
            &mut wrong_plain,
            &[recipient_identity()],
            None,
            &[OpenPgpRecipient::parse(&wrong_public).unwrap()],
        )
        .is_err());

        // Tampered ciphertext must fail before publishing plaintext.
        let mut tampered = ciphertext.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 1;
        let mut tampered_plain = Vec::new();
        assert!(decrypt_openpgp(
            &mut &tampered[..],
            &mut tampered_plain,
            &[recipient_identity()],
            None,
        )
        .is_err());

        // Armored signed+encrypted output round-trips as well.
        let mut armored = Vec::new();
        let info = encrypt_openpgp_signed(
            &mut &plain[..],
            &mut armored,
            &[OpenPgpRecipient::parse(&recipient_public).unwrap()],
            &signer,
            None,
            true,
        )
        .unwrap();
        assert!(info.signed);
        assert!(armored.starts_with(b"-----BEGIN PGP MESSAGE-----"));
        let mut armored_plain = Vec::new();
        decrypt_openpgp_verified(
            &mut &armored[..],
            &mut armored_plain,
            &[recipient_identity()],
            None,
            &[signer_cert()],
        )
        .unwrap();
        assert_eq!(armored_plain, plain);
    }
}
