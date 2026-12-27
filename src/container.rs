//! Sable konteyner biçimi: hibrit KEM ile sarılmış içerik anahtarı ve
//! AES-256-GCM ile parçalı akış şifrelemesi.
//!
//! ## Genel bakış
//!
//! Her dosya için rastgele 256 bitlik bir içerik anahtarı (CEK) üretilir.
//! CEK, alıcı başına taze bir hibrit KEM işlemiyle (X25519 + ML-KEM-768)
//! türetilen bir anahtar şifreleme anahtarı (KEK) ile sarılır. Dosya gövdesi
//! 64 KiB'lik parçalar hâlinde AES-256-GCM ile şifrelenir. Her parçanın
//! additional authenticated data (AAD) değeri tüm başlığı, parça sayacını ve
//! son-parça bayrağını içerir; böylece başlık değiştirilemez, parçalar
//! yeniden sıralanamaz, tekrarlanamaz veya dosya kesilemez.
//!
//! ## Biçim (sürüm 1 ve 2)
//!
//! Tüm çok baytlı tamsayılar küçük endian'dır.
//!
//! ```text
//! Başlık (sabit kısım, 39 bayt):
//!  0..4    sihir "SBLE"
//!  4..6    sürüm = 1 (imzasız) veya 2 (imzalı)
//!  6..8    suite = 1  (X25519 + ML-KEM-768 / HKDF-SHA-256 / AES-256-GCM)
//!  8..12   parça boyutu = 65536
//! 12..20   nonce öneki (8 rastgele bayt)
//! 20       ayrılmış = 0
//! 21..23   alıcı sayısı N (1..=1024)
//! 23..39   dosya kimliği (16 rastgele bayt)
//!
//! Alıcı girdisi (N adet, her biri 1196 bayt):
//!   0..16    alıcı kimliği (recipient_id)
//!  16..48   geçici X25519 açık anahtarı
//!  48..1136 ML-KEM-768 şifreli metni (1088 bayt)
//! 1136..1148 sarma nonce'u (12 bayt)
//! 1148..1196 sarılmış CEK + GCM etiketi (48 bayt)
//!
//! Gövde (parçalar):
//!  u32 ct_uzunluğu | u8 son_bayrağı (0/1) | şifreli metin + 16 bayt etiket
//! v2'de son parçadan sonra 5365 baytlık imza footer'ı:
//!  "SBSL" (4) | sürüm u16 | suite u16 | ed25519_pk (32) | ml_dsa_65_pk (1952)
//!  | ed25519_sig (64) | ml_dsa_65_sig (3309)
//! ```
//!
//! ## Anahtar türetme
//!
//! ```text
//! IKM  = ss_x25519 (32) || ss_mlkem (32) || eph_x25519_pub (32)
//!        || mlkem_ct (1088) || alıcı_x25519_pub (32) || alıcı_mlkem_ek (1184)
//! KEK  = HKDF-SHA-256(salt = file_id, IKM = IKM,
//!                     info = "sable/v1/hkdf..." (v1) veya "sable/v2/hkdf..." (v2))[0..32]
//! CEK  = rastgele 32 bayt; AES-256-GCM(KEK, wrap_nonce, aad = wrap_aad) ile sarılır
//! ```
//!
//! `wrap_aad = sabit_başlık || alıcı_kimliği || eph_x25519_pub || mlkem_ct || wrap_nonce`
//!
//! Parça `i` (0'dan başlayarak):
//! `nonce = nonce_prefix (8) || i (4, big-endian)`
//! `aad   = başlığın tamamı || "sable/v1/chunk" (v1) / "sable/v2/chunk" (v2) || i (4, big-endian) || son_bayrağı`
//!
//! v2 imza özeti: `SHA-512("sable/v2/signature" || header+frames || footer_prefix)`;
//! footer_prefix = footer'ın ilk 1992 baytı. 64 baytlık özet hem Ed25519 hem
//! ML-DSA-65 ile imzalanır ve ikisi de doğrulanır. Ayrıntı: docs/FORMAT.md.
//!
//! > **UYARI:** Bu biçim ve uygulama bağımsız denetimden geçmemiştir.

use std::collections::HashSet;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::sync::OnceLock;

use aes_gcm::aead::inout::InOutBuf;
use aes_gcm::aead::{Aead, AeadInOut, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce, Tag};
use hkdf::Hkdf;
use ml_kem::kem::Encapsulate;
use rand::CryptoRng;
use rayon::prelude::*;
use rayon::ThreadPool;
use sha2::{Digest, Sha256, Sha512};
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::Zeroize;

use crate::error::{Error, Result};
use crate::identity::{
    Identity, RecipientPublic, MLKEM768_CT_LEN, RECIPIENT_ID_LEN, X25519_PUBLIC_LEN,
};
use crate::mem::{LockedBuffer, LockedKey};
use crate::rng_bridge::Rng010;
use crate::signing::{
    Signatures, SignerPublic, SigningIdentity, ED25519_PUBLIC_KEY_LEN, ED25519_SIGNATURE_LEN,
    ML_DSA_65_PUBLIC_KEY_LEN, ML_DSA_65_SIGNATURE_LEN, SIGNING_DIGEST_LEN,
};

/// Konteyner sihirli baytları.
const MAGIC: &[u8; 4] = b"SBLE";
/// Bu uygulamanın ürettiği konteyner biçim sürümü.
pub const FORMAT_VERSION: u16 = 1;
/// v2: isteğe bağlı gönderen imzası (Ed25519 + ML-DSA-65) içeren konteyner.
pub const SIGNED_FORMAT_VERSION: u16 = 2;
/// Hibrit X25519 + ML-KEM-768, HKDF-SHA-256, AES-256-GCM suite kimliği.
pub const SUITE_HYBRID_X25519_MLKEM768_AES256GCM: u16 = 1;
/// Classical-only X25519 (converted from an SSH Ed25519 recipient), HKDF-SHA-256,
/// AES-256-GCM suite kimliği. **ML-KEM içermez; kuantum sonrası değildir.**
pub const SUITE_X25519_SSH_ED25519_AES256GCM: u16 = 2;
/// Şifreleme parçası düz metin boyutu (bayt).
pub const CHUNK_SIZE: u32 = 64 * 1024;
/// Bir konteynerde izin verilen en fazla alıcı sayısı.
pub const MAX_RECIPIENTS: usize = 1024;

const NONCE_PREFIX_LEN: usize = 8;
const FILE_ID_LEN: usize = 16;
const WRAP_NONCE_LEN: usize = 12;
const TAG_LEN: usize = 16;
const CEK_LEN: usize = 32;
const WRAPPED_CEK_LEN: usize = CEK_LEN + TAG_LEN;
const EPHEMERAL_PUBLIC_LEN: usize = X25519_PUBLIC_LEN;
const ENTRY_PREFIX_LEN: usize =
    RECIPIENT_ID_LEN + EPHEMERAL_PUBLIC_LEN + MLKEM768_CT_LEN + WRAP_NONCE_LEN;
const ENTRY_LEN: usize = ENTRY_PREFIX_LEN + WRAPPED_CEK_LEN; // 1196
const FIXED_HEADER_LEN: usize = 4 + 2 + 2 + 4 + NONCE_PREFIX_LEN + 1 + 2 + FILE_ID_LEN; // 39
const FIXED_HEADER_RECIPIENT_COUNT_OFFSET: usize = 21;

const HKDF_INFO_V1: &[u8] = b"sable/v1/hkdf-hybrid-kem-to-kek";
const HKDF_INFO_V2: &[u8] = b"sable/v2/hkdf-hybrid-kem-to-kek";
const HKDF_INFO_SSH_V1: &[u8] = b"sable/v1/hkdf-x25519-ssh-to-kek";
const HKDF_INFO_SSH_V2: &[u8] = b"sable/v2/hkdf-x25519-ssh-to-kek";
const CHUNK_AAD_DOMAIN_V1: &[u8] = b"sable/v1/chunk";
const CHUNK_AAD_DOMAIN_V2: &[u8] = b"sable/v2/chunk";
const SIGNATURE_DOMAIN: &[u8] = b"sable/v2/signature";

