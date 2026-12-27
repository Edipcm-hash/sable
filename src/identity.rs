//! Kimlikler: hibrit anahtar çifti, açık anahtar kodlaması ve parola korumalı
//! gizli anahtar dosyası.
//!
//! ## Anahtar hiyerarşisi
//!
//! v2 bir kimlik dört anahtar çiftinden oluşur; v1 yalnızca ilk ikisini içerir:
//!
//! * X25519 (klasik, eliptik eğri) — yalnızca klasik tehdide karşı
//! * ML-KEM-768 (FIPS 203) — kuantum sonrası tehdide karşı
//! * Ed25519 (RFC 8032) — klasik gönderen imzası (v2)
//! * ML-DSA-65 (FIPS 204) — kuantum sonrası gönderen imzası (v2)
//!
//! Şifreleme için kullanıcı yalnızca [`RecipientPublic`] (açık anahtar) paylaşır.
//! Gizli anahtar dosyası Argon2id ile türetilen bir anahtarla AES-256-GCM
//! kullanılarak mühürlenir.
//!
//! ## Dosya biçimi (`.sdrk`, sürüm 1 ve 2)
//!
//! Tüm çok baytlı alanlar küçük endian'dır.
//!
//! ```text
//! offset  boyut  alan
//! 0       4      sihir "SBLK"
//! 4       2      sürüm = 1 (yalnızca şifreleme) veya 2 (şifreleme + imza)
//! 6       2      KDF kimliği = 1 (Argon2id)
//! 8       2      AEAD kimliği = 1 (AES-256-GCM)
//! 10      4      Argon2id m_cost (KiB)
//! 14      4      Argon2id t_cost
//! 18      4      Argon2id p_cost (paralellik)
//! 22      16     tuz (salt)
//! 38      12     nonce
//! 50      2432   v1'de şifreli gizli anahtar + 16 bayt GCM etiketi
//! 50      2496   v2'de şifreli gizli anahtar + 16 bayt GCM etiketi
//! ```
//!
//! Üst veri (offset 0..50) AEAD'in AAD'sidir. v1 düz metni
//! `x25519_gizli (32) || ml_kem_768_çözümleme_anahtarı (2400)`; v2 buna
//! `ed25519_tohumu (32) || ml_dsa_65_tohumu (32)` ekler. v1 dosyalar okunabilir;
//! imza anahtarı içermedikleri için imzalama için kullanılamazlar.

use std::fmt;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{Algorithm, Argon2, Block, Params, Version};
use ml_kem::kem::Decapsulate;
use ml_kem::{DecapsulationKey, EncapsulationKey, Kem, KeyExport, MlKem768};
use rand::{CryptoRng, Rng};
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::{Zeroize, Zeroizing};

use crate::error::{Error, Result};
use crate::mem::LockedBuffer;
use crate::rng_bridge::Rng010;
use crate::signing::{SignerPublic, SigningIdentity, SIGNING_SEED_LEN};

/// X25519 açık anahtar uzunluğu (bayt).
pub const X25519_PUBLIC_LEN: usize = 32;
/// X25519 gizli anahtar uzunluğu (bayt).
pub const X25519_SECRET_LEN: usize = 32;
/// ML-KEM-768 kapsülleme (açık) anahtarı uzunluğu (bayt).
pub const MLKEM768_EK_LEN: usize = 1184;
/// ML-KEM-768 çözümleme (gizli) anahtarı uzunluğu (bayt).
pub const MLKEM768_DK_LEN: usize = 2400;
/// ML-KEM-768 şifreli paylaşılan anahtar (ciphertext) uzunluğu (bayt).
pub const MLKEM768_CT_LEN: usize = 1088;
/// Birleşik açık anahtarın (X25519 || ML-KEM-768 EK) uzunluğu (bayt).
pub const RECIPIENT_PUBLIC_LEN: usize = X25519_PUBLIC_LEN + MLKEM768_EK_LEN;
/// Alıcı kimliği / parmak izi kısaltması uzunluğu (bayt).
pub const RECIPIENT_ID_LEN: usize = 16;
/// Açık anahtar metin kodlamasının ön eki.
pub const PUBLIC_TEXT_PREFIX: &str = "sable-pub-v1:";

/// Gizli kimlik dosyası sihirli baytları.
const IDENTITY_MAGIC: &[u8; 4] = b"SBLK";
const IDENTITY_VERSION_V1: u16 = 1;
const IDENTITY_VERSION_V2: u16 = 2;
const KDF_ARGON2ID: u16 = 1;
const AEAD_AES256GCM: u16 = 1;
const SALT_LEN: usize = 16;
const AEAD_NONCE_LEN: usize = 12;
const AEAD_TAG_LEN: usize = 16;
const SYMMETRIC_KEY_LEN: usize = 32;
const IDENTITY_HEADER_LEN: usize = 4 + 2 + 2 + 2 + 4 + 4 + 4 + SALT_LEN + AEAD_NONCE_LEN; // 50
const SECRET_BLOB_LEN: usize = X25519_SECRET_LEN + MLKEM768_DK_LEN; // 2432
/// v2 kimlik sırrı: v1 gövdesi + Ed25519 tohumu (32) + ML-DSA-65 tohumu (32).
const SIGNED_SECRET_BLOB_LEN: usize = SECRET_BLOB_LEN + SIGNING_SEED_LEN; // 2496

