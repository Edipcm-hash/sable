//! Offline threshold recovery shares for a Sable identity passphrase.
//!
//! `recovery-split` divides an identity passphrase into `n` share files so that
//! any `k` of them (the threshold) reconstruct it, while fewer than `k` shares
//! reveal no information about the passphrase. The secret sharing is Shamir's
//! scheme over GF(256) with the AES polynomial; no new dependency is used.
//!
//! This is an **offline recovery aid, not a recovery service or escrow**. The
//! share files do not contain the `.sdrk` identity file, a passphrase verifier
//! or a checksum of the passphrase: `k - 1` shares therefore reveal nothing
//! about the secret (information-theoretic secrecy), and a reconstructed
//! passphrase is validated only by trying to open the identity file. A
//! corrupted share set produces a wrong passphrase, which that check rejects.
//! Changing the passphrase with `sable passwd` invalidates existing shares.
//!
//! Each share file also records a random set identifier and the recipient
//! identifier so that shares from different sets or identities are rejected
//! instead of being combined incorrectly. Shares are not verifiable secret
//! sharing: a malicious share holder can cause recovery to fail, but cannot
//! learn the passphrase from fewer than `k` shares.
//!
//! Beta / Experimental; no independent audit.

use std::fmt;

use rand::Rng;
use zeroize::Zeroizing;

use crate::error::{Error, Result};

/// Opening marker of a Sable recovery share file.
pub const RECOVERY_BEGIN: &str = "-----BEGIN SABLE RECOVERY SHARE-----";
/// Closing marker of a Sable recovery share file.
pub const RECOVERY_END: &str = "-----END SABLE RECOVERY SHARE-----";

const RECOVERY_VERSION: &str = "1";
/// Minimum passphrase length (in Unicode scalar values) accepted for splitting.
pub const MIN_PASSPHRASE_CHARS: usize = 8;
/// Maximum passphrase length in bytes accepted for splitting.
pub const MAX_SECRET_BYTES: usize = 1024;
/// Minimum number of shares in a set.
pub const MIN_SHARES: u8 = 2;
/// Maximum number of shares in a set.
pub const MAX_SHARES: u8 = 32;
/// Minimum threshold of a share set.
pub const MIN_THRESHOLD: u8 = 2;
/// Maximum size of a share file in bytes.
pub const SHARE_FILE_LIMIT: usize = 16 * 1024;

const SET_ID_LEN: usize = 16;
const RECIPIENT_ID_HEX_LEN: usize = 32;

/// One parsed recovery share.
#[derive(Clone)]
pub struct RecoveryShare {
    set_id: [u8; SET_ID_LEN],
    recipient_id_hex: String,
    index: u8,
    threshold: u8,
    shares: u8,
    secret_len: usize,
    /// `x || y`: the share index followed by one GF(256) value per secret byte.
    data: Vec<u8>,
}

impl fmt::Debug for RecoveryShare {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RecoveryShare")
            .field("set_id", &hex::encode(self.set_id))
            .field("recipient_id", &self.recipient_id_hex)
            .field("index", &self.index)
            .field("threshold", &self.threshold)
            .field("shares", &self.shares)
            .field("secret_len", &self.secret_len)
            .finish_non_exhaustive()
    }
}

/// The result of combining a threshold of recovery shares.
#[derive(Debug)]
pub struct CombinedRecovery {
    /// Reconstructed identity passphrase.
    pub passphrase: Zeroizing<String>,
    /// Recipient identifier recorded in the shares.
    pub recipient_id_hex: String,
    /// Random set identifier recorded in the shares.
    pub set_id_hex: String,
    /// Threshold of the set.
    pub threshold: u8,
    /// Total number of shares in the set.
    pub shares: u8,
    /// Number of share files that were combined.
    pub used_shares: usize,
}

fn format_error(message: &'static str) -> Error {
    Error::Format(message)
}

