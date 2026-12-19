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
//! ## Biçim (sürüm 1)
//!
//! Tüm çok baytlı tamsayılar küçük endian'dır.
//!
//! ```text
//! Başlık (sabit kısım, 39 bayt):
//!  0..4    sihir "SBLE"
//!  4..6    sürüm = 1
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
//! ```
//!
//! ## Anahtar türetme
//!
//! ```text
//! IKM  = ss_x25519 (32) || ss_mlkem (32) || eph_x25519_pub (32)
//!        || mlkem_ct (1088) || alıcı_x25519_pub (32) || alıcı_mlkem_ek (1184)
//! KEK  = HKDF-SHA-256(salt = file_id, IKM = IKM,
//!                     info = "sable/v1/hkdf-hybrid-kem-to-kek")[0..32]
//! CEK  = rastgele 32 bayt; AES-256-GCM(KEK, wrap_nonce, aad = wrap_aad) ile sarılır
//! ```
//!
//! `wrap_aad = sabit_başlık || alıcı_kimliği || eph_x25519_pub || mlkem_ct || wrap_nonce`
//!
//! Parça `i` (0'dan başlayarak):
//! `nonce = nonce_prefix (8) || i (4, big-endian)`
//! `aad   = başlığın tamamı || "sable/v1/chunk" || i (4, big-endian) || son_bayrağı`
//!
//! > **UYARI:** Bu biçim ve uygulama bağımsız denetimden geçmemiştir.

use std::collections::HashSet;
use std::io::{self, Read, Write};

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use ml_kem::kem::Encapsulate;
use rand::rngs::OsRng;
use rand::{CryptoRng, RngCore};
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::{Zeroize, Zeroizing};

use crate::error::{Error, Result};
use crate::identity::{
    Identity, RecipientPublic, MLKEM768_CT_LEN, RECIPIENT_ID_LEN, X25519_PUBLIC_LEN,
};

/// Konteyner sihirli baytları.
const MAGIC: &[u8; 4] = b"SBLE";
/// Bu uygulamanın ürettiği konteyner biçim sürümü.
pub const FORMAT_VERSION: u16 = 1;
/// Hibrit X25519 + ML-KEM-768, HKDF-SHA-256, AES-256-GCM suite kimliği.
pub const SUITE_HYBRID_X25519_MLKEM768_AES256GCM: u16 = 1;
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

const HKDF_INFO: &[u8] = b"sable/v1/hkdf-hybrid-kem-to-kek";
const CHUNK_AAD_DOMAIN: &[u8] = b"sable/v1/chunk";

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
        if version != FORMAT_VERSION {
            return Err(Error::Unsupported("desteklenmeyen konteyner sürümü"));
        }
        let suite = u16::from_le_bytes([fixed[6], fixed[7]]);
        if suite != SUITE_HYBRID_X25519_MLKEM768_AES256GCM {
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
    nonce_prefix: &[u8; NONCE_PREFIX_LEN],
    file_id: &[u8; FILE_ID_LEN],
    recipient_count: usize,
) -> Result<Vec<u8>> {
    if recipient_count == 0 || recipient_count > MAX_RECIPIENTS {
        return Err(Error::Format("alıcı sayısı 1 ile 1024 arasında olmalı"));
    }
    let mut fixed = Vec::with_capacity(FIXED_HEADER_LEN);
    fixed.extend_from_slice(MAGIC);
    fixed.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    fixed.extend_from_slice(&SUITE_HYBRID_X25519_MLKEM768_AES256GCM.to_le_bytes());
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
    file_id: &[u8; FILE_ID_LEN],
    shared_x25519: &[u8; 32],
    shared_mlkem: &[u8; 32],
    eph_x25519_pub: &[u8; EPHEMERAL_PUBLIC_LEN],
    mlkem_ct: &[u8; MLKEM768_CT_LEN],
    recipient: &RecipientPublic,
) -> Result<Zeroizing<[u8; 32]>> {
    let mut ikm = Zeroizing::new(Vec::with_capacity(
        shared_x25519.len()
            + shared_mlkem.len()
            + EPHEMERAL_PUBLIC_LEN
            + MLKEM768_CT_LEN
            + X25519_PUBLIC_LEN
            + recipient.mlkem_ek.len(),
    ));
    ikm.extend_from_slice(shared_x25519);
    ikm.extend_from_slice(shared_mlkem);
    ikm.extend_from_slice(eph_x25519_pub);
    ikm.extend_from_slice(mlkem_ct);
    ikm.extend_from_slice(&recipient.x25519);
    ikm.extend_from_slice(&recipient.mlkem_ek);

    let hkdf = Hkdf::<Sha256>::new(Some(file_id), ikm.as_slice());
    let mut kek = Zeroizing::new([0u8; 32]);
    hkdf.expand(HKDF_INFO, &mut kek[..])
        .map_err(|_| Error::Crypto("HKDF anahtar türetme başarısız"))?;
    Ok(kek)
}