/// İmza footer sihri.
const FOOTER_MAGIC: &[u8; 4] = b"SBSL";
const FOOTER_VERSION: u16 = 1;
const SIGNATURE_SUITE_ED25519_MLDSA65: u16 = 1;
const FOOTER_HEADER_LEN: usize = 4 + 2 + 2 + ED25519_PUBLIC_KEY_LEN + ML_DSA_65_PUBLIC_KEY_LEN; // 1992

/// Starts the v2 signature transcript with the domain separator and the header.
fn new_signature_hasher(header_raw: &[u8]) -> Sha512 {
    let mut hasher = Sha512::new();
    hasher.update(SIGNATURE_DOMAIN);
    hasher.update(header_raw);
    hasher
}

/// İmza footer'ının toplam uzunluğu (imza dahil): 5365 bayt.
pub const SIGNATURE_FOOTER_LEN: usize =
    FOOTER_HEADER_LEN + ED25519_SIGNATURE_LEN + ML_DSA_65_SIGNATURE_LEN;

/// İnceleme çıktısında görünen alıcı özeti.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipientSummary {
    /// Alıcının 16 baytlık kimliğinin küçük hex gösterimi.
    pub recipient_id_hex: String,
}

/// Bir konteynerin parola gerektirmeyen görünür üst verileri.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeaderInfo {
    /// Biçim sürümü.
    pub version: u16,
    /// Suite kimliği.
    pub suite: u16,
    /// Parça boyutu (bayt).
    pub chunk_size: u32,
    /// Dosya kimliğinin küçük hex gösterimi.
    pub file_id_hex: String,
    /// Alıcı kimliklerinin özetleri.
    pub recipients: Vec<RecipientSummary>,
}

#[derive(Clone)]
struct RecipientEntry {
    recipient_id: [u8; RECIPIENT_ID_LEN],
    eph_x25519: [u8; EPHEMERAL_PUBLIC_LEN],
    mlkem_ct: [u8; MLKEM768_CT_LEN],
    wrap_nonce: [u8; WRAP_NONCE_LEN],
    wrapped_cek: [u8; WRAPPED_CEK_LEN],
}

impl RecipientEntry {
    fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(ENTRY_LEN);
        out.extend_from_slice(&self.recipient_id);
        out.extend_from_slice(&self.eph_x25519);
        out.extend_from_slice(&self.mlkem_ct);
        out.extend_from_slice(&self.wrap_nonce);
        out.extend_from_slice(&self.wrapped_cek);
        debug_assert_eq!(out.len(), ENTRY_LEN);
        out
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != ENTRY_LEN {
            return Err(Error::Format("alıcı girdisi uzunluğu geçersiz"));
        }
        let mut recipient_id = [0u8; RECIPIENT_ID_LEN];
        recipient_id.copy_from_slice(&bytes[..RECIPIENT_ID_LEN]);
        let mut eph_x25519 = [0u8; EPHEMERAL_PUBLIC_LEN];
        eph_x25519
            .copy_from_slice(&bytes[RECIPIENT_ID_LEN..RECIPIENT_ID_LEN + EPHEMERAL_PUBLIC_LEN]);
        let ct_start = RECIPIENT_ID_LEN + EPHEMERAL_PUBLIC_LEN;
        let mut mlkem_ct = [0u8; MLKEM768_CT_LEN];
        mlkem_ct.copy_from_slice(&bytes[ct_start..ct_start + MLKEM768_CT_LEN]);
        let nonce_start = ct_start + MLKEM768_CT_LEN;
        let mut wrap_nonce = [0u8; WRAP_NONCE_LEN];
        wrap_nonce.copy_from_slice(&bytes[nonce_start..nonce_start + WRAP_NONCE_LEN]);
        let wrapped_start = nonce_start + WRAP_NONCE_LEN;
        let mut wrapped_cek = [0u8; WRAPPED_CEK_LEN];
        wrapped_cek.copy_from_slice(&bytes[wrapped_start..wrapped_start + WRAPPED_CEK_LEN]);
        Ok(Self {
            recipient_id,
            eph_x25519,
            mlkem_ct,
            wrap_nonce,
            wrapped_cek,
        })
    }
}

struct Header {
    version: u16,
    suite: u16,
    chunk_size: u32,
    nonce_prefix: [u8; NONCE_PREFIX_LEN],
    file_id: [u8; FILE_ID_LEN],
    recipients: Vec<RecipientEntry>,
    /// Biçimlendirilmiş başlığın tamamı; AEAD AAD'lerinde kullanılır.
    raw: Vec<u8>,
}

impl Header {
    fn read_from<R: Read>(reader: &mut R) -> Result<Self> {
        let mut fixed = [0u8; FIXED_HEADER_LEN];
        if let Err(e) = reader.read_exact(&mut fixed) {
            return Err(match e.kind() {
                io::ErrorKind::UnexpectedEof => {
                    Error::Format("başlık eksik; dosya bir Sable konteyneri değil veya kesilmiş")
                }
                _ => Error::Io(e),
            });
        }
        if &fixed[..4] != MAGIC {
            return Err(Error::Format("konteyner sihri 'SBLE' değil"));
        }
        let version = u16::from_le_bytes([fixed[4], fixed[5]]);
        if version != FORMAT_VERSION && version != SIGNED_FORMAT_VERSION {
            return Err(Error::Unsupported("desteklenmeyen konteyner sürümü"));
        }
        let suite = u16::from_le_bytes([fixed[6], fixed[7]]);
        if suite != SUITE_HYBRID_X25519_MLKEM768_AES256GCM
            && suite != SUITE_X25519_SSH_ED25519_AES256GCM
        {
            return Err(Error::Unsupported("desteklenmeyen konteyner suite kimliği"));
        }
        let chunk_size = u32::from_le_bytes([fixed[8], fixed[9], fixed[10], fixed[11]]);
        if chunk_size != CHUNK_SIZE {
            return Err(Error::Unsupported("desteklenmeyen parça boyutu"));
        }
        if fixed[20] != 0 {
            return Err(Error::Format("ayrılmış başlık baytı sıfır değil"));
        }
        let recipient_count = u16::from_le_bytes([fixed[21], fixed[22]]) as usize;
        if recipient_count == 0 || recipient_count > MAX_RECIPIENTS {
            return Err(Error::Format("alıcı sayısı geçersiz"));
        }

        let mut nonce_prefix = [0u8; NONCE_PREFIX_LEN];
        nonce_prefix.copy_from_slice(&fixed[12..12 + NONCE_PREFIX_LEN]);
        let mut file_id = [0u8; FILE_ID_LEN];
        file_id.copy_from_slice(&fixed[23..23 + FILE_ID_LEN]);

        let entries_len = recipient_count
            .checked_mul(ENTRY_LEN)
            .ok_or(Error::Format("alıcı tablosu boyutu taşıyor"))?;
        let mut rest = vec![0u8; entries_len];
        if let Err(e) = reader.read_exact(&mut rest) {
            return Err(match e.kind() {
                io::ErrorKind::UnexpectedEof => {
                    Error::Format("alıcı girdileri eksik veya kesilmiş")
                }
                _ => Error::Io(e),
            });
        }
        let mut recipients = Vec::with_capacity(recipient_count);
        for i in 0..recipient_count {
            let start = i * ENTRY_LEN;
            recipients.push(RecipientEntry::decode(&rest[start..start + ENTRY_LEN])?);
        }

        let mut raw = Vec::with_capacity(FIXED_HEADER_LEN + entries_len);
        raw.extend_from_slice(&fixed);
        raw.extend_from_slice(&rest);

        Ok(Self {
            version,
            suite,
            chunk_size,
            nonce_prefix,
            file_id,
            recipients,
            raw,
        })
    }

