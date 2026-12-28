//! Interoperability with the age v1 file format: X25519, scrypt passphrases and
//! OpenSSH Ed25519 recipients.
//!
//! This module implements the C2SP age v1 **classical X25519** recipient type
//! (`age1…` / `AGE-SECRET-KEY-1…`), the **scrypt** passphrase recipient, and
//! the legacy **`ssh-ed25519`** recipient type (an OpenSSH Ed25519 key reused
//! for encryption). It also provides strict ASCII armor for age files. It is an
//! interoperability path, not a new Sable wire format.
//! It does **not** implement age's post-quantum `mlkem768x25519` recipients
//! (`age1pq1…`), `ssh-rsa`, ECDSA SSH keys, or plugins. Files written here are
//! ordinary age v1 files and contain no Sable sender signature.
//!
//! None of these age recipient types is post-quantum: X25519, scrypt and
//! `ssh-ed25519` are classical. `ssh-ed25519` also embeds a 32-bit fingerprint of
//! the SSH public key in the header (not anonymous).
//!
//! Specification: https://c2sp.org/age (age v1) and the age repository's
//! `agessh` package for the legacy SSH recipient types. Beta / Experimental; no
//! independent audit.

use std::collections::HashSet;
use std::io::{self, BufRead, BufReader, Read, Write};

use base64::engine::general_purpose::{STANDARD as B64_STANDARD, STANDARD_NO_PAD as B64};
use base64::Engine as _;
use bech32::{Bech32, Hrp};
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use ed25519_dalek::{SigningKey, VerifyingKey};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use rand_core::Rng as _;
use sha2::{Digest, Sha256};
use ssh_key::{PrivateKey, PublicKey as SshPublicKey};
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::{Zeroize, Zeroizing};

use crate::error::{Error, Result};
use crate::rng_bridge::os_rng;

const VERSION_LINE: &[u8] = b"age-encryption.org/v1\n";
const CHUNK: usize = 64 * 1024;
const TAG: usize = 16;
const HEADER_LIMIT: usize = 1024 * 1024;
const MAX_STANZAS: usize = 256;
const MAX_LINE: usize = 1024;
const MAX_STANZA_BODY: usize = 64 * 1024;

const X25519_LABEL: &[u8] = b"age-encryption.org/v1/X25519";
const SSH_ED25519_LABEL: &[u8] = b"age-encryption.org/v1/ssh-ed25519";
const SCRYPT_LABEL: &[u8] = b"age-encryption.org/v1/scrypt";
/// Opening marker of an ASCII-armored age v1 file.
pub const AGE_ARMOR_BEGIN: &str = "-----BEGIN AGE ENCRYPTED FILE-----";
/// Closing marker of an ASCII-armored age v1 file.
pub const AGE_ARMOR_END: &str = "-----END AGE ENCRYPTED FILE-----";
const ARMOR_LINE_LEN: usize = 64;
const ARMOR_BYTES_PER_LINE: usize = 48;

/// age's default scrypt work factor (log2 N), matching the reference CLI.
pub const DEFAULT_SCRYPT_WORK_FACTOR: u8 = 18;
/// Lowest scrypt work factor accepted by this implementation.
pub const MIN_SCRYPT_WORK_FACTOR: u8 = 10;
/// Highest scrypt work factor accepted when decrypting or encrypting. The
/// reference implementation's default upper limit is 22.
pub const MAX_SCRYPT_WORK_FACTOR: u8 = 22;

type HmacSha256 = Hmac<Sha256>;

/// One age v1 recipient for encryption.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum AgeRecipient {
    /// Classical `age1…` X25519 recipient (32-byte public key).
    X25519([u8; 32]),
    /// OpenSSH `ssh-ed25519` recipient (32-byte Ed25519 public key).
    SshEd25519([u8; 32]),
}

/// One age v1 identity for decryption.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgeIdentity {
    /// Classical `AGE-SECRET-KEY-1…` X25519 identity (32-byte secret).
    X25519([u8; 32]),
    /// OpenSSH Ed25519 private key (32-byte Ed25519 seed).
    SshEd25519([u8; 32]),
}

fn invalid(msg: &'static str) -> Error {
    Error::Format(msg)
}

fn hkdf32(ikm: &[u8], salt: &[u8], info: &[u8]) -> Zeroizing<[u8; 32]> {
    let hkdf = Hkdf::<Sha256>::new(Some(salt), ikm);
    let mut key = Zeroizing::new([0u8; 32]);
    hkdf.expand(info, &mut key[..])
        .expect("age HKDF length is valid");
    key
}

fn hkdf32_no_salt(ikm: &[u8], info: &[u8]) -> Zeroizing<[u8; 32]> {
    let hkdf = Hkdf::<Sha256>::new(None, ikm);
    let mut key = Zeroizing::new([0u8; 32]);
    hkdf.expand(info, &mut key[..])
        .expect("age HKDF length is valid");
    key
}

/// Parses an `age1…` classical X25519 recipient.
pub fn parse_age_recipient(text: &str) -> Result<[u8; 32]> {
    let value = text.trim();
    if value.starts_with("age1pq") {
        return Err(Error::Key(
            "age1pq1 (post-quantum) alıcıları desteklenmiyor; yalnız klasik age1… X25519 alıcıları",
        ));
    }
    let (hrp, data) = bech32::decode(value).map_err(|_| Error::Key("geçersiz age alıcısı"))?;
    if !hrp.as_str().eq_ignore_ascii_case("age") {
        return Err(Error::Key(
            "yalnız klasik age1… X25519 alıcıları destekleniyor (age1pq1/plugin değil)",
        ));
    }
    data.try_into()
        .map_err(|_| Error::Key("age X25519 alıcısı 32 bayt olmalı"))
}

/// Encodes a 32-byte X25519 public key as `age1…`.
pub fn encode_age_recipient(public: &[u8; 32]) -> String {
    bech32::encode::<Bech32>(Hrp::parse("age").expect("fixed HRP"), public)
        .expect("32-byte age recipient encodes")
}

/// Encodes a 32-byte X25519 identity as a classical `AGE-SECRET-KEY-1…` line.
pub fn encode_age_identity(secret: &[u8; 32]) -> String {
    bech32::encode::<Bech32>(Hrp::parse("age-secret-key-").expect("fixed HRP"), secret)
        .expect("32-byte age identity encodes")
        .to_uppercase()
}

/// SSH wire format of an Ed25519 public key: the `ssh-ed25519` key blob.
fn ssh_ed25519_wire(public: &[u8; 32]) -> [u8; 51] {
    let mut wire = [0u8; 51];
    wire[..4].copy_from_slice(&11u32.to_be_bytes());
    wire[4..15].copy_from_slice(b"ssh-ed25519");
    wire[15..19].copy_from_slice(&32u32.to_be_bytes());
    wire[19..].copy_from_slice(public);
    wire
}

/// age's SSH recipient tag: the first four bytes of SHA-256 over the SSH public
/// key wire format.
fn ssh_ed25519_tag(wire: &[u8]) -> [u8; 4] {
    let digest = Sha256::digest(wire);
    let mut tag = [0u8; 4];
    tag.copy_from_slice(&digest[..4]);
    tag
}