/// Parses one recovery share file. Unknown, duplicate or missing fields,
/// non-canonical hex/decimal encodings and inconsistent parameters are rejected.
pub fn parse_share(bytes: &[u8]) -> Result<RecoveryShare> {
    if bytes.len() > SHARE_FILE_LIMIT {
        return Err(format_error("kurtarma paylaşımı 16 KiB sınırından büyük"));
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|_| format_error("kurtarma paylaşımı geçerli UTF-8 değil"))?;
    let trimmed = text.trim_end_matches(['\r', '\n']);
    let mut lines = trimmed.lines();
    if lines.next() != Some(RECOVERY_BEGIN) {
        return Err(format_error("kurtarma paylaşımı başlığı geçersiz"));
    }
    let mut version: Option<String> = None;
    let mut set: Option<String> = None;
    let mut recipient: Option<String> = None;
    let mut index: Option<String> = None;
    let mut threshold: Option<String> = None;
    let mut shares: Option<String> = None;
    let mut length: Option<String> = None;
    let mut data: Option<String> = None;
    let mut ended = false;
    for line in lines {
        if ended {
            return Err(format_error(
                "kurtarma paylaşımı bitiş satırından sonra veri var",
            ));
        }
        if line == RECOVERY_END {
            ended = true;
            continue;
        }
        let (key, value) = line
            .split_once(": ")
            .ok_or_else(|| format_error("kurtarma paylaşımı satırı geçersiz"))?;
        let slot = match key {
            "version" => &mut version,
            "set" => &mut set,
            "recipient" => &mut recipient,
            "index" => &mut index,
            "threshold" => &mut threshold,
            "shares" => &mut shares,
            "length" => &mut length,
            "data" => &mut data,
            _ => return Err(format_error("kurtarma paylaşımında bilinmeyen alan var")),
        };
        if slot.replace(value.to_owned()).is_some() {
            return Err(format_error("kurtarma paylaşımında yinelenen alan var"));
        }
    }
    if !ended {
        return Err(format_error("kurtarma paylaşımı bitiş satırı eksik"));
    }
    if version.as_deref() != Some(RECOVERY_VERSION) {
        return Err(format_error("desteklenmeyen kurtarma paylaşımı sürümü"));
    }
    let set_text = set.ok_or_else(|| format_error("kurtarma paylaşımında set yok"))?;
    let set_id = decode_canonical_hex(&set_text, "set", SET_ID_LEN)?;
    let recipient_id_hex =
        recipient.ok_or_else(|| format_error("kurtarma paylaşımında recipient yok"))?;
    if recipient_id_hex.len() != RECIPIENT_ID_HEX_LEN
        || decode_canonical_hex(&recipient_id_hex, "recipient", SET_ID_LEN).is_err()
    {
        return Err(format_error("kurtarma paylaşımı alıcı kimliği geçersiz"));
    }
    let shares = parse_u8_field(
        "shares",
        &shares.ok_or_else(|| format_error("kurtarma paylaşımında shares yok"))?,
        MIN_SHARES,
        MAX_SHARES,
    )?;
    let threshold = parse_u8_field(
        "threshold",
        &threshold.ok_or_else(|| format_error("kurtarma paylaşımında threshold yok"))?,
        MIN_THRESHOLD,
        shares,
    )?;
    let index = parse_u8_field(
        "index",
        &index.ok_or_else(|| format_error("kurtarma paylaşımında index yok"))?,
        1,
        shares,
    )?;
    let length = parse_u64_field(
        "length",
        &length.ok_or_else(|| format_error("kurtarma paylaşımında length yok"))?,
    )?;
    if length < MIN_PASSPHRASE_CHARS as u64 || length > MAX_SECRET_BYTES as u64 {
        return Err(format_error("kurtarma paylaşımı uzunluk alanı geçersiz"));
    }
    let secret_len = length as usize;
    let data_text = data.ok_or_else(|| format_error("kurtarma paylaşımında data yok"))?;
    let data = decode_canonical_hex(&data_text, "data", secret_len + 1)?;
    if data[0] != index {
        return Err(format_error(
            "kurtarma paylaşımı verisi paylaşım indeksiyle uyuşmuyor",
        ));
    }
    let mut set_id_array = [0u8; SET_ID_LEN];
    set_id_array.copy_from_slice(&set_id);
    Ok(RecoveryShare {
        set_id: set_id_array,
        recipient_id_hex,
        index,
        threshold,
        shares,
        secret_len,
        data,
    })
}

impl RecoveryShare {
    /// Recipient identifier recorded in this share.
    pub fn recipient_id_hex(&self) -> &str {
        &self.recipient_id_hex
    }