    fn info(&self) -> HeaderInfo {
        HeaderInfo {
            version: self.version,
            suite: self.suite,
            chunk_size: self.chunk_size,
            file_id_hex: hex::encode(self.file_id),
            recipients: self
                .recipients
                .iter()
                .map(|r| RecipientSummary {
                    recipient_id_hex: hex::encode(r.recipient_id),
                })
                .collect(),
        }
    }
}

fn build_fixed_header(
    version: u16,
    suite: u16,
    nonce_prefix: &[u8; NONCE_PREFIX_LEN],
    file_id: &[u8; FILE_ID_LEN],
    recipient_count: usize,
) -> Result<Vec<u8>> {
    if recipient_count == 0 || recipient_count > MAX_RECIPIENTS {
        return Err(Error::Format("alıcı sayısı 1 ile 1024 arasında olmalı"));
    }
    let mut fixed = Vec::with_capacity(FIXED_HEADER_LEN);
    fixed.extend_from_slice(MAGIC);
    if version != FORMAT_VERSION && version != SIGNED_FORMAT_VERSION {
        return Err(Error::Unsupported("desteklenmeyen konteyner sürümü"));
    }
    if suite != SUITE_HYBRID_X25519_MLKEM768_AES256GCM
        && suite != SUITE_X25519_SSH_ED25519_AES256GCM
    {
        return Err(Error::Unsupported("desteklenmeyen konteyner suite kimliği"));
    }
    fixed.extend_from_slice(&version.to_le_bytes());
    fixed.extend_from_slice(&suite.to_le_bytes());
    fixed.extend_from_slice(&CHUNK_SIZE.to_le_bytes());
    fixed.extend_from_slice(nonce_prefix);
    fixed.push(0); // ayrılmış
    let count_u16 =
        u16::try_from(recipient_count).map_err(|_| Error::Format("alıcı sayısı taşıyor"))?;
    fixed.extend_from_slice(&count_u16.to_le_bytes());
    fixed.extend_from_slice(file_id);
    debug_assert_eq!(fixed.len(), FIXED_HEADER_LEN);
    debug_assert_eq!(
        FIXED_HEADER_LEN,
        FIXED_HEADER_RECIPIENT_COUNT_OFFSET + 2 + FILE_ID_LEN
    );
    Ok(fixed)
}

/// Bir alıcı için sarma işleminde kullanılan additional authenticated data.
fn wrap_aad(
    fixed: &[u8],
    recipient_id: &[u8; RECIPIENT_ID_LEN],
    eph_x25519: &[u8; EPHEMERAL_PUBLIC_LEN],
    mlkem_ct: &[u8; MLKEM768_CT_LEN],
    wrap_nonce: &[u8; WRAP_NONCE_LEN],
) -> Vec<u8> {
    let mut aad = Vec::with_capacity(fixed.len() + ENTRY_PREFIX_LEN);
    aad.extend_from_slice(fixed);
    aad.extend_from_slice(recipient_id);
    aad.extend_from_slice(eph_x25519);
    aad.extend_from_slice(mlkem_ct);
    aad.extend_from_slice(wrap_nonce);
    aad
}

/// Hibrit paylaşılan sırlardan KEK türetir. Ayrıntılar için modül
/// dokümantasyonuna bakın.
fn derive_kek(
    version: u16,
    file_id: &[u8; FILE_ID_LEN],
    shared_x25519: &[u8],
    shared_mlkem: &[u8],
    eph_x25519_pub: &[u8; EPHEMERAL_PUBLIC_LEN],
    mlkem_ct: &[u8; MLKEM768_CT_LEN],
    recipient: &RecipientPublic,
) -> Result<LockedKey> {
    let ikm_len = shared_x25519.len()
        + shared_mlkem.len()
        + EPHEMERAL_PUBLIC_LEN
        + MLKEM768_CT_LEN
        + X25519_PUBLIC_LEN
        + recipient.mlkem_ek.len();
    // IKM contains the hybrid shared secrets. Keep it in a page-aligned locked
    // buffer and clear it on Drop instead of an ordinary heap Vec.
    let mut ikm = LockedKey::zeroed(ikm_len);
    let mut offset = 0usize;
    for part in [
        shared_x25519,
        shared_mlkem,
        eph_x25519_pub.as_slice(),
        mlkem_ct.as_slice(),
        recipient.x25519.as_slice(),
        recipient.mlkem_ek.as_slice(),
    ] {
        ikm.as_mut_slice()[offset..offset + part.len()].copy_from_slice(part);
        offset += part.len();
    }
    debug_assert_eq!(offset, ikm_len);

    let hkdf = Hkdf::<Sha256>::new(Some(file_id), ikm.as_slice());
    let mut kek = LockedKey::zeroed(32);
    let info = if version == SIGNED_FORMAT_VERSION {
        HKDF_INFO_V2
    } else {
        HKDF_INFO_V1
    };
    hkdf.expand(info, &mut kek[..])
        .map_err(|_| Error::Crypto("HKDF anahtar türetme başarısız"))?;
    Ok(kek)
}

/// Derives the wrap KEK for the explicitly classical-only SSH suite. The IKM
/// contains only the X25519 shared secret, ephemeral public key and recipient
/// public key; there is no ML-KEM secret. Domain separation uses separate HKDF
/// info labels so the two suites can never cross-verify.
fn derive_kek_ssh(
    version: u16,
    file_id: &[u8; FILE_ID_LEN],
    shared_x25519: &[u8],
    eph_x25519_pub: &[u8; EPHEMERAL_PUBLIC_LEN],
    recipient_x25519: PublicKey,
) -> Result<LockedKey> {
    let ikm_len = shared_x25519.len() + EPHEMERAL_PUBLIC_LEN + X25519_PUBLIC_LEN;
    let mut ikm = LockedKey::zeroed(ikm_len);
    let mut offset = 0usize;
    for part in [
        shared_x25519,
        eph_x25519_pub.as_slice(),
        recipient_x25519.as_bytes().as_slice(),
    ] {
        ikm.as_mut_slice()[offset..offset + part.len()].copy_from_slice(part);
        offset += part.len();
    }
    debug_assert_eq!(offset, ikm_len);
    let hkdf = Hkdf::<Sha256>::new(Some(file_id), ikm.as_slice());
    let mut kek = LockedKey::zeroed(32);
    let info = if version == SIGNED_FORMAT_VERSION {
        HKDF_INFO_SSH_V2
    } else {
        HKDF_INFO_SSH_V1
    };
    hkdf.expand(info, &mut kek[..])
        .map_err(|_| Error::Crypto("HKDF anahtar türetme başarısız"))?;
    Ok(kek)
}

