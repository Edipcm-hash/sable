//! Classical X25519 interoperability with the age v1 file format.
//!
//! This module implements the C2SP age v1 **classical X25519** recipient type
//! (`age1…` / `AGE-SECRET-KEY-1…`). It is an interoperability path, not a new
//! Sable wire format. It does **not** implement age's post-quantum
//! `mlkem768x25519` recipients (`age1pq1…`), scrypt/passphrase recipients, SSH
//! recipients, plugins, or ASCII armor. Files written here are ordinary age v1
//! files and contain no Sable sender signature.
//!
//! Specification: https://c2sp.org/age (age v1). Beta / Experimental; no
//! independent audit.

use std::io::{self, BufRead, BufReader, Read, Write};

use base64::engine::general_purpose::STANDARD_NO_PAD as B64;
use base64::Engine as _;
use bech32::{Bech32, Hrp};
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use rand_core::Rng as _;
use sha2::Sha256;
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

type HmacSha256 = Hmac<Sha256>;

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

/// Parses an age identity file containing `AGE-SECRET-KEY-1…` lines.
/// Comments and blank lines are ignored; PQ identities are rejected explicitly.
pub fn parse_age_identity_file(text: &str) -> Result<Vec<[u8; 32]>> {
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
        identities.push(bytes);
    }
    if identities.is_empty() {
        return Err(Error::Key(
            "AGE-SECRET-KEY-1… içeren kimlik satırı bulunamadı",
        ));
    }
    Ok(identities)
}