const RECIPIENT_ID_DOMAIN: &[u8] = b"sable/v1/recipient-id";
const FINGERPRINT_DOMAIN: &[u8] = b"sable/v1/identity-fingerprint";
const IDENTITY_KDF_DOMAIN: &[u8] = b"sable/v1/identity-file-aead-key";

type MlKem768EncapsulationKey = EncapsulationKey<MlKem768>;
type MlKem768DecapsulationKey = DecapsulationKey<MlKem768>;

/// Bir alıcının birleşik açık anahtarı: X25519 açık anahtarı + ML-KEM-768
/// kapsülleme anahtarı.
///
/// Bu veri gizli değildir. Yine de güvenilir bir kanaldan alınmalı ve parmak
/// izi (fingerprint) bant dışı doğrulanmalıdır.
#[derive(Clone, PartialEq, Eq)]
pub struct RecipientPublic {
    pub(crate) x25519: [u8; X25519_PUBLIC_LEN],
    pub(crate) mlkem_ek: [u8; MLKEM768_EK_LEN],
}

impl fmt::Debug for RecipientPublic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RecipientPublic(#{}…)", &self.recipient_id_hex()[..16])
    }
}

impl RecipientPublic {
    /// Builds the classical-only SSH Ed25519 recipient marker (X25519 key; no
    /// ML-KEM component). Used only with the explicit `X25519-SSH` suite.
    pub(crate) fn from_ssh_x25519(x25519: [u8; X25519_PUBLIC_LEN]) -> Self {
        Self {
            x25519,
            mlkem_ek: [0u8; MLKEM768_EK_LEN],
        }
    }

    /// True when this recipient is the classical-only SSH marker (zeros in the
    /// otherwise impossible ML-KEM public-key field).
    pub(crate) fn is_ssh_classical(&self) -> bool {
        self.mlkem_ek.iter().all(|&byte| byte == 0)
    }

    /// Ham baytlardan (32 + 1184 = 1216 bayt) açık anahtar oluşturur.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != RECIPIENT_PUBLIC_LEN {
            return Err(Error::Key(
                "birleşik açık anahtar uzunluğu 1216 bayt olmalı",
            ));
        }

        let mut x25519 = [0u8; X25519_PUBLIC_LEN];
        x25519.copy_from_slice(&bytes[..X25519_PUBLIC_LEN]);
        let mut mlkem_ek = [0u8; MLKEM768_EK_LEN];
        mlkem_ek.copy_from_slice(&bytes[X25519_PUBLIC_LEN..]);

        // ML-KEM açık anahtarının kodlamasını doğrula (uzunluk zaten sabit).
        parse_mlkem_ek(&mlkem_ek)?;

        Ok(Self { x25519, mlkem_ek })
    }

    /// Birleşik açık anahtarın ham baytları.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(RECIPIENT_PUBLIC_LEN);
        out.extend_from_slice(&self.x25519);
        out.extend_from_slice(&self.mlkem_ek);
        out
    }

    /// İnsan tarafından taşınabilir metin kodlaması: `sable-pub-v1:<hex>`.
    pub fn encode_text(&self) -> String {
        format!("{PUBLIC_TEXT_PREFIX}{}", hex::encode(self.to_bytes()))
    }

    /// [`RecipientPublic::encode_text`] çıktısını çözer. Baştaki/sondaki boşluk
    /// ve satır sonları tolere edilir.
    pub fn decode_text(text: &str) -> Result<Self> {
        let trimmed = text.trim();
        let body = trimmed.strip_prefix(PUBLIC_TEXT_PREFIX).ok_or(Error::Key(
            "açık anahtar metni 'sable-pub-v1:' ile başlamalı",
        ))?;
        if body.chars().any(|c| c.is_whitespace()) {
            return Err(Error::Key("açık anahtar metninde boşluk olamaz"));
        }
        let raw =
            hex::decode(body).map_err(|_| Error::Key("açık anahtar hex kodlaması geçersiz"))?;
        Self::from_bytes(&raw)
    }

    /// 16 baytlık alıcı kimliği: `SHA-256("sable/v1/recipient-id" || public)`
    /// çıktısının ilk 16 baytı. Anahtar dosyasındaki alıcı eşleştirmesi için
    /// kullanılır; güvenlik değeri parmak izi doğrulamasıyla desteklenmelidir.
    pub fn recipient_id(&self) -> [u8; RECIPIENT_ID_LEN] {
        let mut hasher = Sha256::new();
        hasher.update(RECIPIENT_ID_DOMAIN);
        hasher.update(self.x25519);
        hasher.update(self.mlkem_ek);
        let digest = hasher.finalize();
        let mut id = [0u8; RECIPIENT_ID_LEN];
        id.copy_from_slice(&digest[..RECIPIENT_ID_LEN]);
        id
    }

    /// Alıcı kimliğinin küçük hex gösterimi.
    pub fn recipient_id_hex(&self) -> String {
        hex::encode(self.recipient_id())
    }

    /// Tam açık anahtar parmak izi: `SHA-256("sable/v1/identity-fingerprint" ||
    /// public)`.
    pub fn fingerprint(&self) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(FINGERPRINT_DOMAIN);
        hasher.update(self.x25519);
        hasher.update(self.mlkem_ek);
        hasher.finalize().into()
    }

    /// Parmak izinin küçük hex gösterimi (64 karakter).
    pub fn fingerprint_hex(&self) -> String {
        hex::encode(self.fingerprint())
    }

    pub(crate) fn mlkem_key(&self) -> Result<MlKem768EncapsulationKey> {
        parse_mlkem_ek(&self.mlkem_ek)
    }

    pub(crate) fn x25519_public(&self) -> PublicKey {
        PublicKey::from(self.x25519)
    }
}