/// Parses an OpenSSH `ssh-ed25519 AAAA…` public key and returns the raw Ed25519
/// public key bytes. `ssh-rsa` and ECDSA keys are rejected explicitly.
pub fn parse_ssh_ed25519_recipient(text: &str) -> Result<[u8; 32]> {
    let key = SshPublicKey::from_openssh(text.trim())
        .map_err(|_| Error::Key("geçersiz OpenSSH ssh-ed25519 açık anahtarı"))?;
    if !key.algorithm().is_ed25519() {
        return Err(Error::Key(
            "age SSH alıcıları için yalnız ssh-ed25519 destekleniyor (ssh-rsa/ECDSA değil)",
        ));
    }
    let public = key
        .key_data()
        .ed25519()
        .ok_or(Error::Key("SSH Ed25519 açık anahtarı okunamadı"))?;
    let bytes: [u8; 32] = *public.as_ref();
    VerifyingKey::from_bytes(&bytes)
        .map_err(|_| Error::Key("SSH Ed25519 açık anahtarı geçersiz eğri noktası"))?;
    Ok(bytes)
}

/// Parses an unencrypted OpenSSH `ssh-ed25519` private key (PEM) and returns the
/// 32-byte Ed25519 seed. Passphrase-protected SSH keys are rejected by this path;
/// they can be used with `sable encrypt`/`decrypt`'s Sable SSH recipient mode.
pub fn parse_ssh_ed25519_identity(text: &str) -> Result<[u8; 32]> {
    let key = PrivateKey::from_openssh(text)
        .map_err(|_| Error::Key("geçersiz OpenSSH ssh-ed25519 gizli anahtarı"))?;
    if key.is_encrypted() {
        return Err(Error::Key(
            "parola korumalı OpenSSH gizli anahtarı age SSH kimliği olarak desteklenmiyor; parolasız bir ed25519 anahtarı kullanın",
        ));
    }
    if !key.algorithm().is_ed25519() {
        return Err(Error::Key(
            "age SSH kimlikleri için yalnız ssh-ed25519 destekleniyor (ssh-rsa/ECDSA değil)",
        ));
    }
    let keypair = key
        .key_data()
        .ed25519()
        .ok_or(Error::Key("SSH Ed25519 gizli anahtarı okunamadı"))?;
    Ok(*keypair.private.as_ref())
}

/// Converts an Ed25519 public key to its Montgomery X25519 public key and
/// returns the SSH wire encoding used for the tag and HKDF salt.
fn ssh_ed25519_recipient_material(public: &[u8; 32]) -> Result<([u8; 32], [u8; 51])> {
    let verifying = VerifyingKey::from_bytes(public)
        .map_err(|_| Error::Key("SSH Ed25519 açık anahtarı geçersiz eğri noktası"))?;
    let wire = ssh_ed25519_wire(public);
    Ok((verifying.to_montgomery().to_bytes(), wire))
}

/// Derives the X25519 secret, X25519 public key and SSH wire encoding from an
/// Ed25519 seed, matching the reference `agessh` package.
fn ssh_ed25519_identity_material(seed: &[u8; 32]) -> (StaticSecret, [u8; 32], [u8; 51]) {
    let signing = SigningKey::from_bytes(seed);
    let verifying = signing.verifying_key();
    let public = verifying.to_bytes();
    let secret = StaticSecret::from(signing.to_scalar_bytes());
    let x25519 = PublicKey::from(&secret).to_bytes();
    let wire = ssh_ed25519_wire(&public);
    (secret, x25519, wire)
}

/// Parses an age identity file: either `AGE-SECRET-KEY-1…` X25519 lines or one
/// unencrypted OpenSSH `ssh-ed25519` private key. PQ identities are rejected
/// explicitly because there is no ML-KEM implementation in this bridge.
pub fn parse_age_identity_file(text: &str) -> Result<Vec<AgeIdentity>> {
    if text.contains("-----BEGIN OPENSSH PRIVATE KEY-----") {
        return Ok(vec![AgeIdentity::SshEd25519(parse_ssh_ed25519_identity(
            text,
        )?)]);
    }
    let mut identities = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with("AGE-SECRET-KEY-PQ-") {
            return Err(Error::Key(
                "AGE-SECRET-KEY-PQ- (age1pq1) kimlikleri desteklenmiyor; yalnız klasik AGE-SECRET-KEY-1…",
            ));
        }
        let (hrp, data) =
            bech32::decode(line).map_err(|_| Error::Key("geçersiz age kimlik satırı"))?;
        if !hrp.as_str().eq_ignore_ascii_case("age-secret-key-") {
            return Err(Error::Key(
                "yalnız klasik AGE-SECRET-KEY-1… age kimlikleri destekleniyor",
            ));
        }
        let bytes: [u8; 32] = data
            .try_into()
            .map_err(|_| Error::Key("age X25519 kimliği 32 bayt olmalı"))?;
        identities.push(AgeIdentity::X25519(bytes));
    }
    if identities.is_empty() {
        return Err(Error::Key(
            "AGE-SECRET-KEY-1… içeren kimlik satırı bulunamadı",
        ));
    }
    Ok(identities)
}

fn wrap_file_key(wrap_key: &[u8; 32], file_key: &[u8; 16]) -> Result<Vec<u8>> {
    let cipher = ChaCha20Poly1305::new_from_slice(wrap_key)
        .map_err(|_| Error::Crypto("age sarma anahtarı geçersiz"))?;
    let wrapped = cipher
        .encrypt(&Nonce::from([0u8; 12]), file_key.as_slice())
        .map_err(|_| Error::Crypto("age dosya anahtarı sarılamadı"))?;
    if wrapped.len() != 32 {
        return Err(Error::Crypto("age sarılı dosya anahtarı 32 bayt değil"));
    }
    Ok(wrapped)
}

fn unwrap_file_key(wrap_key: &[u8; 32], body: &[u8]) -> Option<Zeroizing<[u8; 16]>> {
    if body.len() != 32 {
        return None;
    }
    let cipher = ChaCha20Poly1305::new_from_slice(wrap_key).ok()?;
    let mut key = cipher.decrypt(&Nonce::from([0u8; 12]), body).ok()?;
    if key.len() != 16 {
        key.zeroize();
        return None;
    }
    let mut out = Zeroizing::new([0u8; 16]);
    out.copy_from_slice(&key);
    key.zeroize();
    Some(out)
}

fn x25519_tweak(tweak: &[u8; 32], point: &[u8; 32]) -> [u8; 32] {
    let scalar = StaticSecret::from(*tweak);
    let shared = scalar.diffie_hellman(&PublicKey::from(*point));
    *shared.as_bytes()
}