/// Encrypts a stream to one or more classical age v1 X25519 recipients.
pub fn encrypt_age<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    recipients: &[[u8; 32]],
) -> Result<()> {
    if recipients.is_empty() {
        return Err(Error::Key("en az bir klasik age alıcısı gerekli"));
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
    let mut seen = std::collections::HashSet::new();
    for recipient in recipients {
        if !seen.insert(*recipient) {
            return Err(Error::Key("aynı age alıcısı birden fazla kez verilmiş"));
        }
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
        let wrap_key = hkdf32(shared.as_bytes(), &salt, b"age-encryption.org/v1/X25519");
        let cipher = ChaCha20Poly1305::new_from_slice(&wrap_key[..])
            .map_err(|_| Error::Crypto("age X25519 wrap anahtarı geçersiz"))?;
        let wrapped = cipher
            .encrypt(&Nonce::from([0u8; 12]), file_key.as_slice())
            .map_err(|_| Error::Crypto("age X25519 dosya anahtarı sarılamadı"))?;
        if wrapped.len() != 32 {
            return Err(Error::Crypto(
                "age X25519 sarılı dosya anahtarı 32 bayt değil",
            ));
        }
        header.extend_from_slice(b"-> X25519 ");
        header.extend_from_slice(B64.encode(eph_public.as_bytes()).as_bytes());
        header.push(b'\n');
        header.extend_from_slice(B64.encode(&wrapped).as_bytes());
        header.push(b'\n');
        salt.zeroize();
        if header.len() > HEADER_LIMIT {
            return Err(Error::Format("age başlığı çok büyük"));
        }
    }
    // Header MAC: HMAC-SHA-256(HKDF(file_key, info="header"), header with "---").
    header.extend_from_slice(b"---");
    let mac_key = hkdf32_no_salt(file_key.as_slice(), b"header");
    let mut mac = HmacSha256::new_from_slice(&mac_key[..]).expect("HMAC key length");
    mac.update(&header);
    let mac_tag = mac.finalize().into_bytes();
    header.extend_from_slice(b" ");
    header.extend_from_slice(B64.encode(mac_tag).as_bytes());
    header.push(b'\n');
    output.write_all(&header)?;

    output.write_all(&payload_nonce)?;
    let payload_key = hkdf32(file_key.as_slice(), &payload_nonce, b"payload");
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

struct Stanza {
    args: Vec<String>,
    body: Vec<u8>,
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

/// Decrypts a classical age v1 stream with one of the supplied X25519 identities.
pub fn decrypt_age<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    identities: &[[u8; 32]],
) -> Result<()> {
    if identities.is_empty() {
        return Err(Error::Key("en az bir age kimliği gerekli"));
    }
    let mut reader = BufReader::new(input);
    let mut raw_header: Vec<u8> = Vec::new();
    if !read_line_capped(&mut reader, &mut raw_header, HEADER_LIMIT)? {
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
        raw_header.extend_from_slice(&line);
        raw_header.push(b'\n');
        let arg_line = String::from_utf8(line[3..].to_vec())
            .map_err(|_| invalid("age stanza argümanı UTF-8 değil"))?;
        let args: Vec<String> = arg_line.split(' ').map(str::to_owned).collect();
        if args.is_empty() || args.iter().any(|a| a.is_empty()) {
            return Err(invalid("age stanza argümanları geçersiz"));
        }
        if stanzas.len() >= MAX_STANZAS {
            return Err(invalid("age stanza sayısı çok fazla"));
        }
        // Stanza body is base64 wrapped at 64 columns; the final line is < 64 chars.
        // To keep parsing strict, we currently accept only the single short line
        // form emitted for 32-byte bodies (all X25519 bodies are 32 bytes).
        if !args[0].eq_ignore_ascii_case("X25519") {
            // We do not support other native types. Consume their body so an
            // otherwise-valid X25519 stanza later in the header can still be found.
            loop {
                let mut body_line = Vec::new();
                let m = reader.read_until(b'\n', &mut body_line)?;
                if m == 0 || m > MAX_LINE {
                    return Err(invalid("age stanza gövdesi kesilmiş/çok uzun"));
                }
                raw_header.extend_from_slice(&body_line);
                if raw_header.len() > HEADER_LIMIT {
                    return Err(invalid("age başlığı çok büyük"));
                }
                if m < 65 {
                    break;
                }
            }
            // Preserve no body for unsupported types; they are ignored.
            stanzas.push(Stanza {
                args,
                body: Vec::new(),
            });
            continue;
        }
        if args.len() != 2 {
            return Err(invalid("age X25519 stanza argüman sayısı 2 olmalı"));
        }
        let eph_bytes = B64
            .decode(args[1].as_bytes())
            .map_err(|_| invalid("age X25519 geçici açık anahtarı base64 değil"))?;
        let eph: [u8; 32] = eph_bytes
            .try_into()
            .map_err(|_| invalid("age X25519 geçici açık anahtarı 32 bayt değil"))?;
        if B64.encode(eph).as_bytes() != args[1].as_bytes() {
            return Err(invalid(
                "age X25519 geçici açık anahtarı kanonik base64 değil",
            ));
        }
        let mut body_line = Vec::new();
        let m = reader.read_until(b'\n', &mut body_line)?;
        if m == 0 || !body_line.ends_with(b"\n") || body_line.ends_with(b"\r\n") || m > 65 {
            return Err(invalid("age X25519 stanza gövdesi kesilmiş/çok uzun"));
        }
        body_line.pop();
        raw_header.extend_from_slice(&body_line);
        raw_header.push(b'\n');
        let body = B64
            .decode(&body_line)
            .map_err(|_| invalid("age X25519 stanza gövdesi base64 değil"))?;
        if body.len() != 32 || B64.encode(&body).as_bytes() != body_line.as_slice() {
            return Err(invalid(
                "age X25519 stanza gövdesi 32 bayt kanonik base64 değil",
            ));
        }
        stanzas.push(Stanza { args, body });
        if raw_header.len() > HEADER_LIMIT {
            return Err(invalid("age başlığı çok büyük"));
        }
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

    // Recover the file key from the first X25519 stanza that our identities open.
    let mut file_key: Option<Zeroizing<[u8; 16]>> = None;
    for identity in identities {
        let identity_secret = StaticSecret::from(*identity);
        let recipient_public = PublicKey::from(&identity_secret);
        for stanza in stanzas
            .iter()
            .filter(|s| s.args.first().map(|a| a.eq_ignore_ascii_case("X25519")) == Some(true))
        {
            let eph_bytes = B64
                .decode(stanza.args[1].as_bytes())
                .map_err(|_| invalid("age X25519 geçici açık anahtarı base64 değil"))?;
            let eph: [u8; 32] = eph_bytes
                .try_into()
                .map_err(|_| invalid("age X25519 geçici açık anahtarı 32 bayt değil"))?;
            let shared = identity_secret.diffie_hellman(&PublicKey::from(eph));
            if !shared.was_contributory() {
                continue;
            }
            let mut salt = [0u8; 64];
            salt[..32].copy_from_slice(&eph);
            salt[32..].copy_from_slice(recipient_public.as_bytes());
            let wrap_key = hkdf32(shared.as_bytes(), &salt, b"age-encryption.org/v1/X25519");
            salt.zeroize();
            let cipher = ChaCha20Poly1305::new_from_slice(&wrap_key[..])
                .map_err(|_| Error::Crypto("age X25519 wrap anahtarı geçersiz"))?;
            if let Ok(mut key) = cipher.decrypt(&Nonce::from([0u8; 12]), stanza.body.as_slice()) {
                if key.len() == 16 {
                    let mut out = Zeroizing::new([0u8; 16]);
                    out.copy_from_slice(&key);
                    key.zeroize();
                    file_key = Some(out);
                    break;
                }
                key.zeroize();
            }
        }
        if file_key.is_some() {
            break;
        }
    }
    let file_key = file_key.ok_or(Error::Authentication)?;
    // Verify header MAC before releasing any payload plaintext.
    let mac_key = hkdf32_no_salt(file_key.as_slice(), b"header");
    let mut verifier = HmacSha256::new_from_slice(&mac_key[..]).expect("HMAC key length");
    verifier.update(&raw_header);
    verifier
        .verify_slice(&mac_bytes)
        .map_err(|_| Error::Authentication)?;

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

#[cfg(test)]
mod tests {
    use super::*;

    fn keypair(seed: u8) -> ([u8; 32], [u8; 32]) {
        let secret = [seed; 32];
        let public = PublicKey::from(&StaticSecret::from(secret)).to_bytes();
        (secret, public)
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
}