    /// Random set identifier recorded in this share, as lowercase hex.
    pub fn set_id_hex(&self) -> String {
        hex::encode(self.set_id)
    }

    /// One-based share index.
    pub fn index(&self) -> u8 {
        self.index
    }

    /// Reconstruction threshold.
    pub fn threshold(&self) -> u8 {
        self.threshold
    }

    /// Total number of shares in the set.
    pub fn shares(&self) -> u8 {
        self.shares
    }

    /// Byte length of the shared secret (the identity passphrase).
    pub fn secret_len(&self) -> usize {
        self.secret_len
    }

    /// Canonical text representation of this share.
    pub fn encode_text(&self) -> String {
        format!(
            "{RECOVERY_BEGIN}\nversion: {RECOVERY_VERSION}\nset: {}\nrecipient: {}\nindex: {}\nthreshold: {}\nshares: {}\nlength: {}\ndata: {}\n{RECOVERY_END}\n",
            hex::encode(self.set_id),
            self.recipient_id_hex,
            self.index,
            self.threshold,
            self.shares,
            self.secret_len,
            hex::encode(&self.data),
        )
    }
}

fn decode_canonical_hex(value: &str, field: &'static str, expected_len: usize) -> Result<Vec<u8>> {
    let bytes = hex::decode(value).map_err(|_| {
        Error::Format(match field {
            "set" => "kurtarma paylaşımı set alanı hex değil",
            "recipient" => "kurtarma paylaşımı alıcı kimliği hex değil",
            "data" => "kurtarma paylaşımı verisi hex değil",
            _ => "kurtarma paylaşımı alanı hex değil",
        })
    })?;
    if bytes.len() != expected_len {
        return Err(Error::Format(match field {
            "set" => "kurtarma paylaşımı set alanı yanlış uzunlukta",
            "recipient" => "kurtarma paylaşımı alıcı kimliği yanlış uzunlukta",
            "data" => "kurtarma paylaşımı verisi yanlış uzunlukta",
            _ => "kurtarma paylaşımı alanı yanlış uzunlukta",
        }));
    }
    if hex::encode(&bytes) != value {
        return Err(Error::Format(match field {
            "set" => "kurtarma paylaşımı set alanı kanonik hex değil",
            "recipient" => "kurtarma paylaşımı alıcı kimliği kanonik hex değil",
            "data" => "kurtarma paylaşımı verisi kanonik hex değil",
            _ => "kurtarma paylaşımı alanı kanonik hex değil",
        }));
    }
    Ok(bytes)
}

fn parse_u8_field(name: &'static str, value: &str, min: u8, max: u8) -> Result<u8> {
    let parsed: u8 = value.parse().map_err(|_| {
        Error::Format(match name {
            "shares" => "kurtarma paylaşımı shares alanı sayı değil",
            "threshold" => "kurtarma paylaşımı threshold alanı sayı değil",
            "index" => "kurtarma paylaşımı index alanı sayı değil",
            _ => "kurtarma paylaşımı sayısal alanı geçersiz",
        })
    })?;
    if value != parsed.to_string() {
        return Err(Error::Format(match name {
            "shares" => "kurtarma paylaşımı shares alanı kanonik değil",
            "threshold" => "kurtarma paylaşımı threshold alanı kanonik değil",
            "index" => "kurtarma paylaşımı index alanı kanonik değil",
            _ => "kurtarma paylaşımı sayısal alanı kanonik değil",
        }));
    }
    if parsed < min || parsed > max {
        return Err(Error::Format(match name {
            "shares" => "kurtarma paylaşımı shares alanı aralık dışında",
            "threshold" => "kurtarma paylaşımı threshold alanı aralık dışında",
            "index" => "kurtarma paylaşımı index alanı aralık dışında",
            _ => "kurtarma paylaşımı sayısal alanı aralık dışında",
        }));
    }
    Ok(parsed)
}

fn parse_u64_field(name: &'static str, value: &str) -> Result<u64> {
    let parsed: u64 = value
        .parse()
        .map_err(|_| Error::Format("kurtarma paylaşımı length alanı sayı değil"))?;
    if value != parsed.to_string() {
        return Err(Error::Format(
            "kurtarma paylaşımı length alanı kanonik değil",
        ));
    }
    let _ = name;
    Ok(parsed)
}