fn x25519_stanza(recipient: &[u8; 32], file_key: &[u8; 16]) -> Result<Vec<u8>> {
    let mut rng = os_rng();
    let mut eph_bytes = [0u8; 32];
    rng.fill_bytes(&mut eph_bytes);
    let eph_secret = StaticSecret::from(eph_bytes);
    eph_bytes.zeroize();
    let eph_public = PublicKey::from(&eph_secret);
    let recipient_public = PublicKey::from(*recipient);
    let shared = eph_secret.diffie_hellman(&recipient_public);
    if !shared.was_contributory() {
        return Err(Error::Key("age alıcısı düşük mertebeli X25519 anahtarı"));
    }
    let mut salt = [0u8; 64];
    salt[..32].copy_from_slice(eph_public.as_bytes());
    salt[32..].copy_from_slice(recipient);
    let wrap_key = hkdf32(shared.as_bytes(), &salt, X25519_LABEL);
    salt.zeroize();
    let wrapped = wrap_file_key(&wrap_key, file_key)?;
    let mut out = Vec::new();
    out.extend_from_slice(b"-> X25519 ");
    out.extend_from_slice(B64.encode(eph_public.as_bytes()).as_bytes());
    out.push(b'\n');
    out.extend_from_slice(B64.encode(&wrapped).as_bytes());
    out.push(b'\n');
    Ok(out)
}

fn ssh_ed25519_stanza(recipient_public: &[u8; 32], file_key: &[u8; 16]) -> Result<Vec<u8>> {
    let (recipient_x, wire) = ssh_ed25519_recipient_material(recipient_public)?;
    let tag = ssh_ed25519_tag(&wire);
    let mut rng = os_rng();
    let mut eph_bytes = [0u8; 32];
    rng.fill_bytes(&mut eph_bytes);
    let eph_secret = StaticSecret::from(eph_bytes);
    eph_bytes.zeroize();
    let eph_public = PublicKey::from(&eph_secret);
    let shared = eph_secret.diffie_hellman(&PublicKey::from(recipient_x));
    if !shared.was_contributory() {
        return Err(Error::Key(
            "age ssh-ed25519 alıcısı düşük mertebeli X25519 anahtarı",
        ));
    }
    let tweak = hkdf32(&[], &wire, SSH_ED25519_LABEL);
    let twisted = x25519_tweak(&tweak, shared.as_bytes());
    let mut salt = [0u8; 64];
    salt[..32].copy_from_slice(eph_public.as_bytes());
    salt[32..].copy_from_slice(&recipient_x);
    let wrap_key = hkdf32(&twisted, &salt, SSH_ED25519_LABEL);
    salt.zeroize();
    let wrapped = wrap_file_key(&wrap_key, file_key)?;
    let mut out = Vec::new();
    out.extend_from_slice(b"-> ssh-ed25519 ");
    out.extend_from_slice(B64.encode(tag).as_bytes());
    out.push(b' ');
    out.extend_from_slice(B64.encode(eph_public.as_bytes()).as_bytes());
    out.push(b'\n');
    out.extend_from_slice(B64.encode(&wrapped).as_bytes());
    out.push(b'\n');
    Ok(out)
}

fn derive_scrypt(
    passphrase: &str,
    salt: &[u8; 16],
    work_factor: u8,
) -> Result<Zeroizing<[u8; 32]>> {
    let params = scrypt::Params::new(work_factor, 8, 1)
        .map_err(|_| invalid("geçersiz scrypt parametreleri"))?;
    let mut full_salt = Vec::with_capacity(SCRYPT_LABEL.len() + salt.len());
    full_salt.extend_from_slice(SCRYPT_LABEL);
    full_salt.extend_from_slice(salt);
    let mut key = Zeroizing::new([0u8; 32]);
    scrypt::scrypt(passphrase.as_bytes(), &full_salt, &params, &mut key[..])
        .map_err(|_| Error::Crypto("scrypt anahtar türetme başarısız"))?;
    Ok(key)
}

fn scrypt_stanza(file_key: &[u8; 16], passphrase: &str, work_factor: u8) -> Result<Vec<u8>> {
    let mut rng = os_rng();
    let mut salt = [0u8; 16];
    rng.fill_bytes(&mut salt);
    let wrap_key = derive_scrypt(passphrase, &salt, work_factor)?;
    let wrapped = wrap_file_key(&wrap_key, file_key)?;
    let mut out = Vec::new();
    out.extend_from_slice(b"-> scrypt ");
    out.extend_from_slice(B64.encode(salt).as_bytes());
    out.push(b' ');
    out.extend_from_slice(work_factor.to_string().as_bytes());
    out.push(b'\n');
    out.extend_from_slice(B64.encode(&wrapped).as_bytes());
    out.push(b'\n');
    Ok(out)
}

/// Writes the header MAC, payload nonce and STREAM payload for an age file.
fn finish_age<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    mut header: Vec<u8>,
    file_key: &[u8; 16],
    payload_nonce: &[u8; 16],
) -> Result<()> {
    header.extend_from_slice(b"---");
    let mac_key = hkdf32_no_salt(file_key, b"header");
    let mut mac = HmacSha256::new_from_slice(&mac_key[..]).expect("HMAC key length");
    mac.update(&header);
    let mac_tag = mac.finalize().into_bytes();
    header.extend_from_slice(b" ");
    header.extend_from_slice(B64.encode(mac_tag).as_bytes());
    header.push(b'\n');
    output.write_all(&header)?;

    output.write_all(payload_nonce)?;
    let payload_key = hkdf32(file_key, payload_nonce, b"payload");
    let cipher = ChaCha20Poly1305::new_from_slice(&payload_key[..])
        .map_err(|_| Error::Crypto("age yük anahtarı geçersiz"))?;
    let mut buffer = vec![0u8; CHUNK];
    let mut pending: Option<u8> = None;
    let mut counter: u64 = 0;
    loop {
        let mut n = 0usize;
        if let Some(byte) = pending.take() {
            buffer[0] = byte;
            n = 1;
        }
        while n < CHUNK {
            let read = input.read(&mut buffer[n..])?;
            if read == 0 {
                break;
            }
            n += read;
        }
        let is_final = if n < CHUNK {
            true
        } else {
            let mut one = [0u8; 1];
            if input.read(&mut one)? == 0 {
                true
            } else {
                pending = Some(one[0]);
                false
            }
        };
        let mut nonce = [0u8; 12];
        nonce[3..11].copy_from_slice(&counter.to_be_bytes());
        nonce[11] = u8::from(is_final);
        let ct = cipher
            .encrypt(&Nonce::from(nonce), &buffer[..n])
            .map_err(|_| Error::Crypto("age yük parçası şifrelenemedi"))?;
        output.write_all(&ct)?;
        buffer[..n].zeroize();
        if is_final {
            break;
        }
        counter = counter
            .checked_add(1)
            .ok_or(Error::Format("age parça sayacı tükendi"))?;
    }
    Ok(())
}

/// Encrypts a stream to one or more classical age v1 X25519 recipients.
pub fn encrypt_age<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    recipients: &[[u8; 32]],
) -> Result<()> {
    let recipients: Vec<AgeRecipient> = recipients
        .iter()
        .map(|recipient| AgeRecipient::X25519(*recipient))
        .collect();
    encrypt_age_to(input, output, &recipients)
}