fn parse_mlkem_ek(bytes: &[u8; MLKEM768_EK_LEN]) -> Result<MlKem768EncapsulationKey> {
    let key: ml_kem::Key<MlKem768EncapsulationKey> = bytes
        .as_slice()
        .try_into()
        .map_err(|_| Error::Key("ML-KEM-768 açık anahtar uzunluğu geçersiz"))?;
    MlKem768EncapsulationKey::new(&key)
        .map_err(|_| Error::Key("ML-KEM-768 açık anahtarı geçersiz (kodlama doğrulanamadı)"))
}

fn parse_mlkem_dk(bytes: &[u8; MLKEM768_DK_LEN]) -> Result<MlKem768DecapsulationKey> {
    #[allow(deprecated)] // Donmuş kimlik biçimi, FIPS 203 genişletilmiş dk kodlamasını kullanır.
    {
        let expanded: ml_kem::ExpandedDecapsulationKey<MlKem768> = bytes
            .as_slice()
            .try_into()
            .map_err(|_| Error::Key("ML-KEM-768 gizli anahtar uzunluğu geçersiz"))?;
        ml_kem::ExpandedKeyEncoding::from_expanded_bytes(&expanded)
            .map_err(|_| Error::Key("ML-KEM-768 gizli anahtarı geçersiz"))
    }
}

/// Bir Sable kimliği: X25519 + ML-KEM-768 gizli anahtarları ve isteğe bağlı
/// Ed25519 + ML-DSA-65 imza anahtarları.
///
/// `Identity` gizli malzeme içerir; `Debug` çıktısı basılmaz ve bellekten
/// düşerken (desteklenen kütüphanelerde) sıfırlanır.
pub struct Identity {
    x25519: StaticSecret,
    mlkem_dk: MlKem768DecapsulationKey,
    signing: Option<SigningIdentity>,
}

impl fmt::Debug for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Identity(#{}…)",
            &self.recipient_public().recipient_id_hex()[..16]
        )
    }
}

impl Identity {
    /// İşletim sisteminin CSPRNG'si ile yeni bir v2 kimlik üretir (şifreleme +
    /// imza anahtarları).
    pub fn generate() -> Result<Self> {
        let mut rng = crate::rng_bridge::os_rng();
        Self::generate_with_rng(&mut rng)
    }

    /// Verilen kriptografik RNG ile yeni bir v2 kimlik üretir.
    pub fn generate_with_rng<R: CryptoRng>(rng: &mut R) -> Result<Self> {
        let mut x_bytes = [0u8; X25519_SECRET_LEN];
        rng.fill_bytes(&mut x_bytes);
        let x25519 = StaticSecret::from(x_bytes);
        x_bytes.zeroize();
        let (mlkem_dk, _mlkem_ek) = MlKem768::generate_keypair_from_rng(&mut Rng010(rng));
        let signing = Some(SigningIdentity::generate_with_rng(rng)?);
        Ok(Self {
            x25519,
            mlkem_dk,
            signing,
        })
    }

    /// Yalnızca şifreleme anahtarları içeren eski (v1) biçimde bir kimlik üretir.
    /// Geriye uyumluluk testleri içindir; yeni kimlikler [`Identity::generate`]
    /// ile imza anahtarlarıyla birlikte üretilmelidir.
    pub fn generate_encryption_only() -> Result<Self> {
        let mut rng = crate::rng_bridge::os_rng();
        Self::generate_encryption_only_with_rng(&mut rng)
    }

    /// Verilen RNG ile yalnızca şifreleme anahtarları içeren (v1) kimlik üretir.
    pub fn generate_encryption_only_with_rng<R: CryptoRng>(rng: &mut R) -> Result<Self> {
        let mut x_bytes = [0u8; X25519_SECRET_LEN];
        rng.fill_bytes(&mut x_bytes);
        let x25519 = StaticSecret::from(x_bytes);
        x_bytes.zeroize();
        let (mlkem_dk, _mlkem_ek) = MlKem768::generate_keypair_from_rng(&mut Rng010(rng));
        Ok(Self {
            x25519,
            mlkem_dk,
            signing: None,
        })
    }

    /// Bu kimliğin imza yeteneği var mı? v1 kimliklerde `None` döner.
    pub fn signing_identity(&self) -> Option<&SigningIdentity> {
        self.signing.as_ref()
    }

    /// Bu kimliğin gönderen imza doğrulama açık anahtarı (varsa).
    pub fn signer_public(&self) -> Option<SignerPublic> {
        self.signing.as_ref().map(|s| s.public())
    }

    /// Bu kimliğin paylaşılabilir açık anahtarı.
    pub fn recipient_public(&self) -> RecipientPublic {
        let ek_encoded = self.mlkem_dk.encapsulation_key().to_bytes();
        let mut x25519 = [0u8; X25519_PUBLIC_LEN];
        x25519.copy_from_slice(PublicKey::from(&self.x25519).as_bytes());
        let mut mlkem_ek = [0u8; MLKEM768_EK_LEN];
        mlkem_ek.copy_from_slice(ek_encoded.as_slice());
        RecipientPublic { x25519, mlkem_ek }
    }