/// GF(256) multiplication modulo the AES polynomial `x^8 + x^4 + x^3 + x + 1`.
fn gf_mul(a: u8, b: u8) -> u8 {
    let mut x = a;
    let mut y = b;
    let mut product = 0u8;
    for _ in 0..8 {
        if y & 1 != 0 {
            product ^= x;
        }
        let high = x & 0x80;
        x <<= 1;
        if high != 0 {
            x ^= 0x1b;
        }
        y >>= 1;
    }
    product
}

fn gf_pow(mut base: u8, mut exponent: u8) -> u8 {
    let mut result = 1u8;
    while exponent > 0 {
        if exponent & 1 != 0 {
            result = gf_mul(result, base);
        }
        base = gf_mul(base, base);
        exponent >>= 1;
    }
    result
}

fn gf_inv(a: u8) -> u8 {
    // Inverses are only requested for non-zero differences of distinct share
    // indices; a zero input is never valid there.
    if a == 0 {
        0
    } else {
        gf_pow(a, 254)
    }
}

fn validate_parameters(
    passphrase: &str,
    recipient_id_hex: &str,
    shares: u8,
    threshold: u8,
) -> Result<()> {
    if passphrase.chars().count() < MIN_PASSPHRASE_CHARS {
        return Err(Error::Passphrase(
            "kurtarma paylaşımları için parola en az 8 karakter olmalı",
        ));
    }
    if passphrase.len() > MAX_SECRET_BYTES {
        return Err(Error::Passphrase(
            "kurtarma paylaşımları için parola 1024 bayt sınırından büyük",
        ));
    }
    if recipient_id_hex.len() != RECIPIENT_ID_HEX_LEN
        || decode_canonical_hex(recipient_id_hex, "recipient", SET_ID_LEN).is_err()
    {
        return Err(Error::Key("kurtarma paylaşımı için alıcı kimliği geçersiz"));
    }
    if !(MIN_SHARES..=MAX_SHARES).contains(&shares) {
        return Err(Error::Key(
            "kurtarma paylaşımı sayısı 2 ile 32 arasında olmalı",
        ));
    }
    if threshold < MIN_THRESHOLD || threshold > shares {
        return Err(Error::Key(
            "kurtarma eşiği en az 2 ve paylaşım sayısından büyük olmamalı",
        ));
    }
    Ok(())
}

fn split_bytes(secret: &[u8], shares: u8, threshold: u8) -> Vec<Vec<u8>> {
    let mut rng = rand::rng();
    let mut coefficients = vec![0u8; threshold as usize - 1];
    let mut out = vec![vec![0u8; secret.len() + 1]; shares as usize];
    for (position, &byte) in secret.iter().enumerate() {
        rng.fill_bytes(&mut coefficients);
        for index in 1..=shares {
            let mut y = byte;
            let mut power = index;
            for &coefficient in &coefficients {
                y ^= gf_mul(coefficient, power);
                power = gf_mul(power, index);
            }
            let slot = &mut out[(index - 1) as usize];
            slot[0] = index;
            slot[position + 1] = y;
        }
    }
    out
}

/// Splits an identity passphrase into `shares` recovery share files with the
/// given `threshold`. Any `threshold` shares reconstruct the passphrase;
/// fewer reveal no information. Returns the canonical text of each share in
/// index order (1..=shares).
///
/// The passphrase must be at least 8 characters and at most 1024 bytes. The
/// recipient identifier must be the 32-character lowercase hex identifier of
/// the identity whose passphrase is being split.
pub fn split_passphrase(
    passphrase: &str,
    recipient_id_hex: &str,
    shares: u8,
    threshold: u8,
) -> Result<Vec<String>> {
    validate_parameters(passphrase, recipient_id_hex, shares, threshold)?;
    let mut set_id = [0u8; SET_ID_LEN];
    rand::rng().fill_bytes(&mut set_id);
    let share_data = split_bytes(passphrase.as_bytes(), shares, threshold);
    let mut encoded = Vec::with_capacity(shares as usize);
    for (offset, data) in share_data.into_iter().enumerate() {
        let share = RecoveryShare {
            set_id,
            recipient_id_hex: recipient_id_hex.to_owned(),
            index: (offset + 1) as u8,
            threshold,
            shares,
            secret_len: passphrase.len(),
            data,
        };
        encoded.push(share.encode_text());
    }
    Ok(encoded)
}