/// Encrypts a stream to a non-empty list of X25519 and/or `ssh-ed25519`
/// recipients. Recipient types may be mixed, as age allows; duplicates are
/// rejected. Each stanza uses its own fresh ephemeral key.
pub fn encrypt_age_to<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    recipients: &[AgeRecipient],
) -> Result<()> {
    if recipients.is_empty() {
        return Err(Error::Key("en az bir age alıcısı gerekli"));
    }
    if recipients.len() > MAX_STANZAS {
        return Err(Error::Format("çok fazla age alıcısı"));
    }
    let mut rng = os_rng();
    let mut file_key = Zeroizing::new([0u8; 16]);
    let mut payload_nonce = [0u8; 16];
    rng.fill_bytes(&mut *file_key);
    rng.fill_bytes(&mut payload_nonce);

    let mut header: Vec<u8> = Vec::new();
    header.extend_from_slice(VERSION_LINE);
    let mut seen = HashSet::new();
    for recipient in recipients {
        if !seen.insert(recipient.clone()) {
            return Err(Error::Key("aynı age alıcısı birden fazla kez verilmiş"));
        }
        let stanza = match recipient {
            AgeRecipient::X25519(public) => x25519_stanza(public, &file_key)?,
            AgeRecipient::SshEd25519(public) => ssh_ed25519_stanza(public, &file_key)?,
        };
        header.extend_from_slice(&stanza);
        if header.len() > HEADER_LIMIT {
            return Err(Error::Format("age başlığı çok büyük"));
        }
    }
    finish_age(input, output, header, &file_key, &payload_nonce)
}

/// Encrypts a stream to an scrypt passphrase recipient. This is classical
/// password-based encryption, not post-quantum, and an scrypt stanza may not be
/// combined with other age recipients.
pub fn encrypt_age_with_passphrase<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    passphrase: &str,
    work_factor: u8,
) -> Result<()> {
    if passphrase.is_empty() {
        return Err(Error::Key("age parolası boş olamaz"));
    }
    if !(MIN_SCRYPT_WORK_FACTOR..=MAX_SCRYPT_WORK_FACTOR).contains(&work_factor) {
        return Err(Error::Key(
            "scrypt work factor 10 ile 22 arasında olmalı (log2 N)",
        ));
    }
    let mut rng = os_rng();
    let mut file_key = Zeroizing::new([0u8; 16]);
    let mut payload_nonce = [0u8; 16];
    rng.fill_bytes(&mut *file_key);
    rng.fill_bytes(&mut payload_nonce);

    let mut header: Vec<u8> = Vec::new();
    header.extend_from_slice(VERSION_LINE);
    header.extend_from_slice(&scrypt_stanza(&file_key, passphrase, work_factor)?);
    finish_age(input, output, header, &file_key, &payload_nonce)
}

/// Decodes a canonical (unpadded) base64 argument of an exact byte length.
fn decode_canonical_base64(text: &str, len: usize, what: &'static str) -> Result<Vec<u8>> {
    let bytes = B64.decode(text.as_bytes()).map_err(|_| invalid(what))?;
    if bytes.len() != len || B64.encode(&bytes).as_bytes() != text.as_bytes() {
        return Err(invalid(what));
    }
    Ok(bytes)
}

/// Parses the scrypt work factor exactly as the age specification requires:
/// only digits, no leading zeroes, and within this implementation's limit.
fn parse_scrypt_work_factor(text: &str) -> Result<u8> {
    if text.is_empty()
        || text.starts_with('0')
        || !text.bytes().all(|b| b.is_ascii_digit())
        || text.len() > 2
    {
        return Err(invalid("age scrypt work factor ondalık biçimde değil"));
    }
    let value: u32 = text
        .parse()
        .map_err(|_| invalid("age scrypt work factor geçersiz"))?;
    if value == 0 || value > u32::from(MAX_SCRYPT_WORK_FACTOR) {
        return Err(invalid(
            "age scrypt work factor desteklenen üst sınırın üzerinde",
        ));
    }
    Ok(value as u8)
}

struct Stanza {
    args: Vec<String>,
    body: Vec<u8>,
}

impl Stanza {
    fn kind(&self) -> &str {
        &self.args[0]
    }
}

/// Validates the syntax of stanza types this implementation understands. Other
/// types are kept only so they can be included in the header MAC and skipped;
/// their semantics are unknown to us.
fn validate_stanza(stanza: &Stanza) -> Result<()> {
    match stanza.kind() {
        "X25519" => {
            if stanza.args.len() != 2 {
                return Err(invalid("age X25519 stanza argüman sayısı 2 olmalı"));
            }
            decode_canonical_base64(&stanza.args[1], 32, "age X25519 geçici payı geçersiz")?;
            if stanza.body.len() != 32 {
                return Err(invalid("age X25519 stanza gövdesi 32 bayt olmalı"));
            }
        }
        "ssh-ed25519" => {
            if stanza.args.len() != 3 {
                return Err(invalid(
                    "age ssh-ed25519 stanza argüman sayısı 3 olmalı (etiket + pay)",
                ));
            }
            decode_canonical_base64(&stanza.args[2], 32, "age ssh-ed25519 geçici payı geçersiz")?;
            if stanza.body.len() != 32 {
                return Err(invalid("age ssh-ed25519 stanza gövdesi 32 bayt olmalı"));
            }
        }
        "scrypt" => {
            if stanza.args.len() != 3 {
                return Err(invalid(
                    "age scrypt stanza argüman sayısı 3 olmalı (tuz + work factor)",
                ));
            }
            decode_canonical_base64(&stanza.args[1], 16, "age scrypt tuzu geçersiz")?;
            parse_scrypt_work_factor(&stanza.args[2])?;
            if stanza.body.len() != 32 {
                return Err(invalid("age scrypt stanza gövdesi 32 bayt olmalı"));
            }
        }
        _ => {}
    }
    Ok(())
}

struct ParsedHeader {
    stanzas: Vec<Stanza>,
    /// Raw header up to and including the `---` marker (the MAC input).
    mac_input: Vec<u8>,
    mac: [u8; 32],
}

fn read_line_capped<R: BufRead>(input: &mut R, raw: &mut Vec<u8>, limit: usize) -> Result<bool> {
    let start = raw.len();
    let mut line = Vec::new();
    let n = input.read_until(b'\n', &mut line)?;
    if n == 0 {
        return Ok(false);
    }
    if start + line.len() > limit || line.len() > MAX_LINE {
        return Err(invalid("age başlık satırı çok uzun"));
    }
    if !line.ends_with(b"\n") {
        return Err(invalid("age başlığı kesilmiş"));
    }
    line.pop();
    if line.ends_with(b"\r") || line.contains(&0) {
        return Err(invalid("age başlığında geçersiz satır sonu/bayt"));
    }
    raw.extend_from_slice(&line);
    raw.push(b'\n');
    Ok(true)
}