    /// Ham gizli anahtar baytları. v1 kimlikte 2432 bayt
    /// (`x25519_gizli (32) || mlkem768_dk (2400)`); v2 kimlikte buna
    /// `ed25519_tohumu (32) || ml_dsa_65_tohumu (32)` eklenir (2496 bayt).
    ///
    /// Dönen tampon `Zeroizing`'dir ve düştüğünde sıfırlanır. Bu baytlar asla
    /// diskte/uygulama günlüklerinde korumasız tutulmamalıdır; kalıcı saklama
    /// için [`seal_identity`] veya [`write_identity_file`] kullanın.
    pub fn to_secret_bytes(&self) -> Zeroizing<Vec<u8>> {
        let capacity = if self.signing.is_some() {
            SIGNED_SECRET_BLOB_LEN
        } else {
            SECRET_BLOB_LEN
        };
        let mut out = Zeroizing::new(Vec::with_capacity(capacity));
        out.extend_from_slice(self.x25519.as_bytes());
        #[allow(deprecated)]
        // Donmuş kimlik biçimi, FIPS 203 genişletilmiş dk kodlamasını kullanır.
        let mut dk_encoded = ml_kem::ExpandedKeyEncoding::to_expanded_bytes(&self.mlkem_dk);
        out.extend_from_slice(dk_encoded.as_slice());
        dk_encoded.zeroize();
        if let Some(signing) = &self.signing {
            let seeds = signing.to_seed_bytes();
            out.extend_from_slice(&seeds);
        }
        out
    }

    /// [`Identity::to_secret_bytes`] çıktısından kimliği yeniden kurar.
    /// 2432 bayt v1 (imzasız), 2496 bayt v2 (imzalı) kabul edilir.
    pub fn from_secret_bytes(bytes: &[u8]) -> Result<Self> {
        let (has_signing, expected_len) = match bytes.len() {
            SECRET_BLOB_LEN => (false, SECRET_BLOB_LEN),
            SIGNED_SECRET_BLOB_LEN => (true, SIGNED_SECRET_BLOB_LEN),
            _ => {
                return Err(Error::Key(
                    "gizli kimlik verisi 2432 (v1) veya 2496 (v2) bayt olmalı",
                ))
            }
        };
        let mut x_bytes = [0u8; X25519_SECRET_LEN];
        x_bytes.copy_from_slice(&bytes[..X25519_SECRET_LEN]);
        let x25519 = StaticSecret::from(x_bytes);
        x_bytes.zeroize();

        let mut dk_bytes = [0u8; MLKEM768_DK_LEN];
        dk_bytes.copy_from_slice(&bytes[X25519_SECRET_LEN..SECRET_BLOB_LEN]);
        let mlkem_dk = parse_mlkem_dk(&dk_bytes);
        dk_bytes.zeroize();
        let mlkem_dk = mlkem_dk?;

        let signing = if has_signing {
            Some(SigningIdentity::from_seed_bytes(
                &bytes[SECRET_BLOB_LEN..expected_len],
            )?)
        } else {
            None
        };

        Ok(Self {
            x25519,
            mlkem_dk,
            signing,
        })
    }

    pub(crate) fn x25519_secret(&self) -> &StaticSecret {
        &self.x25519
    }

    /// Gizli anahtarın ham bir ML-KEM-768 şifreli metnini çözümlemesi.
    /// ML-KEM'de çözümleme "başarısız" olmaz; geçersiz metin örtük reddetme
    /// (implicit rejection) ile sahte bir paylaşılan sır üretir. Bu yüzden
    /// sonraki AEAD katmanı kimlik doğrulaması başarısız olur.
    pub(crate) fn decapsulate(
        &self,
        ciphertext: &[u8; MLKEM768_CT_LEN],
    ) -> Result<Zeroizing<[u8; 32]>> {
        let encoded: ml_kem::Ciphertext<MlKem768> = ciphertext
            .as_slice()
            .try_into()
            .map_err(|_| Error::Format("ML-KEM şifreli metni uzunluğu geçersiz"))?;
        // ML-KEM çözümleme "başarısız" olmaz; geçersiz metin örtük reddetme ile
        // sahte bir paylaşılan sır üretir. Sonraki AEAD katmanı kimlik
        // doğrulaması başarısız olur.
        let mut shared = self.mlkem_dk.decapsulate(&encoded);
        let mut out = Zeroizing::new([0u8; 32]);
        out.copy_from_slice(shared.as_slice());
        shared.zeroize();
        Ok(out)
    }
}

/// Gizli anahtar dosyası için Argon2id parametreleri.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdentityFileParams {
    /// Bellek maliyeti (KiB). Varsayılan: 19456 KiB (19 MiB).
    pub m_cost_kib: u32,
    /// Yineleme sayısı. Varsayılan: 2.
    pub t_cost: u32,
    /// Paralellik derecesi. Varsayılan: 1.
    pub p_cost: u32,
}

impl Default for IdentityFileParams {
    fn default() -> Self {
        // OWASP'ın Argon2id için önerdiği asgari ayarlardan biri: 19 MiB, t=2, p=1.
        Self {
            m_cost_kib: 19_456,
            t_cost: 2,
            p_cost: 1,
        }
    }
}