/// Tek bir alıcı için taze geçici X25519 anahtarı ve ML-KEM kapsüllemesi
/// kullanarak CEK'yi sarar.
fn wrap_cek_for_recipient<R: CryptoRng>(
    version: u16,
    suite: u16,
    recipient: &RecipientPublic,
    file_id: &[u8; FILE_ID_LEN],
    fixed: &[u8],
    cek: &[u8],
    rng: &mut R,
) -> Result<RecipientEntry> {
    let recipient_id = recipient.recipient_id();

    let mut eph_bytes = [0u8; 32];
    rng.fill_bytes(&mut eph_bytes);
    let ephemeral_secret = StaticSecret::from(eph_bytes);
    eph_bytes.zeroize();
    let eph_pub = PublicKey::from(&ephemeral_secret).to_bytes();

    let x_shared = ephemeral_secret.diffie_hellman(&recipient.x25519_public());
    if !x_shared.was_contributory() {
        return Err(Error::Key(
            "alıcının X25519 açık anahtarı düşük mertebeli; paylaşılan sır katkısız",
        ));
    }
    let mut shared_x_raw = x_shared.to_bytes();
    let mut shared_x = LockedKey::zeroed(32);
    shared_x.copy_from_slice(&shared_x_raw);
    shared_x_raw.zeroize();

    let (mlkem_ct, kek) = if suite == SUITE_X25519_SSH_ED25519_AES256GCM {
        // Explicitly classical-only SSH recipient: no ML-KEM encapsulation.
        let mlkem_ct = [0u8; MLKEM768_CT_LEN];
        let kek = derive_kek_ssh(
            version,
            file_id,
            shared_x.as_slice(),
            &eph_pub,
            recipient.x25519_public(),
        )?;
        (mlkem_ct, kek)
    } else {
        let encapsulation_key = recipient.mlkem_key()?;
        let (ct_array, mut shared_ml_array) =
            encapsulation_key.encapsulate_with_rng(&mut Rng010(rng));
        let mut mlkem_ct = [0u8; MLKEM768_CT_LEN];
        if ct_array.len() != MLKEM768_CT_LEN {
            return Err(Error::Crypto(
                "ML-KEM-768 şifreli metin uzunluğu beklenmedik",
            ));
        }
        mlkem_ct.copy_from_slice(ct_array.as_slice());

        let mut shared_ml = LockedKey::zeroed(32);
        if shared_ml_array.len() != 32 {
            return Err(Error::Crypto(
                "ML-KEM-768 paylaşılan sır uzunluğu beklenmedik",
            ));
        }
        shared_ml.copy_from_slice(shared_ml_array.as_slice());
        shared_ml_array.zeroize();

        let kek = derive_kek(
            version,
            file_id,
            shared_x.as_slice(),
            shared_ml.as_slice(),
            &eph_pub,
            &mlkem_ct,
            recipient,
        )?;
        (mlkem_ct, kek)
    };

    let mut wrap_nonce = [0u8; WRAP_NONCE_LEN];
    rng.fill_bytes(&mut wrap_nonce);

    let aad = wrap_aad(fixed, &recipient_id, &eph_pub, &mlkem_ct, &wrap_nonce);
    let cipher = Aes256Gcm::new_from_slice(&kek[..])
        .map_err(|_| Error::Crypto("CEK sarma anahtarı AES-256-GCM için geçersiz"))?;
    let wrapped = cipher
        .encrypt(
            &Nonce::from(wrap_nonce),
            Payload {
                msg: cek,
                aad: &aad,
            },
        )
        .map_err(|_| Error::Crypto("CEK sarılamadı"))?;
    if wrapped.len() != WRAPPED_CEK_LEN {
        return Err(Error::Crypto("sarılmış CEK uzunluğu beklenmedik"));
    }
    let mut wrapped_cek = [0u8; WRAPPED_CEK_LEN];
    wrapped_cek.copy_from_slice(&wrapped);

    Ok(RecipientEntry {
        recipient_id,
        eph_x25519: eph_pub,
        mlkem_ct,
        wrap_nonce,
        wrapped_cek,
    })
}

fn chunk_nonce(prefix: &[u8; NONCE_PREFIX_LEN], counter: u32) -> [u8; 12] {
    let mut nonce = [0u8; 12];
    nonce[..NONCE_PREFIX_LEN].copy_from_slice(prefix);
    nonce[NONCE_PREFIX_LEN..].copy_from_slice(&counter.to_be_bytes());
    nonce
}

fn fill_chunk_aad(
    version: u16,
    header_raw: &[u8],
    counter: u32,
    is_final: bool,
    aad: &mut Vec<u8>,
) {
    let domain = if version == SIGNED_FORMAT_VERSION {
        CHUNK_AAD_DOMAIN_V2
    } else {
        CHUNK_AAD_DOMAIN_V1
    };
    aad.clear();
    debug_assert!(aad.capacity() >= header_raw.len() + domain.len() + 5);
    aad.extend_from_slice(header_raw);
    aad.extend_from_slice(domain);
    aad.extend_from_slice(&counter.to_be_bytes());
    aad.push(u8::from(is_final));
}

/// Bounded worker pool for chunk processing. At most 8 workers and small stacks
/// keep the memory footprint within the existing 32 MiB Job Object / 96 MiB
/// RLIMIT_AS operational checks; the thread pool is created once per process.
fn chunk_pool() -> Option<&'static ThreadPool> {
    static POOL: OnceLock<Option<ThreadPool>> = OnceLock::new();
    POOL.get_or_init(|| {
        // `SABLE_THREADS` is an explicit operational cap (1 disables the pool).
        // Keep the default bounded: more than 8 chunk workers did not help and
        // increased memory/latency on the reference machine.
        let configured = std::env::var("SABLE_THREADS")
            .ok()
            .and_then(|value| value.parse::<usize>().ok());
        let threads = configured
            .unwrap_or_else(|| {
                std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(1)
            })
            .clamp(1, 32)
            .min(8);
        if threads <= 1 {
            return None;
        }
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .stack_size(256 * 1024)
            .build()
            .ok()
    })
    .as_ref()
}