/// Reads a base64 stanza body: zero or more 64-column lines followed by a final
/// line shorter than 64 columns. The body is checked for canonical base64.
fn read_stanza_body<R: BufRead>(reader: &mut R, raw_header: &mut Vec<u8>) -> Result<Vec<u8>> {
    let mut encoded: Vec<u8> = Vec::new();
    loop {
        let mut line = Vec::new();
        let n = reader.read_until(b'\n', &mut line)?;
        if n == 0 {
            return Err(invalid("age stanza gövdesi kesilmiş"));
        }
        if raw_header.len() + line.len() > HEADER_LIMIT || line.len() > MAX_LINE {
            return Err(invalid("age stanza gövdesi çok büyük"));
        }
        if !line.ends_with(b"\n") || line.ends_with(b"\r\n") {
            return Err(invalid("age stanza gövdesinde geçersiz satır sonu"));
        }
        line.pop();
        if line.contains(&0) {
            return Err(invalid("age stanza gövdesinde geçersiz bayt"));
        }
        if line.len() > 64 {
            return Err(invalid(
                "age stanza gövde satırı 64 sütundan uzun (her tam satır tam 64 olmalı)",
            ));
        }
        raw_header.extend_from_slice(&line);
        raw_header.push(b'\n');
        let is_final_line = line.len() < 64;
        encoded.extend_from_slice(&line);
        if encoded.len() > MAX_STANZA_BODY * 2 {
            return Err(invalid("age stanza gövdesi çok büyük"));
        }
        if is_final_line {
            break;
        }
    }
    let body = B64
        .decode(&encoded)
        .map_err(|_| invalid("age stanza gövdesi base64 değil"))?;
    if body.len() > MAX_STANZA_BODY {
        return Err(invalid("age stanza gövdesi çok büyük"));
    }
    if B64.encode(&body).as_bytes() != encoded.as_slice() {
        return Err(invalid("age stanza gövdesi kanonik base64 değil"));
    }
    Ok(body)
}

fn parse_age_header<R: BufRead>(reader: &mut R) -> Result<ParsedHeader> {
    let mut raw_header: Vec<u8> = Vec::new();
    if !read_line_capped(reader, &mut raw_header, HEADER_LIMIT)? {
        return Err(invalid("age başlığı eksik"));
    }
    if raw_header.as_slice() != VERSION_LINE {
        return Err(invalid(
            "age v1 başlığı değil (age-encryption.org/v1 bekleniyor)",
        ));
    }
    let mut stanzas: Vec<Stanza> = Vec::new();
    let mac_line: Vec<u8>;
    loop {
        let mut line = Vec::new();
        let n = reader.read_until(b'\n', &mut line)?;
        if n == 0 {
            return Err(invalid("age başlığı kesilmiş"));
        }
        if raw_header.len() + line.len() > HEADER_LIMIT || line.len() > MAX_LINE {
            return Err(invalid("age başlığı çok büyük"));
        }
        if !line.ends_with(b"\n") || line.ends_with(b"\r\n") {
            return Err(invalid("age başlığında geçersiz satır sonu"));
        }
        line.pop();
        if line.starts_with(b"--- ") {
            raw_header.extend_from_slice(b"---");
            mac_line = line[4..].to_vec();
            break;
        }
        if !line.starts_with(b"-> ") {
            return Err(invalid("age alıcı stanza'sı bekleniyordu"));
        }
        // Arguments are 1*VCHAR separated by a single space (no empty arguments).
        let vchar_ok = line[3..]
            .iter()
            .all(|b| *b == b' ' || (0x21u8..=0x7eu8).contains(b));
        if !vchar_ok {
            return Err(invalid("age stanza argümanları geçersiz"));
        }
        raw_header.extend_from_slice(&line);
        raw_header.push(b'\n');
        let arg_line = String::from_utf8_lossy(&line[3..]).into_owned();
        let args: Vec<String> = arg_line.split(' ').map(str::to_owned).collect();
        if args.is_empty() || args.iter().any(|a| a.is_empty()) {
            return Err(invalid("age stanza argümanları geçersiz"));
        }
        if stanzas.len() >= MAX_STANZAS {
            return Err(invalid("age stanza sayısı çok fazla"));
        }
        let body = read_stanza_body(reader, &mut raw_header)?;
        let stanza = Stanza { args, body };
        validate_stanza(&stanza)?;
        stanzas.push(stanza);
        if raw_header.len() > HEADER_LIMIT {
            return Err(invalid("age başlığı çok büyük"));
        }
    }
    if stanzas.is_empty() {
        return Err(invalid("age başlığında alıcı stanza'sı yok"));
    }
    if mac_line.len() != 43 {
        return Err(invalid("age başlık MAC satırı 43 base64 karakter olmalı"));
    }
    let mac_bytes = B64
        .decode(&mac_line)
        .map_err(|_| invalid("age başlık MAC'i base64 değil"))?;
    if mac_bytes.len() != 32 || B64.encode(&mac_bytes).as_bytes() != mac_line.as_slice() {
        return Err(invalid("age başlık MAC'i 32 bayt kanonik base64 değil"));
    }
    if raw_header.len() + mac_line.len() + 1 > HEADER_LIMIT {
        return Err(invalid("age başlığı çok büyük"));
    }
    let mut mac = [0u8; 32];
    mac.copy_from_slice(&mac_bytes);
    Ok(ParsedHeader {
        stanzas,
        mac_input: raw_header,
        mac,
    })
}

fn verify_header_mac(header: &ParsedHeader, file_key: &[u8; 16]) -> Result<()> {
    let mac_key = hkdf32_no_salt(file_key, b"header");
    let mut verifier = HmacSha256::new_from_slice(&mac_key[..]).expect("HMAC key length");
    verifier.update(&header.mac_input);
    verifier
        .verify_slice(&header.mac)
        .map_err(|_| Error::Authentication)
}

/// Decrypts a classical age v1 stream with one of the supplied X25519 identities.
pub fn decrypt_age<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    identities: &[[u8; 32]],
) -> Result<()> {
    let identities: Vec<AgeIdentity> = identities
        .iter()
        .map(|secret| AgeIdentity::X25519(*secret))
        .collect();
    decrypt_age_with(input, output, &identities, None)
}