impl IdentityFileParams {
    /// Parametreleri güvenli aralıklarda doğrular. Özellikle dosyadan okunan
    /// parametrelerin bellek bombasına dönüşmesini engeller.
    fn validate(&self) -> Result<()> {
        if !(8 * 1024..=256 * 1024).contains(&self.m_cost_kib) {
            return Err(Error::Format(
                "Argon2id bellek parametresi güvenli aralık dışında",
            ));
        }
        if !(1..=16).contains(&self.t_cost) {
            return Err(Error::Format(
                "Argon2id yineleme parametresi güvenli aralık dışında",
            ));
        }
        if !(1..=8).contains(&self.p_cost) {
            return Err(Error::Format(
                "Argon2id paralellik parametresi güvenli aralık dışında",
            ));
        }
        if (self.m_cost_kib as u64) < 8 * (self.p_cost as u64) {
            return Err(Error::Format(
                "Argon2id bellek/paralellik parametreleri tutarsız",
            ));
        }
        Ok(())
    }
}

/// Verilen parola ve parametrelerle 32 baytlık kimlik dosyası anahtarı türetir.
fn derive_identity_key(
    passphrase: &str,
    salt: &[u8; SALT_LEN],
    params: &IdentityFileParams,
) -> Result<Zeroizing<[u8; SYMMETRIC_KEY_LEN]>> {
    let argon_params = Params::new(
        params.m_cost_kib,
        params.t_cost,
        params.p_cost,
        Some(SYMMETRIC_KEY_LEN),
    )
    .map_err(|_| Error::Format("Argon2id parametreleri geçersiz"))?;
    let block_count = argon_params.block_count();
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, argon_params);

    let mut key = Zeroizing::new([0u8; SYMMETRIC_KEY_LEN]);
    let mut input = Zeroizing::new(Vec::with_capacity(
        IDENTITY_KDF_DOMAIN.len() + passphrase.len(),
    ));
    input.extend_from_slice(IDENTITY_KDF_DOMAIN);
    input.extend_from_slice(passphrase.as_bytes());
    // `hash_password_into` allocates its working blocks locally and does not
    // zeroize them even with the dependency's `zeroize` feature. Own the blocks
    // so every pass (including an error return) clears the full Argon2id memory.
    let mut blocks = vec![Block::default(); block_count];
    let result = argon.hash_password_into_with_memory(&input, salt, &mut key[..], &mut blocks);
    for block in &mut blocks {
        block.zeroize();
    }
    result.map_err(|_| Error::Passphrase("Argon2id anahtar türetme başarısız oldu"))?;
    Ok(key)
}

fn identity_header(
    version: u16,
    params: &IdentityFileParams,
    salt: &[u8; SALT_LEN],
    nonce: &[u8; AEAD_NONCE_LEN],
) -> Vec<u8> {
    let mut header = Vec::with_capacity(IDENTITY_HEADER_LEN);
    header.extend_from_slice(IDENTITY_MAGIC);
    header.extend_from_slice(&version.to_le_bytes());
    header.extend_from_slice(&KDF_ARGON2ID.to_le_bytes());
    header.extend_from_slice(&AEAD_AES256GCM.to_le_bytes());
    header.extend_from_slice(&params.m_cost_kib.to_le_bytes());
    header.extend_from_slice(&params.t_cost.to_le_bytes());
    header.extend_from_slice(&params.p_cost.to_le_bytes());
    header.extend_from_slice(salt);
    header.extend_from_slice(nonce);
    debug_assert_eq!(header.len(), IDENTITY_HEADER_LEN);
    header
}

/// Bir kimliği parola korumalı `.sdrk` dosya içeriğine dönüştürür.
///
/// Parola boş olamaz. Parolanın gücünden kullanıcı sorumludur; CLI en az 8
/// karakter ister. Zayıf parolalar çevrimdışı tahmine açıktır.
pub fn seal_identity(
    identity: &Identity,
    passphrase: &str,
    params: IdentityFileParams,
) -> Result<Vec<u8>> {
    if passphrase.is_empty() {
        return Err(Error::Passphrase("parola boş olamaz"));
    }
    params.validate()?;

    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; AEAD_NONCE_LEN];
    let mut rng = crate::rng_bridge::os_rng();
    rng.fill_bytes(&mut salt);
    rng.fill_bytes(&mut nonce);

    let version = if identity.signing.is_some() {
        IDENTITY_VERSION_V2
    } else {
        IDENTITY_VERSION_V1
    };
    let header = identity_header(version, &params, &salt, &nonce);
    let key = derive_identity_key(passphrase, &salt, &params)?;
    let cipher = Aes256Gcm::new_from_slice(&key[..])
        .map_err(|_| Error::Passphrase("kimlik AEAD anahtarı oluşturulamadı"))?;

    let secret_source = identity.to_secret_bytes();
    let secret = LockedBuffer::copy_from_slice(&secret_source);
    drop(secret_source);
    let ciphertext = cipher
        .encrypt(
            &Nonce::from(nonce),
            Payload {
                msg: secret.as_slice(),
                aad: &header,
            },
        )
        .map_err(|_| Error::Passphrase("kimlik şifrelenemedi"))?;

    let mut out = Vec::with_capacity(IDENTITY_HEADER_LEN + ciphertext.len());
    out.extend_from_slice(&header);
    out.extend_from_slice(&ciphertext);
    debug_assert_eq!(out.len(), IDENTITY_HEADER_LEN + secret.len() + AEAD_TAG_LEN);
    Ok(out)
}