/// Number of 64 KiB chunks processed per batch. One chunk per worker (clamped
/// to 4..=16) keeps about 512 KiB of plaintext in flight and amortizes scheduling.
fn chunk_batch_size(pool: Option<&ThreadPool>) -> usize {
    let threads = pool.map(|p| p.current_num_threads()).unwrap_or(1);
    let configured = std::env::var("SABLE_BATCH_CHUNKS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok());
    configured
        .unwrap_or_else(|| threads.clamp(4, 16))
        .clamp(1, 64)
}

#[derive(Clone, Copy)]
struct EncChunkMeta {
    n: usize,
    is_final: bool,
    counter: u32,
}

#[derive(Clone, Copy)]
struct DecChunkMeta {
    plaintext_len: usize,
    is_final: bool,
    counter: u32,
    tag: [u8; TAG_LEN],
}

/// İmza footer'ının imzalanan açık kısmı: sihir, sürüm, suite ve açık anahtarlar.
fn signature_footer_prefix(public: &SignerPublic) -> Vec<u8> {
    let public_bytes = public.to_bytes();
    let mut out = Vec::with_capacity(FOOTER_HEADER_LEN);
    out.extend_from_slice(FOOTER_MAGIC);
    out.extend_from_slice(&FOOTER_VERSION.to_le_bytes());
    out.extend_from_slice(&SIGNATURE_SUITE_ED25519_MLDSA65.to_le_bytes());
    out.extend_from_slice(&public_bytes);
    debug_assert_eq!(out.len(), FOOTER_HEADER_LEN);
    out
}

/// İmza footer'ını okur, yapısal alanları doğrular ve açık anahtar + imzaları
/// döndürür. Footer'ın imza değerleri burada doğrulanmaz; çağıran transcript
/// özetini hesaplayıp [`SignerPublic::verify_digest`] çağırmalıdır.
fn read_signature_footer<R: Read>(reader: &mut R) -> Result<(SignerPublic, Signatures, Vec<u8>)> {
    let mut buf = vec![0u8; SIGNATURE_FOOTER_LEN];
    if let Err(e) = reader.read_exact(&mut buf) {
        return Err(match e.kind() {
            io::ErrorKind::UnexpectedEof => {
                Error::Format("imza alanı eksik veya kesilmiş (v2 imzalı konteyner)")
            }
            _ => Error::Io(e),
        });
    }
    if &buf[..4] != FOOTER_MAGIC {
        return Err(Error::Format("imza footer sihri 'SBSL' değil"));
    }
    let version = u16::from_le_bytes([buf[4], buf[5]]);
    if version != FOOTER_VERSION {
        return Err(Error::Unsupported("desteklenmeyen imza footer sürümü"));
    }
    let suite = u16::from_le_bytes([buf[6], buf[7]]);
    if suite != SIGNATURE_SUITE_ED25519_MLDSA65 {
        return Err(Error::Unsupported("desteklenmeyen imza suite kimliği"));
    }
    let public =
        SignerPublic::from_bytes(&buf[8..8 + ED25519_PUBLIC_KEY_LEN + ML_DSA_65_PUBLIC_KEY_LEN])
            .map_err(|_| Error::Signature("imza footer'ındaki açık anahtar geçersiz"))?;

    let sig_start = FOOTER_HEADER_LEN;
    let ed_start = sig_start;
    let ml_start = ed_start + ED25519_SIGNATURE_LEN;
    let ed_sig: [u8; ED25519_SIGNATURE_LEN] = buf[ed_start..ml_start]
        .try_into()
        .map_err(|_| Error::Format("Ed25519 imza alanı eksik"))?;
    let ml_sig: [u8; ML_DSA_65_SIGNATURE_LEN] = buf[ml_start..SIGNATURE_FOOTER_LEN]
        .try_into()
        .map_err(|_| Error::Format("ML-DSA-65 imza alanı eksik"))?;
    let prefix = buf[..FOOTER_HEADER_LEN].to_vec();
    Ok((
        public,
        Signatures {
            ed25519: ed_sig,
            ml_dsa: ml_sig,
        },
        prefix,
    ))
}

/// Verilen kriptografik RNG'yi kullanarak akışı şifreler ve `output`'a yazar.
///
/// `recipients` boş olamaz; aynı alıcı kimliği birden fazla kez verilemez.
/// Bellek kullanımı parça boyutuyla (64 KiB) sınırlıdır. Çıktı ikili Sable
/// konteyneridir.
pub fn encrypt_with_rng<R: Read, W: Write, G: CryptoRng>(
    input: &mut R,
    output: &mut W,
    recipients: &[RecipientPublic],
    rng: &mut G,
) -> Result<()> {
    encrypt_inner(input, output, recipients, None, rng)
}

/// Verilen RNG ile **imzalı** (v2) konteyner üretir. Gönderen hem Ed25519 hem
/// ML-DSA-65 ile imzalar; alıcılar her iki imzayı da doğrulamak zorundadır.
pub fn encrypt_signed_with_rng<R: Read, W: Write, G: CryptoRng>(
    input: &mut R,
    output: &mut W,
    recipients: &[RecipientPublic],
    signer: &SigningIdentity,
    rng: &mut G,
) -> Result<()> {
    encrypt_inner(input, output, recipients, Some(signer), rng)
}

fn encrypt_inner<R: Read, W: Write, G: CryptoRng>(
    input: &mut R,
    output: &mut W,
    recipients: &[RecipientPublic],
    signer: Option<&SigningIdentity>,
    rng: &mut G,
) -> Result<()> {
    if recipients.is_empty() {
        return Err(Error::Key("en az bir alıcı açık anahtarı gerekli"));
    }
    if recipients.len() > MAX_RECIPIENTS {
        return Err(Error::Key("alıcı sayısı üst sınırı aşıyor"));
    }
    let mut seen_ids = HashSet::with_capacity(recipients.len());
    let ssh_classical = recipients[0].is_ssh_classical();
    for recipient in recipients {
        if recipient.is_ssh_classical() != ssh_classical {
            return Err(Error::Key(
                "Sable ve SSH alıcıları aynı konteynerde karıştırılamaz (suite farklı)",
            ));
        }
        if !seen_ids.insert(recipient.recipient_id()) {
            return Err(Error::Key("aynı alıcı birden fazla kez verilmiş"));
        }
    }

    let mut file_id = [0u8; FILE_ID_LEN];
    let mut nonce_prefix = [0u8; NONCE_PREFIX_LEN];
    let mut cek = LockedKey::zeroed(CEK_LEN);
    rng.fill_bytes(&mut file_id);
    rng.fill_bytes(&mut nonce_prefix);
    rng.fill_bytes(&mut cek[..]);

    let version = if signer.is_some() {
        SIGNED_FORMAT_VERSION
    } else {
        FORMAT_VERSION
    };
    let suite = if ssh_classical {
        SUITE_X25519_SSH_ED25519_AES256GCM
    } else {
        SUITE_HYBRID_X25519_MLKEM768_AES256GCM
    };
    let fixed = build_fixed_header(version, suite, &nonce_prefix, &file_id, recipients.len())?;

    let mut entries = Vec::with_capacity(recipients.len());
    for recipient in recipients {
        entries.push(wrap_cek_for_recipient(
            version,
            suite,
            recipient,
            &file_id,
            &fixed,
            cek.as_slice(),
            rng,
        )?);
    }

    let mut header_raw = Vec::with_capacity(FIXED_HEADER_LEN + entries.len() * ENTRY_LEN);
    header_raw.extend_from_slice(&fixed);
    for entry in &entries {
        header_raw.extend_from_slice(&entry.encode());
    }

    output.write_all(&header_raw)?;
    let mut sign_hasher = signer.map(|_| new_signature_hasher(&header_raw));

    let cipher = Aes256Gcm::new_from_slice(&cek[..])
        .map_err(|_| Error::Crypto("içerik anahtarı AES-256-GCM için geçersiz"))?;
    let chunk_len = CHUNK_SIZE as usize;
    let pool = chunk_pool();
    let batch_cap = chunk_batch_size(pool);
    // Each slot is a locked 64 KiB buffer. A small bounded batch keeps about
    // 1 MiB in flight while allowing independent AES-GCM calls to run in parallel.
    let mut buffers: Vec<LockedBuffer> = (0..batch_cap)
        .map(|_| LockedBuffer::zeroed(chunk_len))
        .collect();
    let mut metas: Vec<EncChunkMeta> = Vec::with_capacity(batch_cap);
    let mut out_buf: Vec<u8> = Vec::with_capacity(batch_cap * (chunk_len + 5 + TAG_LEN));
    let mut pending: Option<u8> = None;
    let mut counter: u32 = 0;
    let mut remaining_chunks = true;

    while remaining_chunks {
        metas.clear();
        let mut batch_has_final = false;
        for buf in buffers.iter_mut().take(batch_cap) {
            let mut n = 0usize;
            if let Some(byte) = pending.take() {
                buf[0] = byte;
                n = 1;
            }
            while n < chunk_len {
                let read = input.read(&mut buf[n..])?;
                if read == 0 {
                    break;
                }
                n += read;
            }

            let is_final = if n < chunk_len {
                true
            } else {
                let mut one = [0u8; 1];
                let read = input.read(&mut one)?;
                if read == 0 {
                    true
                } else {
                    pending = Some(one[0]);
                    false
                }
            };

            if !is_final && counter == u32::MAX {
                return Err(Error::Format("parça sayacı tükendi; dosya çok büyük"));
            }
            metas.push(EncChunkMeta {
                n,
                is_final,
                counter,
            });
            if is_final {
                batch_has_final = true;
                break;
            }
            counter = counter
                .checked_add(1)
                .ok_or(Error::Format("parça sayacı tükendi; dosya çok büyük"))?;
        }

        let batch_count = metas.len();
        let aad_cap =
            header_raw.len() + CHUNK_AAD_DOMAIN_V2.len().max(CHUNK_AAD_DOMAIN_V1.len()) + 5;
        let encrypt_chunk = |buf: &mut LockedBuffer,
                             meta: &EncChunkMeta,
                             aad: &mut Vec<u8>|
         -> Result<[u8; TAG_LEN]> {
            let nonce = chunk_nonce(&nonce_prefix, meta.counter);
            fill_chunk_aad(version, &header_raw, meta.counter, meta.is_final, aad);
            let tag = cipher
                .encrypt_inout_detached(
                    &Nonce::from(nonce),
                    aad,
                    InOutBuf::from(&mut buf[..meta.n]),
                )
                .map_err(|_| Error::Crypto("AES-256-GCM parça şifreleme başarısız"))?;
            let mut tag_bytes = [0u8; TAG_LEN];
            tag_bytes.copy_from_slice(tag.as_slice());
            Ok(tag_bytes)
        };
        let tags: Result<Vec<[u8; TAG_LEN]>> = match pool {
            Some(pool) => pool.install(|| {
                buffers[..batch_count]
                    .par_iter_mut()
                    .zip(metas.par_iter())
                    .map_init(
                        || Vec::with_capacity(aad_cap),
                        |aad, (buf, meta)| encrypt_chunk(buf, meta, aad),
                    )
                    .collect()
            }),
            None => {
                let mut aad = Vec::with_capacity(aad_cap);
                buffers[..batch_count]
                    .iter_mut()
                    .zip(metas.iter())
                    .map(|(buf, meta)| encrypt_chunk(buf, meta, &mut aad))
                    .collect()
            }
        };
        let tags = tags?;
        out_buf.clear();
        for ((meta, tag), buf) in metas
            .iter()
            .zip(tags.iter())
            .zip(buffers[..batch_count].iter_mut())
        {
            let ct_len = u32::try_from(meta.n + TAG_LEN)
                .map_err(|_| Error::Crypto("parça şifreli metni u32 sınırını aşıyor"))?;
            let mut frame = [0u8; 5];
            frame[..4].copy_from_slice(&ct_len.to_le_bytes());
            frame[4] = u8::from(meta.is_final);
            out_buf.extend_from_slice(&frame);
            out_buf.extend_from_slice(&buf[..meta.n]);
            out_buf.extend_from_slice(tag);
            if let Some(hasher) = sign_hasher.as_mut() {
                hasher.update(frame);
                hasher.update(&buf[..meta.n]);
                hasher.update(tag);
            }
        }
        output.write_all(&out_buf)?;
        if batch_has_final {
            remaining_chunks = false;
        }
    }

    if let Some(signer) = signer {
        let public = signer.public();
        let footer_prefix = signature_footer_prefix(&public);
        let mut hasher = sign_hasher.take().expect("imzalı modda hash vardır");
        hasher.update(&footer_prefix);
        let digest: [u8; SIGNING_DIGEST_LEN] = hasher.finalize().into();
        let signatures = signer.sign_digest_with_rng(&digest, rng)?;

        let mut footer = Vec::with_capacity(SIGNATURE_FOOTER_LEN);
        footer.extend_from_slice(&footer_prefix);
        footer.extend_from_slice(&signatures.ed25519);
        footer.extend_from_slice(&signatures.ml_dsa);
        debug_assert_eq!(footer.len(), SIGNATURE_FOOTER_LEN);
        output.write_all(&footer)?;
    }
    Ok(())
}

/// İşletim sisteminin CSPRNG'sini kullanarak akışı şifreler.
pub fn encrypt<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    recipients: &[RecipientPublic],
) -> Result<()> {
    let mut rng = crate::rng_bridge::os_rng();
    encrypt_with_rng(input, output, recipients, &mut rng)
}