/// Tek bir alıcı için taze geçici X25519 anahtarı ve ML-KEM kapsüllemesi
/// kullanarak CEK'yi sarar.
fn wrap_cek_for_recipient<R: RngCore + CryptoRng>(
    recipient: &RecipientPublic,
    file_id: &[u8; FILE_ID_LEN],
    fixed: &[u8],
    cek: &[u8; CEK_LEN],
    rng: &mut R,
) -> Result<RecipientEntry> {
    let recipient_id = recipient.recipient_id();

    let ephemeral_secret = StaticSecret::random_from_rng(&mut *rng);
    let eph_pub = PublicKey::from(&ephemeral_secret).to_bytes();

    let x_shared = ephemeral_secret.diffie_hellman(&recipient.x25519_public());
    if !x_shared.was_contributory() {
        return Err(Error::Key(
            "alıcının X25519 açık anahtarı düşük mertebeli; paylaşılan sır katkısız",
        ));
    }
    let shared_x = Zeroizing::new(x_shared.to_bytes());

    let encapsulation_key = recipient.mlkem_key()?;
    let (ct_array, mut shared_ml_array) = encapsulation_key
        .encapsulate(&mut *rng)
        .map_err(|_| Error::Crypto("ML-KEM-768 kapsülleme başarısız"))?;
    let mut mlkem_ct = [0u8; MLKEM768_CT_LEN];
    if ct_array.len() != MLKEM768_CT_LEN {
        return Err(Error::Crypto(
            "ML-KEM-768 şifreli metin uzunluğu beklenmedik",
        ));
    }
    mlkem_ct.copy_from_slice(ct_array.as_slice());

    let mut shared_ml = Zeroizing::new([0u8; 32]);
    if shared_ml_array.len() != 32 {
        return Err(Error::Crypto(
            "ML-KEM-768 paylaşılan sır uzunluğu beklenmedik",
        ));
    }
    shared_ml.copy_from_slice(shared_ml_array.as_slice());
    shared_ml_array.zeroize();

    let kek = derive_kek(
        file_id, &shared_x, &shared_ml, &eph_pub, &mlkem_ct, recipient,
    )?;

    let mut wrap_nonce = [0u8; WRAP_NONCE_LEN];
    rng.fill_bytes(&mut wrap_nonce);

    let aad = wrap_aad(fixed, &recipient_id, &eph_pub, &mlkem_ct, &wrap_nonce);
    let cipher = Aes256Gcm::new_from_slice(&kek[..])
        .map_err(|_| Error::Crypto("CEK sarma anahtarı AES-256-GCM için geçersiz"))?;
    let wrapped = cipher
        .encrypt(
            Nonce::from_slice(&wrap_nonce),
            Payload {
                msg: cek.as_slice(),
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

fn chunk_aad(header_raw: &[u8], counter: u32, is_final: bool) -> Vec<u8> {
    let mut aad = Vec::with_capacity(header_raw.len() + CHUNK_AAD_DOMAIN.len() + 5);
    aad.extend_from_slice(header_raw);
    aad.extend_from_slice(CHUNK_AAD_DOMAIN);
    aad.extend_from_slice(&counter.to_be_bytes());
    aad.push(u8::from(is_final));
    aad
}

/// Verilen kriptografik RNG'yi kullanarak akışı şifreler ve `output`'a yazar.
///
/// `recipients` boş olamaz; aynı alıcı kimliği birden fazla kez verilemez.
/// Bellek kullanımı parça boyutuyla (64 KiB) sınırlıdır. Çıktı ikili Sable
/// konteyneridir.
pub fn encrypt_with_rng<R: Read, W: Write, G: RngCore + CryptoRng>(
    input: &mut R,
    output: &mut W,
    recipients: &[RecipientPublic],
    rng: &mut G,
) -> Result<()> {
    if recipients.is_empty() {
        return Err(Error::Key("en az bir alıcı açık anahtarı gerekli"));
    }
    if recipients.len() > MAX_RECIPIENTS {
        return Err(Error::Key("alıcı sayısı üst sınırı aşıyor"));
    }
    let mut seen_ids = HashSet::with_capacity(recipients.len());
    for recipient in recipients {
        if !seen_ids.insert(recipient.recipient_id()) {
            return Err(Error::Key("aynı alıcı birden fazla kez verilmiş"));
        }
    }

    let mut file_id = [0u8; FILE_ID_LEN];
    let mut nonce_prefix = [0u8; NONCE_PREFIX_LEN];
    let mut cek = Zeroizing::new([0u8; CEK_LEN]);
    rng.fill_bytes(&mut file_id);
    rng.fill_bytes(&mut nonce_prefix);
    rng.fill_bytes(&mut *cek);

    let fixed = build_fixed_header(&nonce_prefix, &file_id, recipients.len())?;

    let mut entries = Vec::with_capacity(recipients.len());
    for recipient in recipients {
        entries.push(wrap_cek_for_recipient(
            recipient, &file_id, &fixed, &cek, rng,
        )?);
    }

    let mut header_raw = Vec::with_capacity(FIXED_HEADER_LEN + entries.len() * ENTRY_LEN);
    header_raw.extend_from_slice(&fixed);
    for entry in &entries {
        header_raw.extend_from_slice(&entry.encode());
    }

    output.write_all(&header_raw)?;

    let cipher = Aes256Gcm::new_from_slice(&cek[..])
        .map_err(|_| Error::Crypto("içerik anahtarı AES-256-GCM için geçersiz"))?;
    let chunk_len = CHUNK_SIZE as usize;
    // Zeroizing: hata ile erken dönüşte de düz metin tamponu sıfırlanır.
    let mut buffer = Zeroizing::new(vec![0u8; chunk_len]);
    let mut pending: Option<u8> = None;
    let mut counter: u32 = 0;

    loop {
        let mut n = 0usize;
        if let Some(byte) = pending.take() {
            buffer[0] = byte;
            n = 1;
        }
        while n < buffer.len() {
            let read = input.read(&mut buffer[n..])?;
            if read == 0 {
                break;
            }
            n += read;
        }

        let is_final = if n < buffer.len() {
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

        let nonce = chunk_nonce(&nonce_prefix, counter);
        let aad = chunk_aad(&header_raw, counter, is_final);
        let ciphertext = cipher
            .encrypt(
                Nonce::from_slice(&nonce),
                Payload {
                    msg: &buffer[..n],
                    aad: &aad,
                },
            )
            .map_err(|_| Error::Crypto("AES-256-GCM parça şifreleme başarısız"))?;

        let ct_len = u32::try_from(ciphertext.len())
            .map_err(|_| Error::Crypto("parça şifreli metni u32 sınırını aşıyor"))?;
        output.write_all(&ct_len.to_le_bytes())?;
        output.write_all(&[u8::from(is_final)])?;
        output.write_all(&ciphertext)?;

        if is_final {
            break;
        }
        counter = counter
            .checked_add(1)
            .ok_or(Error::Format("parça sayacı tükendi; dosya çok büyük"))?;
    }
    Ok(())
}

/// İşletim sisteminin CSPRNG'sini kullanarak akışı şifreler.
pub fn encrypt<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    recipients: &[RecipientPublic],
) -> Result<()> {
    let mut rng = OsRng;
    encrypt_with_rng(input, output, recipients, &mut rng)
}

/// `identity` ile eşleşen ilk alıcı girdisini açmayı dener.
/// Başarısızlık `Ok(None)` döner; böylece hangi alanın başarısız olduğu
/// dışarıya sızdırılmaz.
fn try_unwrap_cek(
    header: &Header,
    entry: &RecipientEntry,
    identity: &Identity,
    recipient_public: &RecipientPublic,
) -> Result<Option<Zeroizing<[u8; CEK_LEN]>>> {
    if entry.recipient_id != recipient_public.recipient_id() {
        return Ok(None);
    }

    let ephemeral_public = PublicKey::from(entry.eph_x25519);
    let x_shared = identity.x25519_secret().diffie_hellman(&ephemeral_public);
    if !x_shared.was_contributory() {
        return Ok(None);
    }
    let shared_x = Zeroizing::new(x_shared.to_bytes());
    let shared_ml = identity.decapsulate(&entry.mlkem_ct)?;
    let fixed = &header.raw[..FIXED_HEADER_LEN];
    let kek = derive_kek(
        &header.file_id,
        &shared_x,
        &shared_ml,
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
        Nonce::from_slice(&entry.wrap_nonce),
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
            let mut cek = Zeroizing::new([0u8; CEK_LEN]);
            cek.copy_from_slice(&plaintext);
            plaintext.zeroize();
            Ok(Some(cek))
        }
        Err(_) => Ok(None),
    }
}

/// Sable konteynerini akış hâlinde çözer ve doğrulanan düz metin parçalarını
/// `output`'a yazar.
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
/// [`Error::Format`] ile döner.
pub fn decrypt<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    identity: &Identity,
) -> Result<()> {
    let header = Header::read_from(input)?;
    let recipient_public = identity.recipient_public();

    let mut cek: Option<Zeroizing<[u8; CEK_LEN]>> = None;
    for entry in &header.recipients {
        if let Some(opened) = try_unwrap_cek(&header, entry, identity, &recipient_public)? {
            cek = Some(opened);
            break;
        }
    }
    let cek = cek.ok_or(Error::Authentication)?;

    let cipher = Aes256Gcm::new_from_slice(&cek[..])
        .map_err(|_| Error::Crypto("içerik anahtarı AES-256-GCM için geçersiz"))?;
    let max_ct_len = CHUNK_SIZE as usize + TAG_LEN;
    let mut counter: u32 = 0;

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

        let mut ciphertext = vec![0u8; ct_len];
        if let Err(e) = input.read_exact(&mut ciphertext) {
            return Err(match e.kind() {
                io::ErrorKind::UnexpectedEof => {
                    Error::Format("şifreli parça beklenmedik şekilde kesilmiş")
                }
                _ => Error::Io(e),
            });
        }

        let nonce = chunk_nonce(&header.nonce_prefix, counter);
        let aad = chunk_aad(&header.raw, counter, is_final);
        // Zeroizing: yazma hatası dahil her çıkış yolunda düz metin sıfırlanır.
        let plaintext = Zeroizing::new(
            cipher
                .decrypt(
                    Nonce::from_slice(&nonce),
                    Payload {
                        msg: &ciphertext,
                        aad: &aad,
                    },
                )
                .map_err(|_| Error::Authentication)?,
        );

        output.write_all(&plaintext)?;

        if is_final {
            let mut extra = [0u8; 1];
            let read = input.read(&mut extra)?;
            if read != 0 {
                return Err(Error::Format("son parçadan sonra fazladan veri var"));
            }
            break;
        }
        counter = counter
            .checked_add(1)
            .ok_or(Error::Format("parça sayacı tükendi; dosya çok büyük"))?;
    }
    Ok(())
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