/// Parola korumalı `.sdrk` içeriğini açar. Yanlış parola veya AEAD kapsamındaki
/// bozulmuş başlık/şifreli metin [`Error::Authentication`] ile sonuçlanır; sihir,
/// sürüm, parametre aralığı gibi yapısal ihlaller `Format`/`Unsupported` döner.
pub fn open_identity(bytes: &[u8], passphrase: &str) -> Result<Identity> {
    if bytes.len() < IDENTITY_HEADER_LEN {
        return Err(Error::Format(
            "kimlik dosyası uzunluğu beklenen değerde değil",
        ));
    }
    if &bytes[..4] != IDENTITY_MAGIC {
        return Err(Error::Format("kimlik dosyası sihri 'SBLK' değil"));
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    let blob_len = match version {
        IDENTITY_VERSION_V1 => SECRET_BLOB_LEN,
        IDENTITY_VERSION_V2 => SIGNED_SECRET_BLOB_LEN,
        _ => return Err(Error::Unsupported("desteklenmeyen kimlik dosyası sürümü")),
    };
    if bytes.len() != IDENTITY_HEADER_LEN + blob_len + AEAD_TAG_LEN {
        return Err(Error::Format(
            "kimlik dosyası uzunluğu beklenen değerde değil",
        ));
    }
    let kdf = u16::from_le_bytes([bytes[6], bytes[7]]);
    if kdf != KDF_ARGON2ID {
        return Err(Error::Unsupported("desteklenmeyen kimlik KDF kimliği"));
    }
    let aead = u16::from_le_bytes([bytes[8], bytes[9]]);
    if aead != AEAD_AES256GCM {
        return Err(Error::Unsupported("desteklenmeyen kimlik AEAD kimliği"));
    }

    let params = IdentityFileParams {
        m_cost_kib: u32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]),
        t_cost: u32::from_le_bytes([bytes[14], bytes[15], bytes[16], bytes[17]]),
        p_cost: u32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]),
    };
    params.validate()?;

    let mut salt = [0u8; SALT_LEN];
    salt.copy_from_slice(&bytes[22..38]);
    let mut nonce = [0u8; AEAD_NONCE_LEN];
    nonce.copy_from_slice(&bytes[38..50]);
    let header = &bytes[..IDENTITY_HEADER_LEN];
    let ciphertext = &bytes[IDENTITY_HEADER_LEN..];

    let key = derive_identity_key(passphrase, &salt, &params)?;
    let cipher = Aes256Gcm::new_from_slice(&key[..])
        .map_err(|_| Error::Passphrase("kimlik AEAD anahtarı oluşturulamadı"))?;
    let plaintext_source = Zeroizing::new(
        cipher
            .decrypt(
                &Nonce::from(nonce),
                Payload {
                    msg: ciphertext,
                    aad: header,
                },
            )
            .map_err(|_| Error::Authentication)?,
    );
    let plaintext = LockedBuffer::copy_from_slice(&plaintext_source);
    drop(plaintext_source);
    if plaintext.len() != blob_len {
        return Err(Error::Authentication);
    }
    Identity::from_secret_bytes(plaintext.as_slice()).map_err(|_| Error::Authentication)
}

/// Kimliği atomik olarak (geçici dosya + yeniden adlandırma) ve mevcut bir
/// dosyanın üzerine yazmadan diske yazar.
/// Unix'te dosya izinleri `0600` yapılır. Windows'ta DACL, sahip + SYSTEM
/// dışındaki erişimler kaldırılıp kalıtım kapatılarak sıkılaştırılır
/// (best-effort; başarısızlıkta uyarı basılır).
pub fn write_identity_file(
    path: &Path,
    identity: &Identity,
    passphrase: &str,
    params: IdentityFileParams,
) -> Result<()> {
    let bytes = seal_identity(identity, passphrase, params)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut tmp = tempfile::Builder::new()
        .prefix(".sable-key-")
        .tempfile_in(parent)
        .map_err(Error::Io)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        tmp.as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(Error::Io)?;
    }
    tmp.write_all(&bytes).map_err(Error::Io)?;
    tmp.as_file().sync_all().map_err(Error::Io)?;
    #[cfg(windows)]
    {
        if let Err(e) = crate::winacl::restrict_to_owner(tmp.path()) {
            eprintln!("UYARI: anahtar dosyası ACL'si sıkılaştırılamadı: {e}");
        }
    }
    tmp.persist_noclobber(path)
        .map_err(|e| Error::Io(e.error))?;
    Ok(())
}

/// Parola korumalı kimlik dosyasını okur ve açar. Okuma, beklenen dosya
/// boyutunun bir bayt fazlasıyla sınırlıdır; kötü niyetli/dev dosyanın belleğe
/// tamamen alınmasını engeller.
pub fn read_identity_file(path: &Path, passphrase: &str) -> Result<Identity> {
    let expected = IDENTITY_HEADER_LEN + SIGNED_SECRET_BLOB_LEN + AEAD_TAG_LEN;
    let file = fs::File::open(path)?;
    let mut bytes = Vec::with_capacity(expected);
    file.take((expected + 1) as u64).read_to_end(&mut bytes)?;
    open_identity(&bytes, passphrase)
}

/// Bir açık anahtar dosyasındaki metni okur. Okuma en fazla 16 KiB ile
/// sınırlıdır; beklenen metin yaklaşık 2.5 KiB'dır.
pub fn read_public_key_file(path: &Path) -> Result<RecipientPublic> {
    let file = fs::File::open(path)?;
    let mut text = String::new();
    file.take(16 * 1024).read_to_string(&mut text)?;
    RecipientPublic::decode_text(&text)
}