/// İşletim sisteminin CSPRNG'sini kullanarak **imzalı** (v2) konteyner üretir.
pub fn encrypt_signed<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    recipients: &[RecipientPublic],
    signer: &SigningIdentity,
) -> Result<()> {
    let mut rng = crate::rng_bridge::os_rng();
    encrypt_signed_with_rng(input, output, recipients, signer, &mut rng)
}

/// `identity` ile eşleşen ilk alıcı girdisini açmayı dener.
/// Başarısızlık `Ok(None)` döner; böylece hangi alanın başarısız olduğu
/// dışarıya sızdırılmaz.
fn try_unwrap_cek(
    header: &Header,
    entry: &RecipientEntry,
    identity: &Identity,
    recipient_public: &RecipientPublic,
) -> Result<Option<LockedKey>> {
    if header.suite != SUITE_HYBRID_X25519_MLKEM768_AES256GCM {
        return Ok(None);
    }
    if entry.recipient_id != recipient_public.recipient_id() {
        return Ok(None);
    }

    let ephemeral_public = PublicKey::from(entry.eph_x25519);
    let x_shared = identity.x25519_secret().diffie_hellman(&ephemeral_public);
    if !x_shared.was_contributory() {
        return Ok(None);
    }
    let mut shared_x_raw = x_shared.to_bytes();
    let mut shared_x = LockedKey::zeroed(32);
    shared_x.copy_from_slice(&shared_x_raw);
    shared_x_raw.zeroize();
    let shared_ml_source = identity.decapsulate(&entry.mlkem_ct)?;
    let mut shared_ml = LockedKey::zeroed(32);
    shared_ml.copy_from_slice(shared_ml_source.as_slice());
    let fixed = &header.raw[..FIXED_HEADER_LEN];
    let kek = derive_kek(
        header.version,
        &header.file_id,
        shared_x.as_slice(),
        shared_ml.as_slice(),
        &entry.eph_x25519,
        &entry.mlkem_ct,
        recipient_public,
    )?;
    let aad = wrap_aad(
        fixed,
        &entry.recipient_id,
        &entry.eph_x25519,
        &entry.mlkem_ct,
        &entry.wrap_nonce,
    );
    let cipher = Aes256Gcm::new_from_slice(&kek[..])
        .map_err(|_| Error::Crypto("KEK AES-256-GCM için geçersiz"))?;
    let opened = cipher.decrypt(
        &Nonce::from(entry.wrap_nonce),
        Payload {
            msg: &entry.wrapped_cek,
            aad: &aad,
        },
    );
    match opened {
        Ok(mut plaintext) => {
            if plaintext.len() != CEK_LEN {
                plaintext.zeroize();
                return Ok(None);
            }
            let mut cek = LockedKey::zeroed(CEK_LEN);
            cek.copy_from_slice(&plaintext);
            plaintext.zeroize();
            Ok(Some(cek))
        }
        Err(_) => Ok(None),
    }
}

/// Classical-only SSH recipient unwrap (suite 2): X25519 ECDH only, no ML-KEM.
fn try_unwrap_cek_ssh(
    header: &Header,
    entry: &RecipientEntry,
    ssh: &crate::ssh::SshKey,
    recipient_public: &RecipientPublic,
) -> Result<Option<LockedKey>> {
    if header.suite != SUITE_X25519_SSH_ED25519_AES256GCM {
        return Ok(None);
    }
    if entry.recipient_id != recipient_public.recipient_id() {
        return Ok(None);
    }
    let ephemeral_public = PublicKey::from(entry.eph_x25519);
    let x_shared = ssh.secret().diffie_hellman(&ephemeral_public);
    if !x_shared.was_contributory() {
        return Ok(None);
    }
    let mut shared_x_raw = x_shared.to_bytes();
    let mut shared_x = LockedKey::zeroed(32);
    shared_x.copy_from_slice(&shared_x_raw);
    shared_x_raw.zeroize();
    let fixed = &header.raw[..FIXED_HEADER_LEN];
    let kek = derive_kek_ssh(
        header.version,
        &header.file_id,
        shared_x.as_slice(),
        &entry.eph_x25519,
        recipient_public.x25519_public(),
    )?;
    let aad = wrap_aad(
        fixed,
        &entry.recipient_id,
        &entry.eph_x25519,
        &entry.mlkem_ct,
        &entry.wrap_nonce,
    );
    let cipher = Aes256Gcm::new_from_slice(&kek[..])
        .map_err(|_| Error::Crypto("KEK AES-256-GCM için geçersiz"))?;
    let opened = cipher.decrypt(
        &Nonce::from(entry.wrap_nonce),
        Payload {
            msg: &entry.wrapped_cek,
            aad: &aad,
        },
    );
    match opened {
        Ok(mut plaintext) => {
            if plaintext.len() != CEK_LEN {
                plaintext.zeroize();
                return Ok(None);
            }
            let mut cek = LockedKey::zeroed(CEK_LEN);
            cek.copy_from_slice(&plaintext);
            plaintext.zeroize();
            Ok(Some(cek))
        }
        Err(_) => Ok(None),
    }
}

/// Bir konteynerin çözüm sonucu hakkında üst bilgi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecryptionInfo {
    /// Konteyner biçim sürümü (1 = imzasız, 2 = imzalı).
    pub format_version: u16,
    /// v2 imzalı konteynerde doğrulanmış gönderen imza açık anahtarı.
    /// v1 (imzasız) konteynerde `None`.
    pub signer: Option<SignerPublic>,
}