/// Decrypts an age v1 stream using X25519 identities, OpenSSH Ed25519
/// identities and/or an scrypt passphrase. Unsupported stanza types are skipped;
/// an scrypt stanza must be the only stanza in the header and requires the
/// passphrase. No output is written to `output` before the header MAC and the
/// first payload chunk authenticate (payload writes stream after that).
pub fn decrypt_age_with<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    identities: &[AgeIdentity],
    passphrase: Option<&str>,
) -> Result<()> {
    if identities.is_empty() && passphrase.is_none() {
        return Err(Error::Key("en az bir age kimliği veya parola gerekli"));
    }
    let mut reader = BufReader::new(input);
    let header = parse_age_header(&mut reader)?;

    let stanzas = &header.stanzas;
    let scrypt_stanzas = stanzas.iter().filter(|s| s.kind() == "scrypt").count();
    if scrypt_stanzas > 0 && stanzas.len() != 1 {
        return Err(invalid(
            "age scrypt stanza'sı başlıktaki tek alıcı olmalı (diğer alıcılarla karıştırılamaz)",
        ));
    }

    let mut file_key: Option<Zeroizing<[u8; 16]>> = None;
    if scrypt_stanzas == 1 {
        let stanza = &stanzas[0];
        let password = passphrase.ok_or(Error::Key(
            "age dosyası parola ile şifrelenmiş; --passphrase-file veya etkileşimli parola gerekli",
        ))?;
        if password.is_empty() {
            return Err(Error::Key("age parolası boş olamaz"));
        }
        let salt_vec = decode_canonical_base64(&stanza.args[1], 16, "age scrypt tuzu geçersiz")?;
        let mut salt = [0u8; 16];
        salt.copy_from_slice(&salt_vec);
        let work_factor = parse_scrypt_work_factor(&stanza.args[2])?;
        let wrap_key = derive_scrypt(password, &salt, work_factor)?;
        file_key = unwrap_file_key(&wrap_key, &stanza.body);
    } else {
        for identity in identities {
            match identity {
                AgeIdentity::X25519(secret) => {
                    let identity_secret = StaticSecret::from(*secret);
                    let recipient_public = PublicKey::from(&identity_secret);
                    for stanza in stanzas.iter().filter(|s| s.kind() == "X25519") {
                        let eph_vec = decode_canonical_base64(
                            &stanza.args[1],
                            32,
                            "age X25519 geçici payı geçersiz",
                        )?;
                        let mut eph = [0u8; 32];
                        eph.copy_from_slice(&eph_vec);
                        let shared = identity_secret.diffie_hellman(&PublicKey::from(eph));
                        if !shared.was_contributory() {
                            // The age specification requires aborting on an
                            // all-zero shared secret, not merely skipping.
                            return Err(invalid(
                                "age X25519 payı düşük mertebeli (paylaşılan gizli sıfır)",
                            ));
                        }
                        let mut salt = [0u8; 64];
                        salt[..32].copy_from_slice(&eph);
                        salt[32..].copy_from_slice(recipient_public.as_bytes());
                        let wrap_key = hkdf32(shared.as_bytes(), &salt, X25519_LABEL);
                        salt.zeroize();
                        if let Some(key) = unwrap_file_key(&wrap_key, &stanza.body) {
                            file_key = Some(key);
                            break;
                        }
                    }
                }
                AgeIdentity::SshEd25519(seed) => {
                    let (identity_secret, identity_x, wire) = ssh_ed25519_identity_material(seed);
                    let expected_tag = B64.encode(ssh_ed25519_tag(&wire));
                    for stanza in stanzas.iter().filter(|s| s.kind() == "ssh-ed25519") {
                        if stanza.args[1] != expected_tag {
                            continue;
                        }
                        let share_vec = decode_canonical_base64(
                            &stanza.args[2],
                            32,
                            "age ssh-ed25519 geçici payı geçersiz",
                        )?;
                        let mut share = [0u8; 32];
                        share.copy_from_slice(&share_vec);
                        let shared = identity_secret.diffie_hellman(&PublicKey::from(share));
                        if !shared.was_contributory() {
                            return Err(invalid(
                                "age ssh-ed25519 payı düşük mertebeli (paylaşılan gizli sıfır)",
                            ));
                        }
                        let tweak = hkdf32(&[], &wire, SSH_ED25519_LABEL);
                        let twisted = x25519_tweak(&tweak, shared.as_bytes());
                        let mut salt = [0u8; 64];
                        salt[..32].copy_from_slice(&share);
                        salt[32..].copy_from_slice(&identity_x);
                        let wrap_key = hkdf32(&twisted, &salt, SSH_ED25519_LABEL);
                        salt.zeroize();
                        if let Some(key) = unwrap_file_key(&wrap_key, &stanza.body) {
                            file_key = Some(key);
                            break;
                        }
                    }
                }
            }
            if file_key.is_some() {
                break;
            }
        }
    }
    let file_key = file_key.ok_or(Error::Authentication)?;
    // Verify the header MAC before releasing any payload plaintext.
    verify_header_mac(&header, &file_key)?;

    let mut payload_nonce = [0u8; 16];
    if let Err(e) = reader.read_exact(&mut payload_nonce) {
        return Err(match e.kind() {
            io::ErrorKind::UnexpectedEof => Error::Format("age yük nonce'u kesilmiş"),
            _ => Error::Io(e),
        });
    }
    let payload_key = hkdf32(file_key.as_slice(), &payload_nonce, b"payload");
    let cipher = ChaCha20Poly1305::new_from_slice(&payload_key[..])
        .map_err(|_| Error::Crypto("age yük anahtarı geçersiz"))?;
    let mut buffer = vec![0u8; CHUNK + TAG];
    let mut pending: Option<u8> = None;
    let mut counter: u64 = 0;
    loop {
        let mut n = 0usize;
        if let Some(byte) = pending.take() {
            buffer[0] = byte;
            n = 1;
        }
        while n < buffer.len() {
            let read = reader.read(&mut buffer[n..])?;
            if read == 0 {
                break;
            }
            n += read;
        }
        if n < TAG {
            return Err(invalid("age yük parçası kesilmiş"));
        }
        let is_final = if n < buffer.len() {
            true
        } else {
            let mut one = [0u8; 1];
            if reader.read(&mut one)? == 0 {
                true
            } else {
                pending = Some(one[0]);
                false
            }
        };
        if is_final && n == TAG && counter > 0 {
            return Err(invalid("age son parçası boş olamaz"));
        }
        let mut nonce = [0u8; 12];
        nonce[3..11].copy_from_slice(&counter.to_be_bytes());
        nonce[11] = u8::from(is_final);
        let mut plaintext = cipher
            .decrypt(&Nonce::from(nonce), &buffer[..n])
            .map_err(|_| Error::Authentication)?;
        output.write_all(&plaintext)?;
        plaintext.zeroize();
        buffer[..n].zeroize();
        if is_final {
            break;
        }
        counter = counter
            .checked_add(1)
            .ok_or(Error::Format("age parça sayacı tükendi"))?;
    }
    let mut extra = [0u8; 1];
    if reader.read(&mut extra)? != 0 {
        return Err(invalid("age son parçasından sonra fazladan veri var"));
    }
    Ok(())
}

/// Returns true when the next non-whitespace bytes in the reader's buffered
/// window begin with the age armor marker. It only peeks; the reader is not
/// consumed. Use a sufficiently large `BufReader` (or reopen the file) when
/// the input can have more leading whitespace than the buffer holds.
pub fn is_age_armored<R: BufRead>(input: &mut R) -> Result<bool> {
    let buffer = input.fill_buf()?;
    let start = buffer
        .iter()
        .position(|byte| !byte.is_ascii_whitespace())
        .unwrap_or(buffer.len());
    Ok(buffer[start..].starts_with(AGE_ARMOR_BEGIN.as_bytes()))
}

/// Wraps binary age v1 data in strict ASCII armor (`AGE ENCRYPTED FILE`).
///
/// The base64 body uses padding and 64-column lines, matching age's strict PEM
/// armor. The output ends with LF. Callers that need canonical armored input
/// can feed the result to [`dearmor_age`].
pub fn armor_age<R: Read, W: Write>(mut input: R, mut output: W) -> Result<()> {
    output.write_all(AGE_ARMOR_BEGIN.as_bytes())?;
    output.write_all(b"\n")?;
    let mut raw = [0u8; ARMOR_BYTES_PER_LINE];
    loop {
        let mut filled = 0usize;
        while filled < raw.len() {
            let read = input.read(&mut raw[filled..])?;
            if read == 0 {
                break;
            }
            filled += read;
        }
        if filled == 0 {
            break;
        }
        let encoded = B64_STANDARD.encode(&raw[..filled]);
        output.write_all(encoded.as_bytes())?;
        output.write_all(b"\n")?;
        if filled < raw.len() {
            break;
        }
    }
    output.write_all(AGE_ARMOR_END.as_bytes())?;
    output.write_all(b"\n")?;
    output.flush()?;
    Ok(())
}