/// Bir açık anahtar dosyasını (`sable-pub-v1:...`) atomik olarak, mevcut bir
/// dosyanın üzerine yazmadan yazar.
pub fn write_public_key_file(path: &Path, public: &RecipientPublic) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut tmp = tempfile::Builder::new()
        .prefix(".sable-pub-")
        .tempfile_in(parent)
        .map_err(Error::Io)?;
    let mut text = public.encode_text();
    text.push('\n');
    tmp.write_all(text.as_bytes()).map_err(Error::Io)?;
    tmp.as_file().sync_all().map_err(Error::Io)?;
    tmp.persist_noclobber(path)
        .map_err(|e| Error::Io(e.error))?;
    Ok(())
}

/// Kimlik dosyası başlığından okunabilecek, parola gerektirmeyen üst veriler.
///
/// Gizli anahtarın kendisini içermez; yine de bu dosyanın varlığı ve KDF
/// parametreleri hassas kabul edilmelidir.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentityFileSummary {
    /// Dosya sürümü.
    pub version: u16,
    /// Argon2id bellek maliyeti (KiB).
    pub m_cost_kib: u32,
    /// Argon2id yineleme sayısı.
    pub t_cost: u32,
    /// Argon2id paralellik derecesi.
    pub p_cost: u32,
}

/// Bir `.sdrk` dosyasının parola gerektirmeyen üst verilerini okur.
pub fn inspect_identity_file(path: &Path) -> Result<IdentityFileSummary> {
    let mut file = fs::File::open(path)?;
    let mut head = [0u8; IDENTITY_HEADER_LEN];
    file.read_exact(&mut head)?;
    inspect_identity_header(&head)
}

/// Ham bir `.sdrk` başlığından (en az 50 bayt) parola gerektirmeyen üst verileri okur.
///
/// Fazladan baytlar yok sayılır; bu işlev yalnızca başlığı doğrular, şifreli sır
/// gövdesini veya AEAD etiketini açmaz.
pub fn inspect_identity_header(head: &[u8]) -> Result<IdentityFileSummary> {
    if head.len() < IDENTITY_HEADER_LEN {
        return Err(Error::Format("kimlik dosyası başlığı 50 bayttan kısa"));
    }
    let head = &head[..IDENTITY_HEADER_LEN];
    if &head[..4] != IDENTITY_MAGIC {
        return Err(Error::Format("kimlik dosyası sihri 'SBLK' değil"));
    }
    let version = u16::from_le_bytes([head[4], head[5]]);
    if version != IDENTITY_VERSION_V1 && version != IDENTITY_VERSION_V2 {
        return Err(Error::Unsupported("desteklenmeyen kimlik dosyası sürümü"));
    }
    let kdf = u16::from_le_bytes([head[6], head[7]]);
    let aead = u16::from_le_bytes([head[8], head[9]]);
    if kdf != KDF_ARGON2ID || aead != AEAD_AES256GCM {
        return Err(Error::Unsupported("desteklenmeyen kimlik KDF/AEAD kimliği"));
    }
    let params = IdentityFileParams {
        m_cost_kib: u32::from_le_bytes([head[10], head[11], head[12], head[13]]),
        t_cost: u32::from_le_bytes([head[14], head[15], head[16], head[17]]),
        p_cost: u32::from_le_bytes([head[18], head[19], head[20], head[21]]),
    };
    params.validate()?;
    Ok(IdentityFileSummary {
        version,
        m_cost_kib: params.m_cost_kib,
        t_cost: params.t_cost,
        p_cost: params.p_cost,
    })
}