/// Sable konteynerini akış hâlinde çözer ve doğrulanan düz metin parçalarını
/// `output`'a yazar. v2 imzalı konteynerlerde iki imza da (Ed25519 + ML-DSA-65)
/// doğrulanmadan fonksiyon `Ok` dönmez.
///
/// # Akış ve kısmi çıktı uyarısı
///
/// Her parça yazılmadan önce tek tek kimlik doğrulanır. Ancak sonraki bir
/// parça başarısız olursa önceki parçalar `output`'a çoktan yazılmış olur.
/// Bu yüzden çağıranlar çıktıyı geçici bir dosyaya/tampona yazmalı ve yalnızca
/// bu fonksiyon `Ok(())` döndüğünde kalıcı hâle getirmelidir. CLI bu davranışı
/// uygular.
///
/// Kimlik doğrulama hataları [`Error::Authentication`] ile, biçim hataları
/// [`Error::Format`] ile, geçersiz gönderen imzası [`Error::Signature`] ile döner.
pub fn decrypt<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    identity: &Identity,
) -> Result<()> {
    let _ = decrypt_with_info(input, output, identity)?;
    Ok(())
}

/// [`decrypt`] gibi çalışır ve ek olarak biçim sürümü ile (varsa) doğrulanmış
/// gönderen imza açık anahtarını döndürür.
pub fn decrypt_with_info<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    identity: &Identity,
) -> Result<DecryptionInfo> {
    let header = Header::read_from(input)?;
    let recipient_public = identity.recipient_public();

    let mut cek: Option<LockedKey> = None;
    for entry in &header.recipients {
        if let Some(opened) = try_unwrap_cek(&header, entry, identity, &recipient_public)? {
            cek = Some(opened);
            break;
        }
    }
    let cek = cek.ok_or(Error::Authentication)?;
    decrypt_after_cek(header, cek, input, output)
}

/// Classical-only SSH recipient decryption (suite 2). The recipient's Ed25519
/// SSH key is converted to X25519; there is no ML-KEM protection. Sender
/// signatures, if present (v2), are the normal hybrid Ed25519 + ML-DSA-65.
pub fn decrypt_ssh_with_info<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    ssh: &crate::ssh::SshKey,
) -> Result<DecryptionInfo> {
    let header = Header::read_from(input)?;
    let recipient_public = ssh.recipient().clone();
    let mut cek: Option<LockedKey> = None;
    for entry in &header.recipients {
        if let Some(opened) = try_unwrap_cek_ssh(&header, entry, ssh, &recipient_public)? {
            cek = Some(opened);
            break;
        }
    }
    let cek = cek.ok_or(Error::Authentication)?;
    decrypt_after_cek(header, cek, input, output)
}

fn decrypt_after_cek<R: Read, W: Write>(
    header: Header,
    cek: LockedKey,
    input: &mut R,
    output: &mut W,
) -> Result<DecryptionInfo> {
    let cipher = Aes256Gcm::new_from_slice(&cek[..])
        .map_err(|_| Error::Crypto("içerik anahtarı AES-256-GCM için geçersiz"))?;
    let max_ct_len = CHUNK_SIZE as usize + TAG_LEN;
    let pool = chunk_pool();
    let batch_cap = chunk_batch_size(pool);
    // Reuse a bounded set of locked buffers across batches; each chunk is
    // authenticated in parallel and only written after its tag verifies.
    let mut buffers: Vec<LockedBuffer> = (0..batch_cap)
        .map(|_| LockedBuffer::zeroed(CHUNK_SIZE as usize))
        .collect();
    let mut metas: Vec<DecChunkMeta> = Vec::with_capacity(batch_cap);
    let mut counter: u32 = 0;
    let mut signer: Option<SignerPublic> = None;
    let mut sign_hasher = if header.version == SIGNED_FORMAT_VERSION {
        Some(new_signature_hasher(&header.raw))
    } else {
        None
    };
    let mut done = false;

    while !done {
        metas.clear();
        for buf in buffers.iter_mut().take(batch_cap) {
            let mut frame = [0u8; 5];
            if let Err(e) = input.read_exact(&mut frame) {
                return Err(match e.kind() {
                    io::ErrorKind::UnexpectedEof => {
                        Error::Format("şifreli gövde beklenmedik şekilde kesilmiş")
                    }
                    _ => Error::Io(e),
                });
            }
            let ct_len = u32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]) as usize;
            let final_flag = frame[4];
            if final_flag > 1 {
                return Err(Error::Format("parça son-parça bayrağı geçersiz"));
            }
            let is_final = final_flag == 1;
            if ct_len < TAG_LEN || ct_len > max_ct_len {
                return Err(Error::Format("parça şifreli metin uzunluğu geçersiz"));
            }
            let plaintext_len = ct_len - TAG_LEN;
            if !is_final && plaintext_len != CHUNK_SIZE as usize {
                return Err(Error::Format("son olmayan parça tam parça boyutunda değil"));
            }

            let message = &mut buf.as_mut_slice()[..plaintext_len];
            if let Err(e) = input.read_exact(message) {
                return Err(match e.kind() {
                    io::ErrorKind::UnexpectedEof => {
                        Error::Format("şifreli parça beklenmedik şekilde kesilmiş")
                    }
                    _ => Error::Io(e),
                });
            }
            let mut tag_storage = [0u8; TAG_LEN];
            if let Err(e) = input.read_exact(&mut tag_storage) {
                return Err(match e.kind() {
                    io::ErrorKind::UnexpectedEof => {
                        Error::Format("şifreli parça beklenmedik şekilde kesilmiş")
                    }
                    _ => Error::Io(e),
                });
            }
            if let Some(hasher) = sign_hasher.as_mut() {
                hasher.update(frame);
                hasher.update(&message[..]);
                hasher.update(tag_storage);
            }
            metas.push(DecChunkMeta {
                plaintext_len,
                is_final,
                counter,
                tag: tag_storage,
            });
            if is_final {
                done = true;
                break;
            }
            counter = counter
                .checked_add(1)
                .ok_or(Error::Format("parça sayacı tükendi; dosya çok büyük"))?;
        }

        let batch_count = metas.len();
        // The final chunk is authenticated sequentially after the earlier
        // chunks in the batch have been written. This preserves the documented
        // partial-output behaviour (a tampered final chunk leaves prior chunks
        // written; the CLI still discards its temporary output on error).
        let has_final = metas.last().is_some_and(|m| m.is_final);
        let parallel_count = if has_final {
            batch_count - 1
        } else {
            batch_count
        };
        let aad_cap =
            header.raw.len() + CHUNK_AAD_DOMAIN_V2.len().max(CHUNK_AAD_DOMAIN_V1.len()) + 5;
        let decrypt_chunk =
            |buf: &mut LockedBuffer, meta: &DecChunkMeta, aad: &mut Vec<u8>| -> Result<()> {
                let nonce = chunk_nonce(&header.nonce_prefix, meta.counter);
                fill_chunk_aad(
                    header.version,
                    &header.raw,
                    meta.counter,
                    meta.is_final,
                    aad,
                );
                let tag = Tag::from(meta.tag);
                cipher
                    .decrypt_inout_detached(
                        &Nonce::from(nonce),
                        aad,
                        InOutBuf::from(&mut buf[..meta.plaintext_len]),
                        &tag,
                    )
                    .map_err(|_| Error::Authentication)?;
                Ok(())
            };
        match pool {
            Some(pool) => {
                pool.install(|| -> Result<()> {
                    buffers[..parallel_count]
                        .par_iter_mut()
                        .zip(metas[..parallel_count].par_iter())
                        .map_init(
                            || Vec::with_capacity(aad_cap),
                            |aad, (buf, meta)| decrypt_chunk(buf, meta, aad),
                        )
                        .collect::<Result<Vec<()>>>()?;
                    Ok(())
                })?;
            }
            None => {
                let mut aad = Vec::with_capacity(aad_cap);
                for (buf, meta) in buffers[..parallel_count]
                    .iter_mut()
                    .zip(metas[..parallel_count].iter())
                {
                    decrypt_chunk(buf, meta, &mut aad)?;
                }
            }
        }
        for (meta, buf) in metas
            .iter()
            .take(parallel_count)
            .zip(buffers[..parallel_count].iter_mut())
        {
            output.write_all(&buf[..meta.plaintext_len])?;
        }
        if has_final {
            let meta = &metas[batch_count - 1];
            let buf = &mut buffers[batch_count - 1];
            let mut aad = Vec::with_capacity(aad_cap);
            decrypt_chunk(buf, meta, &mut aad)?;
            output.write_all(&buf[..meta.plaintext_len])?;
        }
    }

    if header.version == SIGNED_FORMAT_VERSION {
        let (public, signatures, footer_prefix) = read_signature_footer(input)?;
        let mut hasher = sign_hasher.take().expect("v2 için hash vardır");
        hasher.update(&footer_prefix);
        let digest: [u8; SIGNING_DIGEST_LEN] = hasher.finalize().into();
        public.verify_digest(&digest, &signatures.ed25519, &signatures.ml_dsa)?;
        signer = Some(public);
    }
    let mut extra = [0u8; 1];
    let read = input.read(&mut extra)?;
    if read != 0 {
        return Err(Error::Format("son parçadan sonra fazladan veri var"));
    }
    Ok(DecryptionInfo {
        format_version: header.version,
        signer,
    })
}