fn armor_failure(message: &'static str) -> Error {
    Error::Format(message)
}

/// Decodes strict ASCII-armored age v1 data back into binary age bytes.
///
/// Leading and trailing whitespace outside the armor block is accepted; LF and
/// CRLF line endings are accepted. Inside the block, every line must be exact
/// canonical padded base64 with 64-column lines except the final line (which
/// may be shorter, including exactly 64 columns). Blank lines inside the block,
/// headers, a PGP checksum line, raw CR characters, non-canonical base64 and
/// data before/after the block are rejected. The final END line may omit its
/// trailing newline at EOF.
pub fn dearmor_age<R: BufRead, W: Write>(mut input: R, mut output: W) -> Result<()> {
    let mut raw = Vec::new();
    let mut state = 0u8; // 0 = before BEGIN, 1 = body, 2 = after END
    let mut previous_short = false;
    loop {
        raw.clear();
        let read = input.read_until(b'\n', &mut raw)?;
        if read == 0 {
            break;
        }
        let had_newline = raw.ends_with(b"\n");
        if had_newline {
            raw.pop();
            if raw.ends_with(b"\r") {
                raw.pop();
            }
        }
        let has_cr = raw.contains(&b'\r');
        let whitespace_only = raw.iter().all(|byte| matches!(byte, b' ' | b'\t' | b'\r'));
        match state {
            0 => {
                if whitespace_only {
                    continue;
                }
                if raw.as_slice() == AGE_ARMOR_BEGIN.as_bytes() && had_newline {
                    state = 1;
                } else if raw.as_slice() == AGE_ARMOR_BEGIN.as_bytes() {
                    return Err(armor_failure("age armor başlığı kesilmiş"));
                } else {
                    return Err(armor_failure(
                        "age armor başlığı bulunamadı veya öncesinde geçersiz veri var",
                    ));
                }
            }
            1 => {
                if has_cr {
                    return Err(armor_failure("age armor gövdesinde çıplak CR var"));
                }
                if raw.as_slice() == AGE_ARMOR_END.as_bytes() {
                    state = 2;
                    continue;
                }
                if whitespace_only {
                    return Err(armor_failure(
                        "age armor gövdesinde boş veya yalnız boşluk içeren satır olamaz",
                    ));
                }
                if previous_short {
                    return Err(armor_failure("age armor kısa satırından sonra satır geldi"));
                }
                if raw.len() > ARMOR_LINE_LEN {
                    return Err(armor_failure("age armor gövde satırı 64 sütundan uzun"));
                }
                if raw.is_empty() {
                    return Err(armor_failure("age armor gövde satırı boş olamaz"));
                }
                let decoded = B64_STANDARD
                    .decode(&raw)
                    .map_err(|_| armor_failure("age armor gövdesi geçerli base64 değil"))?;
                if B64_STANDARD.encode(&decoded).as_bytes() != raw.as_slice() {
                    return Err(armor_failure("age armor gövdesi kanonik base64 değil"));
                }
                output.write_all(&decoded)?;
                if raw.len() < ARMOR_LINE_LEN {
                    previous_short = true;
                }
                if !had_newline {
                    return Err(armor_failure("age armor bitiş satırı eksik"));
                }
            }
            _ => {
                if whitespace_only {
                    continue;
                }
                return Err(armor_failure(
                    "age armor bitişinden sonra beklenmeyen veri var",
                ));
            }
        }
    }
    if state != 2 {
        return Err(armor_failure(
            "age armor bitiş satırı '-----END AGE ENCRYPTED FILE-----' eksik",
        ));
    }
    output.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ssh_key::private::{Ed25519Keypair, Ed25519PrivateKey};
    use ssh_key::public::Ed25519PublicKey;

    fn keypair(seed: u8) -> ([u8; 32], [u8; 32]) {
        let secret = [seed; 32];
        let public = PublicKey::from(&StaticSecret::from(secret)).to_bytes();
        (secret, public)
    }

    /// Builds a throwaway OpenSSH Ed25519 key pair in memory; no private key
    /// fixture is stored in the repository.
    fn test_ssh_keys(seed: [u8; 32]) -> (String, String) {
        let signing = SigningKey::from_bytes(&seed);
        let keypair = Ed25519Keypair {
            public: Ed25519PublicKey::from(&signing.verifying_key()),
            private: Ed25519PrivateKey::from_bytes(&seed),
        };
        let private = PrivateKey::from(keypair);
        let public = private.public_key().to_openssh().unwrap();
        (
            private
                .to_openssh(ssh_key::LineEnding::LF)
                .unwrap()
                .to_string(),
            public,
        )
    }

    #[test]
    fn recipient_bech32_roundtrip_and_pq_rejection() {
        let (_, public) = keypair(3);
        let text = encode_age_recipient(&public);
        assert!(text.starts_with("age1"));
        assert_eq!(parse_age_recipient(&text).unwrap(), public);
        assert!(parse_age_recipient("age1pq1invaliddata").is_err());
        assert!(parse_age_identity_file("AGE-SECRET-KEY-PQ-1AAAA").is_err());
    }

    #[test]
    fn age_v1_classical_roundtrip_for_boundary_sizes() {
        for size in [0usize, 1, CHUNK - 1, CHUNK, CHUNK + 1, 2 * CHUNK + 5] {
            let (secret, public) = keypair(9);
            let plain: Vec<u8> = (0..size).map(|i| (i % 251) as u8).collect();
            let mut ct = Vec::new();
            encrypt_age(&mut &plain[..], &mut ct, &[public]).unwrap();
            assert!(ct.starts_with(b"age-encryption.org/v1\n"));
            let mut recovered = Vec::new();
            decrypt_age(&mut &ct[..], &mut recovered, &[secret]).unwrap();
            assert_eq!(recovered, plain, "size {size}");
            // Wrong identity must fail.
            let (_, other) = keypair(10);
            let mut wrong = Vec::new();
            assert!(decrypt_age(&mut &ct[..], &mut wrong, &[other]).is_err());
            // Tampered payload must fail.
            let mut bad = ct.clone();
            let last = bad.len() - 1;
            bad[last] ^= 1;
            let mut out = Vec::new();
            assert!(decrypt_age(&mut &bad[..], &mut out, &[secret]).is_err());
        }
    }

    #[test]
    fn scrypt_passphrase_roundtrip_and_wrong_passphrase() {
        let plain = b"age scrypt is classical password-based encryption".to_vec();
        let mut ct = Vec::new();
        encrypt_age_with_passphrase(&mut &plain[..], &mut ct, "correct horse", 10).unwrap();
        assert!(ct.starts_with(b"age-encryption.org/v1\n-> scrypt "));
        assert!(ct.windows(b" 10\n".len()).any(|w| w == b" 10\n"));
        let mut out = Vec::new();
        decrypt_age_with(&mut &ct[..], &mut out, &[], Some("correct horse")).unwrap();
        assert_eq!(out, plain);
        let mut wrong = Vec::new();
        assert!(decrypt_age_with(&mut &ct[..], &mut wrong, &[], Some("wrong")).is_err());
        // A passphrase file is not silently ignored when the file needs scrypt.
        let mut none = Vec::new();
        assert!(decrypt_age_with(&mut &ct[..], &mut none, &[], None).is_err());
        // work factor 23 must be rejected.
        let mut bad = Vec::new();
        assert!(encrypt_age_with_passphrase(&mut &plain[..], &mut bad, "x", 23).is_err());
    }

    #[test]
    fn ssh_ed25519_roundtrip_and_reference_material() {
        let seed = [0x42u8; 32];
        let (private, public) = test_ssh_keys(seed);
        let parsed_public = parse_ssh_ed25519_recipient(&public).unwrap();
        let parsed_seed = parse_ssh_ed25519_identity(&private).unwrap();
        assert_eq!(parsed_seed, seed);
        // Wire encoding matches ssh-key's own marshalling.
        let key = SshPublicKey::from_openssh(&public).unwrap();
        assert_eq!(
            ssh_ed25519_wire(&parsed_public).as_slice(),
            key.to_bytes().unwrap()
        );
        // Public conversion and private conversion agree on the X25519 key.
        let (recipient_x, _) = ssh_ed25519_recipient_material(&parsed_public).unwrap();
        let (_, identity_x, _) = ssh_ed25519_identity_material(&parsed_seed);
        assert_eq!(recipient_x, identity_x);
        // The tag is the first four bytes of SHA-256 over the SSH wire blob.
        assert_eq!(
            ssh_ed25519_tag(&ssh_ed25519_wire(&parsed_public)),
            ssh_ed25519_tag(&key.to_bytes().unwrap())
        );

        let plain: Vec<u8> = (0..70_000usize).map(|i| (i % 251) as u8).collect();
        let mut ct = Vec::new();
        encrypt_age_to(
            &mut &plain[..],
            &mut ct,
            &[AgeRecipient::SshEd25519(parsed_public)],
        )
        .unwrap();
        assert!(ct.starts_with(b"age-encryption.org/v1\n-> ssh-ed25519 "));
        let mut out = Vec::new();
        decrypt_age_with(
            &mut &ct[..],
            &mut out,
            &[AgeIdentity::SshEd25519(parsed_seed)],
            None,
        )
        .unwrap();
        assert_eq!(out, plain);
        // Wrong SSH identity must not decrypt.
        let (other_private, _) = test_ssh_keys([0x11u8; 32]);
        let other_seed = parse_ssh_ed25519_identity(&other_private).unwrap();
        let mut wrong = Vec::new();
        assert!(decrypt_age_with(
            &mut &ct[..],
            &mut wrong,
            &[AgeIdentity::SshEd25519(other_seed)],
            None
        )
        .is_err());
    }

    #[test]
    fn stanza_type_names_are_case_sensitive() {
        let (secret, public) = keypair(21);
        let mut ct = Vec::new();
        encrypt_age(&mut &b"case"[..], &mut ct, &[public]).unwrap();
        let text = String::from_utf8_lossy(&ct).into_owned();
        let lowered = text.replacen("-> X25519 ", "-> x25519 ", 1);
        assert_ne!(text, lowered);
        let mut out = Vec::new();
        assert!(decrypt_age(&mut lowered.as_bytes(), &mut out, &[secret]).is_err());
    }

    #[test]
    fn age_armor_roundtrip_and_strictness() {
        let (secret, public) = keypair(31);
        let plain: Vec<u8> = (0..100_000usize).map(|i| (i % 251) as u8).collect();
        let mut ct = Vec::new();
        encrypt_age(&mut &plain[..], &mut ct, &[public]).unwrap();
        let mut armored = Vec::new();
        armor_age(&ct[..], &mut armored).unwrap();
        let text = String::from_utf8(armored.clone()).unwrap();
        assert!(text.starts_with(AGE_ARMOR_BEGIN));
        assert!(text.trim_end().ends_with(AGE_ARMOR_END));
        assert!(text
            .lines()
            .filter(|line| !line.starts_with("-----"))
            .all(|line| line.len() <= ARMOR_LINE_LEN));

        // Leading/trailing whitespace is allowed; detection peeks without consuming.
        let mut padded = b"\n  \t\n".to_vec();
        padded.extend_from_slice(&armored);
        padded.extend_from_slice(b"\n \t\n");
        let mut reader = BufReader::new(padded.as_slice());
        assert!(is_age_armored(&mut reader).unwrap());
        let mut decoded = Vec::new();
        dearmor_age(&mut reader, &mut decoded).unwrap();
        assert_eq!(decoded, ct);
        assert!(!is_age_armored(&mut BufReader::new(ct.as_slice())).unwrap());

        // CRLF is accepted.
        let crlf = text.replace('\n', "\r\n");
        let mut crlf_out = Vec::new();
        dearmor_age(BufReader::new(crlf.as_bytes()), &mut crlf_out).unwrap();
        assert_eq!(crlf_out, ct);

        let mut recovered = Vec::new();
        decrypt_age(&mut &decoded[..], &mut recovered, &[secret]).unwrap();
        assert_eq!(recovered, plain);

        // A final full 64-column line is valid.
        let mut full_last = Vec::new();
        armor_age(&[0u8; ARMOR_BYTES_PER_LINE * 2][..], &mut full_last).unwrap();
        let mut full_out = Vec::new();
        dearmor_age(BufReader::new(full_last.as_slice()), &mut full_out).unwrap();
        assert_eq!(full_out, vec![0u8; ARMOR_BYTES_PER_LINE * 2]);

        // Rejection cases: garbage before/after, blank line inside, long line, bare CR,
        // missing padding.
        let body_start = text.find('\n').unwrap() + 1;
        let mut garbage_before = b"garbage\n".to_vec();
        garbage_before.extend_from_slice(&armored);
        assert!(dearmor_age(BufReader::new(garbage_before.as_slice()), &mut Vec::new()).is_err());
        let mut garbage_after = armored.clone();
        garbage_after.extend_from_slice(b"garbage\n");
        assert!(dearmor_age(BufReader::new(garbage_after.as_slice()), &mut Vec::new()).is_err());
        let first_body_end = body_start + text[body_start..].find('\n').unwrap() + 1;
        let mut blank_inside = text.clone();
        blank_inside.insert(first_body_end, '\n');
        assert!(dearmor_age(BufReader::new(blank_inside.as_bytes()), &mut Vec::new()).is_err());
        let mut long_line = text.clone();
        long_line.insert_str(body_start, &format!("{}\n", "A".repeat(65)));
        assert!(dearmor_age(BufReader::new(long_line.as_bytes()), &mut Vec::new()).is_err());
        let mut bare_cr = text.clone();
        bare_cr.insert(body_start, '\r');
        assert!(dearmor_age(BufReader::new(bare_cr.as_bytes()), &mut Vec::new()).is_err());
        let mut small = Vec::new();
        armor_age(&[1u8, 2, 3, 4, 5][..], &mut small).unwrap();
        let small = String::from_utf8(small).unwrap();
        let no_padding = small.replacen("=\n", "\n", 1);
        assert_ne!(small, no_padding);
        assert!(dearmor_age(BufReader::new(no_padding.as_bytes()), &mut Vec::new()).is_err());
    }
}