/// Combines recovery share files back into the identity passphrase.
///
/// All supplied shares must belong to the same set and identity. At least
/// `threshold` distinct shares are required; if more are supplied, all of
/// them are used. A tampered share yields a wrong passphrase or a format
/// error; the CLI validates the result by opening the `.sdrk` identity file.
pub fn combine_share_texts(texts: &[Vec<u8>]) -> Result<CombinedRecovery> {
    if texts.is_empty() {
        return Err(Error::Key("en az bir kurtarma paylaşımı gerekli"));
    }
    let mut shares = Vec::with_capacity(texts.len());
    for text in texts {
        shares.push(parse_share(text)?);
    }
    let first = &shares[0];
    for share in &shares[1..] {
        if share.set_id != first.set_id
            || share.recipient_id_hex != first.recipient_id_hex
            || share.threshold != first.threshold
            || share.shares != first.shares
            || share.secret_len != first.secret_len
        {
            return Err(format_error(
                "kurtarma paylaşımları aynı sete ve kimliğe ait değil",
            ));
        }
    }
    let threshold = first.threshold as usize;
    if shares.len() < threshold {
        return Err(Error::Key(
            "yeterli kurtarma paylaşımı yok (eşik sayısına ulaşılmadı)",
        ));
    }
    let mut seen = [false; (MAX_SHARES as usize) + 1];
    for share in &shares {
        let index = share.index as usize;
        if seen[index] {
            return Err(Error::Key("yinelenen kurtarma paylaşımı indeksi"));
        }
        seen[index] = true;
    }
    let secret_len = first.secret_len;
    let mut secret = Zeroizing::new(vec![0u8; secret_len]);
    let count = shares.len();
    for i in 0..count {
        let xi = shares[i].index;
        let mut lambda = 1u8;
        for (j, share) in shares.iter().enumerate() {
            if i == j {
                continue;
            }
            let xj = share.index;
            let difference = xi ^ xj;
            if difference == 0 {
                return Err(Error::Key("yinelenen kurtarma paylaşımı indeksi"));
            }
            lambda = gf_mul(lambda, gf_mul(xj, gf_inv(difference)));
        }
        for position in 0..secret_len {
            secret[position] ^= gf_mul(lambda, shares[i].data[position + 1]);
        }
    }
    let passphrase = std::str::from_utf8(secret.as_slice())
        .map_err(|_| format_error("birleştirilen kurtarma parolası geçerli UTF-8 değil"))?
        .to_owned();
    if passphrase.chars().count() < MIN_PASSPHRASE_CHARS {
        return Err(format_error(
            "birleştirilen kurtarma parolası en az 8 karakter değil",
        ));
    }
    if passphrase.len() > MAX_SECRET_BYTES {
        return Err(format_error(
            "birleştirilen kurtarma parolası 1024 bayt sınırından büyük",
        ));
    }
    Ok(CombinedRecovery {
        passphrase: Zeroizing::new(passphrase),
        recipient_id_hex: first.recipient_id_hex.clone(),
        set_id_hex: hex::encode(first.set_id),
        threshold: first.threshold,
        shares: first.shares,
        used_shares: count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECIPIENT: &str = "0123456789abcdef0123456789abcdef";
    const PASS: &str = "correct horse battery staple";

    fn shares_of(passphrase: &str, total: u8, threshold: u8) -> Vec<String> {
        split_passphrase(passphrase, RECIPIENT, total, threshold).unwrap()
    }

    #[test]
    fn gf256_multiplication_inverse_and_distribution() {
        assert_eq!(gf_mul(0x57, 0x83), 0xc1);
        assert_eq!(gf_mul(0x02, 0x80), 0x1b);
        assert_eq!(gf_mul(0x00, 0xff), 0x00);
        for value in 1..=255u8 {
            assert_eq!(gf_mul(value, gf_inv(value)), 1, "inverse of {value}");
        }
        assert_eq!(gf_inv(0), 0);
        for a in 0..=255u8 {
            for b in 0..=255u8 {
                let left = gf_mul(a, b);
                let right = gf_mul(b, a);
                assert_eq!(left, right);
                for c in [0u8, 1, 7, 0x80, 0xff] {
                    assert_eq!(gf_mul(a, b ^ c), left ^ gf_mul(a, c));
                }
            }
        }
    }

    #[test]
    fn split_combine_all_thresholds_and_subsets() {
        for (total, threshold) in [(2, 2), (3, 2), (5, 3), (7, 4), (32, 2), (32, 32)] {
            let encoded = shares_of(PASS, total, threshold);
            assert_eq!(encoded.len(), total as usize);
            for text in &encoded {
                let parsed = parse_share(text.as_bytes()).unwrap();
                assert_eq!(parsed.encode_text(), *text);
                assert_eq!(parsed.threshold(), threshold);
                assert_eq!(parsed.shares(), total);
                assert_eq!(parsed.recipient_id_hex(), RECIPIENT);
                assert_eq!(parsed.secret_len(), PASS.len());
            }
            // First, last and a middle selection of threshold shares.
            let first: Vec<Vec<u8>> = encoded[..threshold as usize]
                .iter()
                .map(|s| s.as_bytes().to_vec())
                .collect();
            let last: Vec<Vec<u8>> = encoded[(total - threshold) as usize..]
                .iter()
                .map(|s| s.as_bytes().to_vec())
                .collect();
            let middle_indexes: Vec<usize> = (0..total as usize)
                .filter(|i| i % 2 == 1)
                .take(threshold as usize)
                .collect();
            if middle_indexes.len() == threshold as usize {
                let middle: Vec<Vec<u8>> = middle_indexes
                    .iter()
                    .map(|i| encoded[*i].as_bytes().to_vec())
                    .collect();
                let combined = combine_share_texts(&middle).unwrap();
                assert_eq!(combined.passphrase.as_str(), PASS);
            }
            for subset in [first, last] {
                let combined = combine_share_texts(&subset).unwrap();
                assert_eq!(combined.passphrase.as_str(), PASS);
                assert_eq!(combined.threshold, threshold);
                assert_eq!(combined.shares, total);
                assert_eq!(combined.recipient_id_hex, RECIPIENT);
                assert_eq!(combined.used_shares, threshold as usize);
            }
            // All shares (more than threshold) also reconstruct the secret.
            let all: Vec<Vec<u8>> = encoded.iter().map(|s| s.as_bytes().to_vec()).collect();
            assert_eq!(combine_share_texts(&all).unwrap().passphrase.as_str(), PASS);
            // Fewer than threshold shares must fail.
            if threshold > 2 {
                let fewer: Vec<Vec<u8>> = encoded[..threshold as usize - 1]
                    .iter()
                    .map(|s| s.as_bytes().to_vec())
                    .collect();
                assert!(combine_share_texts(&fewer).is_err());
            }
        }
    }

    #[test]
    fn unicode_long_and_minimum_lengths() {
        let unicode = "Türkçe parola — uzun ve güçlü ✓ 1234567890";
        let encoded = shares_of(unicode, 5, 3);
        let subset: Vec<Vec<u8>> = encoded[1..4]
            .iter()
            .map(|s| s.as_bytes().to_vec())
            .collect();
        assert_eq!(
            combine_share_texts(&subset).unwrap().passphrase.as_str(),
            unicode
        );
        let long = "x".repeat(1024);
        let encoded = shares_of(&long, 3, 2);
        let subset: Vec<Vec<u8>> = encoded[..2].iter().map(|s| s.as_bytes().to_vec()).collect();
        assert_eq!(
            combine_share_texts(&subset).unwrap().passphrase.as_str(),
            long
        );
        assert!(split_passphrase("1234567", RECIPIENT, 5, 3).is_err());
        assert!(split_passphrase(&"x".repeat(1025), RECIPIENT, 5, 3).is_err());
        assert!(split_passphrase(PASS, RECIPIENT, 1, 2).is_err());
        assert!(split_passphrase(PASS, RECIPIENT, 5, 1).is_err());
        assert!(split_passphrase(PASS, RECIPIENT, 5, 6).is_err());
        assert!(split_passphrase(PASS, RECIPIENT, 33, 3).is_err());
        assert!(split_passphrase(PASS, "not-hex", 5, 3).is_err());
        assert_eq!(
            split_passphrase(PASS, &RECIPIENT.to_uppercase(), 5, 3)
                .unwrap_err()
                .to_string(),
            "geçersiz anahtar: kurtarma paylaşımı için alıcı kimliği geçersiz"
        );
    }

    #[test]
    fn mismatched_sets_duplicates_and_tampering_are_rejected_or_detected() {
        let first = shares_of(PASS, 5, 3);
        let second = shares_of(PASS, 5, 3);
        let first_share = parse_share(first[0].as_bytes()).unwrap();
        let second_share = parse_share(second[1].as_bytes()).unwrap();
        assert_ne!(first_share.set_id_hex(), second_share.set_id_hex());
        let mixed = vec![
            first[0].as_bytes().to_vec(),
            first[1].as_bytes().to_vec(),
            second[2].as_bytes().to_vec(),
        ];
        assert!(combine_share_texts(&mixed).is_err());

        let duplicate = vec![
            first[0].as_bytes().to_vec(),
            first[1].as_bytes().to_vec(),
            first[1].as_bytes().to_vec(),
        ];
        assert!(combine_share_texts(&duplicate).is_err());

        // Changing the data changes the reconstructed secret (no integrity
        // check is embedded in shares; the CLI verifies by opening .sdrk).
        let mut tampered_text = first[2].clone();
        let marker = "data: ";
        let start = tampered_text.find(marker).unwrap() + marker.len();
        let byte = tampered_text.as_bytes()[start];
        let replacement = if byte == b'0' { '1' } else { '0' };
        tampered_text.replace_range(start..start + 1, &replacement.to_string());
        let tampered = vec![
            first[0].as_bytes().to_vec(),
            first[1].as_bytes().to_vec(),
            tampered_text.into_bytes(),
        ];
        if let Ok(combined) = combine_share_texts(&tampered) {
            assert_ne!(combined.passphrase.as_str(), PASS);
        }

        // Mixing shares from a different identity fails through the recipient field.
        let other = split_passphrase(PASS, "ffffffffffffffffffffffffffffffff", 5, 3).unwrap();
        let cross_identity = vec![
            first[0].as_bytes().to_vec(),
            first[1].as_bytes().to_vec(),
            other[2].as_bytes().to_vec(),
        ];
        assert!(combine_share_texts(&cross_identity).is_err());
    }

    #[test]
    fn malformed_share_files_are_rejected() {
        let valid = shares_of(PASS, 3, 2);
        let text = valid[0].clone();
        parse_share(text.as_bytes()).unwrap();

        let cases: Vec<String> = vec![
            text.replace("version: 1", "version: 2"),
            text.replace("version: 1", "version: 01"),
            text.replace("threshold: 2", "threshold: 1"),
            text.replace("threshold: 2", "threshold: 04"),
            text.replace("shares: 3", "shares: 33"),
            text.replace("shares: 3", "shares: 1"),
            text.replace("index: 1", "index: 0"),
            text.replace("index: 1", "index: 4"),
            text.replace("length: ", "length: 0"),
            text.replace("data: ", "DATA: "),
            text.replace("set: ", "set: zz"),
            text.replace("recipient: ", "recipient: XYZ"),
            text.replace("recipient: ", "recipient: 00"),
            text.replace("set: ", "set: 0"),
            text.replace("-----END SABLE RECOVERY SHARE-----", ""),
            text.replace(
                "-----END SABLE RECOVERY SHARE-----",
                "-----END SABLE RECOVERY SHARE-----\nextra",
            ),
            text.replace("data: ", "data: Z"),
            text.replace("length: ", "unknown: x\nlength: "),
            text.replace("index: 1", "index: 1\nindex: 1"),
        ];
        for case in cases {
            assert!(parse_share(case.as_bytes()).is_err(), "accepted: {case}");
        }
        // First data byte (share index) must match the index field.
        let parsed = parse_share(text.as_bytes()).unwrap();
        let mut wrong_first = parsed.data.clone();
        wrong_first[0] ^= 1;
        let bad = text.replace(&hex::encode(&parsed.data), &hex::encode(&wrong_first));
        assert!(parse_share(bad.as_bytes()).is_err());
        // Too-large and non-UTF-8 files.
        assert!(parse_share(&vec![b'x'; SHARE_FILE_LIMIT + 1]).is_err());
        assert!(parse_share(&[0xff, 0xfe]).is_err());
        assert!(parse_share(b"").is_err());
    }
}