/// İmza doğrulanmadan düz metin yayınlanmayan, seekable akış çözme.
///
/// [`decrypt_with_info`]'nun kısmi çıktı uyarısı burada da geçerlidir: her
/// parça yazılmadan önce tek tek kimlik doğrulansa da, sonraki bir parça
/// başarısız olursa öncekiler `output`'a çoktan yazılmış olur. Çağıranlar
/// çıktıyı geçici bir tampona/dosyaya yazmalı ve yalnızca `Ok(..)` döndüğünde
/// kalıcı hâle getirmelidir.
///
/// Buna ek olarak, `Read + Seek` özellikli girdide bu fonksiyon şu garantiyi
/// verir:
///
/// * v2 (imzalı) konteynerlerde önce [`verify_signature`] ile tüm imza ve
///   kapsam doğrulanır; bu aşamada `output`'a hiçbir bayt yazılmaz. İmza
///   geçersizse hiç düz metin yayınlanmadan [`Error::Signature`] döner
///   ("önce imza, sonra düz metin"). Doğrulama başarılıysa akış başa sarılıp
///   [`decrypt_with_info`] çalıştırılır.
/// * v1 (imzasız) konteynerlerde doğrudan [`decrypt_with_info`] çalışır;
///   imza doğrulaması olmadığından kısmi çıktı uyarısı aynen geçerlidir.
///
/// `Seek` gerektirdiği için boru (pipe) gibi seek edilemeyen akışlarda
/// kullanılamaz; böyle akışlar için [`decrypt_with_info`] kullanın.
pub fn decrypt_checked<R: Read + Seek, W: Write>(
    input: &mut R,
    output: &mut W,
    identity: &Identity,
) -> Result<DecryptionInfo> {
    input.seek(SeekFrom::Start(4)).map_err(Error::Io)?;
    let mut version_bytes = [0u8; 2];
    if let Err(e) = input.read_exact(&mut version_bytes) {
        return Err(match e.kind() {
            io::ErrorKind::UnexpectedEof => {
                Error::Format("başlık eksik; dosya bir Sable konteyneri değil veya kesilmiş")
            }
            _ => Error::Io(e),
        });
    }
    let version = u16::from_le_bytes(version_bytes);
    input.seek(SeekFrom::Start(0)).map_err(Error::Io)?;

    if version == SIGNED_FORMAT_VERSION {
        // Önce imza doğrulanır: çıktıya hiçbir bayt yazılmadan tüm imza ve
        // kapsam kontrol edilir; başarısızlıkta düz metin yayınlanmaz (B-007).
        verify_signature(input)?;
        input.seek(SeekFrom::Start(0)).map_err(Error::Io)?;
    }
    decrypt_with_info(input, output, identity)
}

/// Bir v2 konteynerin gönderen imzasını şifre çözmeden ve parola olmadan doğrular.
///
/// Başlık ve parça çerçevelerinin yapısını, zorunlu imza footer'ını, Ed25519 ve
/// ML-DSA-65 imzalarını doğrular; imzalayan açık anahtarını döndürür. Bu anahtarın
/// kimin olduğunu kanıtlamaz: parmak izini güvenilir bir kanaldan doğrulayın veya
/// anahtarı `--from` ile sabitleyin. v1 imzasız konteynerler için
/// [`Error::Signature`] döner.
pub fn verify_signature<R: Read>(input: &mut R) -> Result<SignerPublic> {
    let header = Header::read_from(input)?;
    if header.version != SIGNED_FORMAT_VERSION {
        return Err(Error::Signature(
            "v1 imzasız konteynerde doğrulanacak imza yok",
        ));
    }

    let max_ct_len = CHUNK_SIZE as usize + TAG_LEN;
    let mut ciphertext = vec![0u8; max_ct_len];
    let mut counter: u32 = 0;
    let mut hasher = new_signature_hasher(&header.raw);

    loop {
        let mut frame = [0u8; 5];
        if let Err(e) = input.read_exact(&mut frame) {
            return Err(match e.kind() {
                io::ErrorKind::UnexpectedEof => {
                    Error::Format("şifreli gövde beklenmedik şekilde kesilmiş")
                }
                _ => Error::Io(e),
            });
        }
        let ct_len = u32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]) as usize;
        let final_flag = frame[4];
        if final_flag > 1 {
            return Err(Error::Format("parça son-parça bayrağı geçersiz"));
        }
        let is_final = final_flag == 1;
        if ct_len < TAG_LEN || ct_len > max_ct_len {
            return Err(Error::Format("parça şifreli metin uzunluğu geçersiz"));
        }
        let plaintext_len = ct_len - TAG_LEN;
        if !is_final && plaintext_len != CHUNK_SIZE as usize {
            return Err(Error::Format("son olmayan parça tam parça boyutunda değil"));
        }

        let current = &mut ciphertext[..ct_len];
        if let Err(e) = input.read_exact(current) {
            return Err(match e.kind() {
                io::ErrorKind::UnexpectedEof => {
                    Error::Format("şifreli parça beklenmedik şekilde kesilmiş")
                }
                _ => Error::Io(e),
            });
        }
        hasher.update(frame);
        hasher.update(current);

        if is_final {
            let (public, signatures, footer_prefix) = read_signature_footer(input)?;
            hasher.update(&footer_prefix);
            let digest: [u8; SIGNING_DIGEST_LEN] = hasher.finalize().into();
            public.verify_digest(&digest, &signatures.ed25519, &signatures.ml_dsa)?;
            let mut extra = [0u8; 1];
            if input.read(&mut extra)? != 0 {
                return Err(Error::Format("son parçadan sonra fazladan veri var"));
            }
            return Ok(public);
        }
        counter = counter
            .checked_add(1)
            .ok_or(Error::Format("parça sayacı tükendi; dosya çok büyük"))?;
    }
}

/// Yalnızca başlığı okuyarak bir konteyner hakkında parola gerektirmeyen bilgi
/// döndürür. Girdi akışının konumu başlıktan hemen sonra kalır.
pub fn inspect<R: Read>(reader: &mut R) -> Result<HeaderInfo> {
    let header = Header::read_from(reader)?;
    Ok(header.info())
}

const _: () = {
    assert!(ENTRY_LEN == 1196);
    assert!(FIXED_HEADER_LEN == 39);
    assert!(WRAPPED_CEK_LEN == 48);
};