/// `Unused` uyarısını önlemek için ML-KEM uzunluklarının derleme zamanı
/// doğrulaması.
const _: () = {
    assert!(MLKEM768_EK_LEN == 1184);
    assert!(MLKEM768_DK_LEN == 2400);
    assert!(MLKEM768_CT_LEN == 1088);
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_consistent() {
        assert_eq!(RECIPIENT_PUBLIC_LEN, 1216);
        assert_eq!(SECRET_BLOB_LEN, 2432);
        assert_eq!(SIGNED_SECRET_BLOB_LEN, 2496);
        assert_eq!(IDENTITY_HEADER_LEN, 50);
        assert_eq!(IDENTITY_HEADER_LEN + SECRET_BLOB_LEN + AEAD_TAG_LEN, 2498);
        assert_eq!(
            IDENTITY_HEADER_LEN + SIGNED_SECRET_BLOB_LEN + AEAD_TAG_LEN,
            2562
        );
    }

    #[test]
    fn identity_key_pair_roundtrip() {
        let id = Identity::generate().unwrap();
        let public = id.recipient_public();
        let raw = id.to_secret_bytes();
        let restored = Identity::from_secret_bytes(&raw).unwrap();
        assert_eq!(restored.recipient_public(), public);
        assert_eq!(public.to_bytes().len(), RECIPIENT_PUBLIC_LEN);
    }

    #[test]
    fn public_text_roundtrip_and_fingerprint() {
        let id = Identity::generate().unwrap();
        let public = id.recipient_public();
        let text = public.encode_text();
        let decoded = RecipientPublic::decode_text(&format!("  {text}\n")).unwrap();
        assert_eq!(decoded, public);
        assert_eq!(
            text.len(),
            PUBLIC_TEXT_PREFIX.len() + RECIPIENT_PUBLIC_LEN * 2
        );
        assert_eq!(public.recipient_id().len(), 16);
        assert_eq!(public.fingerprint_hex().len(), 64);
        assert!(RecipientPublic::decode_text("yanlis").is_err());
        let mut raw = public.to_bytes();
        raw.pop();
        assert!(RecipientPublic::from_bytes(&raw).is_err());
    }

    #[test]
    fn seal_and_open_identity() {
        let id = Identity::generate().unwrap();
        // Testlerde hızlı kalsın diye en düşük doğrulanabilir parametreler.
        let params = IdentityFileParams {
            m_cost_kib: 8 * 1024,
            t_cost: 1,
            p_cost: 1,
        };
        let sealed = seal_identity(&id, "dogru-parola-123", params).unwrap();
        assert_eq!(sealed.len(), 2562);
        let opened = open_identity(&sealed, "dogru-parola-123").unwrap();
        assert_eq!(opened.recipient_public(), id.recipient_public());
        assert_eq!(opened.signer_public(), id.signer_public());
        assert!(opened.signing_identity().is_some());
        assert!(matches!(
            open_identity(&sealed, "yanlis-parola"),
            Err(Error::Authentication)
        ));
        // Bozulmuş bir başlık baytı da genel kimlik doğrulama hatası vermeli.
        let mut tampered = sealed.clone();
        tampered[60] ^= 1;
        assert!(matches!(
            open_identity(&tampered, "dogru-parola-123"),
            Err(Error::Authentication)
        ));
        // Parola boş olamaz.
        assert!(seal_identity(&id, "", params).is_err());

        // Eski (v1, imzasız) kimlik dosyası hâlâ okunabilir.
        let legacy = Identity::generate_encryption_only().unwrap();
        let sealed_legacy = seal_identity(&legacy, "dogru-parola-123", params).unwrap();
        assert_eq!(sealed_legacy.len(), 2498);
        let opened_legacy = open_identity(&sealed_legacy, "dogru-parola-123").unwrap();
        assert_eq!(opened_legacy.recipient_public(), legacy.recipient_public());
        assert!(opened_legacy.signing_identity().is_none());
    }

    #[test]
    fn identity_file_summary_does_not_need_passphrase() {
        let dir = tempfile::tempdir().unwrap();
        let id = Identity::generate().unwrap();
        let path = dir.path().join("alice.sdrk");
        let params = IdentityFileParams {
            m_cost_kib: 8 * 1024,
            t_cost: 1,
            p_cost: 1,
        };
        write_identity_file(&path, &id, "test-parola-123", params).unwrap();
        let info = inspect_identity_file(&path).unwrap();
        assert_eq!(info.version, 2);
        assert_eq!(info.m_cost_kib, 8 * 1024);
        let opened = read_identity_file(&path, "test-parola-123").unwrap();
        assert_eq!(opened.recipient_public(), id.recipient_public());
        let pub_path = dir.path().join("alice.sdrpub");
        write_public_key_file(&pub_path, &id.recipient_public()).unwrap();
        let read = read_public_key_file(&pub_path).unwrap();
        assert_eq!(read, id.recipient_public());
    }

    #[test]
    fn inspect_identity_header_validates_structure_without_decrypting() {
        let id = Identity::generate().unwrap();
        let params = IdentityFileParams {
            m_cost_kib: 8 * 1024,
            t_cost: 1,
            p_cost: 1,
        };
        let sealed = seal_identity(&id, "test-parola-123", params).unwrap();
        let header = &sealed[..IDENTITY_HEADER_LEN];
        let info = inspect_identity_header(header).unwrap();
        assert_eq!(
            info,
            IdentityFileSummary {
                version: IDENTITY_VERSION_V2,
                m_cost_kib: 8 * 1024,
                t_cost: 1,
                p_cost: 1,
            }
        );

        // Extra bytes after the fixed header are ignored.
        let mut extended = header.to_vec();
        extended.extend_from_slice(&[0xA5; 123]);
        assert_eq!(inspect_identity_header(&extended).unwrap(), info);

        // Short input and structural errors are rejected without panicking.
        assert!(matches!(
            inspect_identity_header(&header[..IDENTITY_HEADER_LEN - 1]),
            Err(Error::Format(_))
        ));
        let mut bad_magic = header.to_vec();
        bad_magic[0] ^= 1;
        assert!(matches!(
            inspect_identity_header(&bad_magic),
            Err(Error::Format(_))
        ));
        let mut bad_version = header.to_vec();
        bad_version[4] = 99;
        bad_version[5] = 0;
        assert!(matches!(
            inspect_identity_header(&bad_version),
            Err(Error::Unsupported(_))
        ));
        let mut bad_kdf = header.to_vec();
        bad_kdf[6] ^= 1;
        assert!(matches!(
            inspect_identity_header(&bad_kdf),
            Err(Error::Unsupported(_))
        ));
        let mut bad_aead = header.to_vec();
        bad_aead[8] ^= 1;
        assert!(matches!(
            inspect_identity_header(&bad_aead),
            Err(Error::Unsupported(_))
        ));
        let mut bad_params = header.to_vec();
        bad_params[10..14].copy_from_slice(&0u32.to_le_bytes());
        assert!(matches!(
            inspect_identity_header(&bad_params),
            Err(Error::Format(_))
        ));
    }
}
