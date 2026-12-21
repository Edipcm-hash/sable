//! Gönderen imzası: **Ed25519 + ML-DSA-65** hibrit imza.
//!
//! v0.2'de isteğe bağlı gönderen doğrulaması eklenir. Bir konteyner imzalanmışsa
//! hem Ed25519 (RFC 8032) hem ML-DSA-65 (FIPS 204) imzası doğrulanmalıdır.
//! İkisinden biri geçersizse konteyner reddedilir.
//!
//! ## Tohum / anahtar biçimleri
//!
//! * Gizli tohum (64 B): `ed25519_seed (32) || ml_dsa_65_seed (32)`. Bu tohum
//!   passphrase korumalı kimlik dosyasında (v2) saklanır; genişletilmiş ML-DSA
//!   gizli anahtarı bu tohumdan türetilir.
//! * Açık imza anahtarı (1984 B): `ed25519_pk (32) || ml_dsa_65_pk (1952)`.
//! * Metin kodlaması: `sable-sign-pub-v1:<hex>`.
//!
//! > **UYARI:** Bu bir beta sürümüdür; bağımsız denetim yoktur. ML-DSA
//! > kütüphanesi (RustCrypto `ml-dsa 0.1.3`) README'sine göre bağımsız olarak
//! > denetlenmemiştir. Üretim güvenliği için kullanmayın.

use std::fmt;
use std::io::Read as _;

use ed25519_dalek::{
    Signature as EdSignature, SigningKey as EdSigningKey, VerifyingKey as EdVerifyingKey,
};
use ml_dsa::{
    EncodedSignature as MlEncodedSignature, EncodedVerifyingKey as MlEncodedVerifyingKey,
    Keypair as _, MlDsa65, Signature as MlSignature, SigningKey as MlSigningKey,
    VerifyingKey as MlVerifyingKey,
};
use rand::rngs::OsRng;
use rand::{CryptoRng, RngCore};
use sha2::{Digest, Sha256};
use zeroize::{Zeroize, Zeroizing};

use crate::error::{Error, Result};
use crate::rng_bridge::Rng010;

/// ML-DSA-65 açık anahtar uzunluğu (bayt).
pub const ML_DSA_65_PUBLIC_KEY_LEN: usize = 1952;
/// ML-DSA-65 imza uzunluğu (bayt).
pub const ML_DSA_65_SIGNATURE_LEN: usize = 3309;
/// Ed25519 açık anahtar uzunluğu (bayt).
pub const ED25519_PUBLIC_KEY_LEN: usize = 32;
/// Ed25519 imza uzunluğu (bayt).
pub const ED25519_SIGNATURE_LEN: usize = 64;
/// Birleşik imza açık anahtarı: Ed25519 + ML-DSA-65 (1984 bayt).
pub const SIGNER_PUBLIC_LEN: usize = ED25519_PUBLIC_KEY_LEN + ML_DSA_65_PUBLIC_KEY_LEN;
/// Gizli tohum uzunluğu: Ed25519 (32) + ML-DSA-65 (32).
pub const SIGNING_SEED_LEN: usize = 64;
/// İmza transcript özetinin uzunluğu (SHA-512).
pub const SIGNING_DIGEST_LEN: usize = 64;
/// Açık imza anahtarı metin öneki.
pub const SIGNER_PUBLIC_TEXT_PREFIX: &str = "sable-sign-pub-v1:";
const SIGNER_FINGERPRINT_DOMAIN: &[u8] = b"sable/v1/signer-fingerprint";

/// Bir gönderenin birleşik imza doğrulama anahtarı.
#[derive(Clone, PartialEq, Eq)]
pub struct SignerPublic {
    ed25519: [u8; ED25519_PUBLIC_KEY_LEN],
    ml_dsa: [u8; ML_DSA_65_PUBLIC_KEY_LEN],
}

impl fmt::Debug for SignerPublic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SignerPublic(#{}…)", &self.fingerprint_hex()[..16])
    }
}

impl subtle::ConstantTimeEq for SignerPublic {
    fn ct_eq(&self, other: &Self) -> subtle::Choice {
        self.ed25519.ct_eq(&other.ed25519) & self.ml_dsa.ct_eq(&other.ml_dsa)
    }
}

impl SignerPublic {
    /// Ham baytlardan (1984 bayt) doğrulama anahtarı oluşturur ve kodlamayı doğrular.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != SIGNER_PUBLIC_LEN {
            return Err(Error::Key(
                "imza açık anahtarı 32 + 1952 = 1984 bayt olmalı",
            ));
        }
        let mut ed25519 = [0u8; ED25519_PUBLIC_KEY_LEN];
        ed25519.copy_from_slice(&bytes[..ED25519_PUBLIC_KEY_LEN]);
        let mut ml_dsa = [0u8; ML_DSA_65_PUBLIC_KEY_LEN];
        ml_dsa.copy_from_slice(&bytes[ED25519_PUBLIC_KEY_LEN..]);

        let ed_vk = EdVerifyingKey::from_bytes(&ed25519)
            .map_err(|_| Error::Key("Ed25519 açık anahtarı geçersiz"))?;
        if ed_vk.is_weak() {
            return Err(Error::Key("Ed25519 açık anahtarı zayıf/küçük mertebeli"));
        }
        let encoded: MlEncodedVerifyingKey<MlDsa65> = ml_dsa
            .as_slice()
            .try_into()
            .map_err(|_| Error::Key("ML-DSA-65 açık anahtar uzunluğu geçersiz"))?;
        let _ = MlVerifyingKey::<MlDsa65>::decode(&encoded);

        Ok(Self { ed25519, ml_dsa })
    }

    /// Birleşik doğrulama anahtarının ham baytları.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(SIGNER_PUBLIC_LEN);
        out.extend_from_slice(&self.ed25519);
        out.extend_from_slice(&self.ml_dsa);
        out
    }

    /// Taşınabilir metin kodlaması: `sable-sign-pub-v1:<hex>`.
    pub fn encode_text(&self) -> String {
        format!(
            "{SIGNER_PUBLIC_TEXT_PREFIX}{}",
            hex::encode(self.to_bytes())
        )
    }

    /// Metin kodlamasını çözer.
    pub fn decode_text(text: &str) -> Result<Self> {
        let trimmed = text.trim();
        let body = trimmed
            .strip_prefix(SIGNER_PUBLIC_TEXT_PREFIX)
            .ok_or(Error::Key(
                "imza açık anahtarı 'sable-sign-pub-v1:' ile başlamalı",
            ))?;
        if body.chars().any(|c| c.is_whitespace()) {
            return Err(Error::Key("imza açık anahtarında boşluk olamaz"));
        }
        let raw = hex::decode(body)
            .map_err(|_| Error::Key("imza açık anahtarı hex kodlaması geçersiz"))?;
        Self::from_bytes(&raw)
    }

    /// Tam SHA-256 parmak izi: `SHA-256("sable/v1/signer-fingerprint" || 1984 bayt)`.
    pub fn fingerprint(&self) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(SIGNER_FINGERPRINT_DOMAIN);
        hasher.update(self.ed25519);
        hasher.update(self.ml_dsa);
        hasher.finalize().into()
    }

    /// Parmak izinin küçük hex gösterimi.
    pub fn fingerprint_hex(&self) -> String {
        hex::encode(self.fingerprint())
    }

    /// Verilen 64 baytlık transcript özeti için iki imzayı da doğrular.
    /// Her iki imza da geçerli olmalıdır.
    pub fn verify_digest(
        &self,
        digest: &[u8; SIGNING_DIGEST_LEN],
        ed25519_sig: &[u8; ED25519_SIGNATURE_LEN],
        ml_dsa_sig: &[u8; ML_DSA_65_SIGNATURE_LEN],
    ) -> Result<()> {
        let ed_vk = EdVerifyingKey::from_bytes(&self.ed25519)
            .map_err(|_| Error::Signature("Ed25519 doğrulama anahtarı geçersiz"))?;
        let ed_sig = EdSignature::from_bytes(ed25519_sig);
        ed_vk
            .verify_strict(digest, &ed_sig)
            .map_err(|_| Error::Signature("Ed25519 imzası geçersiz"))?;

        let encoded_vk: MlEncodedVerifyingKey<MlDsa65> = self
            .ml_dsa
            .as_slice()
            .try_into()
            .map_err(|_| Error::Signature("ML-DSA-65 doğrulama anahtarı uzunluğu geçersiz"))?;
        let ml_vk = MlVerifyingKey::<MlDsa65>::decode(&encoded_vk);

        let encoded_sig: MlEncodedSignature<MlDsa65> = ml_dsa_sig
            .as_slice()
            .try_into()
            .map_err(|_| Error::Signature("ML-DSA-65 imza uzunluğu geçersiz"))?;
        let ml_sig = MlSignature::<MlDsa65>::decode(&encoded_sig)
            .ok_or(Error::Signature("ML-DSA-65 imza kodlaması geçersiz"))?;
        ml_dsa::Verifier::verify(&ml_vk, digest, &ml_sig)
            .map_err(|_| Error::Signature("ML-DSA-65 imzası geçersiz"))?;
        Ok(())
    }
}

/// Bir imza işleminin ham çıktısı.
#[derive(Clone)]
pub struct Signatures {
    /// Ed25519 imzası (64 B).
    pub ed25519: [u8; ED25519_SIGNATURE_LEN],
    /// ML-DSA-65 imzası (3309 B).
    pub ml_dsa: [u8; ML_DSA_65_SIGNATURE_LEN],
}

impl fmt::Debug for Signatures {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Signatures")
            .field("ed25519_len", &self.ed25519.len())
            .field("ml_dsa_len", &self.ml_dsa.len())
            .finish()
    }
}

/// Gizli imza anahtarları: Ed25519 + ML-DSA-65.
///
/// `Debug` çıktısı gizli malzemeyi göstermez. Tohumlar dosyada yalnızca
/// parola korumalı kimlik (`.sdrk`) içinde v2 biçiminde saklanır.
pub struct SigningIdentity {
    ed25519: EdSigningKey,
    ml_dsa: MlSigningKey<MlDsa65>,
}

impl fmt::Debug for SigningIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "SigningIdentity(#{}…)",
            &self.public().fingerprint_hex()[..16]
        )
    }
}

impl SigningIdentity {
    /// İşletim sisteminin CSPRNG'siyle yeni imza anahtarları üretir.
    pub fn generate() -> Result<Self> {
        let mut rng = OsRng;
        Self::generate_with_rng(&mut rng)
    }

    /// Verilen kriptografik RNG ile yeni imza anahtarları üretir.
    pub fn generate_with_rng<R: RngCore + CryptoRng>(rng: &mut R) -> Result<Self> {
        let mut ed_seed = [0u8; 32];
        let mut ml_seed = [0u8; 32];
        rng.fill_bytes(&mut ed_seed);
        rng.fill_bytes(&mut ml_seed);
        let result = Self::from_seeds(&ed_seed, &ml_seed);
        ed_seed.zeroize();
        ml_seed.zeroize();
        result
    }

    /// 64 baytlık gizli tohumdan (`ed25519_seed || ml_dsa_seed`) anahtarları kurar.
    pub fn from_seed_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != SIGNING_SEED_LEN {
            return Err(Error::Key("imza tohumu 64 bayt olmalı"));
        }
        let mut ed_seed = [0u8; 32];
        let mut ml_seed = [0u8; 32];
        ed_seed.copy_from_slice(&bytes[..32]);
        ml_seed.copy_from_slice(&bytes[32..]);
        let result = Self::from_seeds(&ed_seed, &ml_seed);
        ed_seed.zeroize();
        ml_seed.zeroize();
        result
    }

    fn from_seeds(ed_seed: &[u8; 32], ml_seed: &[u8; 32]) -> Result<Self> {
        let ed25519 = EdSigningKey::from_bytes(ed_seed);
        let mut seed: ml_dsa::Seed = ml_seed
            .as_slice()
            .try_into()
            .map_err(|_| Error::Key("ML-DSA-65 tohumu 32 bayt olmalı"))?;
        let ml_dsa = MlSigningKey::<MlDsa65>::from_seed(&seed);
        seed.zeroize();
        Ok(Self { ed25519, ml_dsa })
    }

    /// Gizli tohum baytları (64 B), `Zeroizing` olarak döner.
    pub fn to_seed_bytes(&self) -> Zeroizing<Vec<u8>> {
        let mut out = Zeroizing::new(Vec::with_capacity(SIGNING_SEED_LEN));
        let mut ed_seed = self.ed25519.to_bytes();
        out.extend_from_slice(&ed_seed);
        ed_seed.zeroize();
        let mut ml_seed = self.ml_dsa.to_seed();
        out.extend_from_slice(ml_seed.as_slice());
        ml_seed.zeroize();
        out
    }

    /// İmza doğrulama için birleşik açık anahtar.
    pub fn public(&self) -> SignerPublic {
        let mut ed25519 = [0u8; ED25519_PUBLIC_KEY_LEN];
        ed25519.copy_from_slice(self.ed25519.verifying_key().as_bytes());
        let encoded_vk = self.ml_dsa.verifying_key().encode();
        let mut ml_dsa = [0u8; ML_DSA_65_PUBLIC_KEY_LEN];
        ml_dsa.copy_from_slice(encoded_vk.as_slice());
        SignerPublic { ed25519, ml_dsa }
    }

    /// Verilen 64 baytlık transcript özetini iki algoritmayla da imzalar.
    ///
    /// ML-DSA-65, FIPS 204 varsayılanı olan hedged (rastgeleleştirilmiş)
    /// varyantla imzalanır; Ed25519 ise RFC 8032 gereği deterministiktir.
    pub fn sign_digest(&self, digest: &[u8; SIGNING_DIGEST_LEN]) -> Result<Signatures> {
        let mut os_rng = OsRng;
        self.sign_digest_with_rng(digest, &mut os_rng)
    }

    /// [`sign_digest`] gibi çalışır ancak ML-DSA rastgeleliğini çağıranın
    /// kriptografik RNG'sinden alır; seeded RNG ile deterministik (KAT/üretilebilir)
    /// konteynerler, OsRng ile hedged konteynerler üretir.
    pub(crate) fn sign_digest_with_rng(
        &self,
        digest: &[u8; SIGNING_DIGEST_LEN],
        rng: &mut (impl rand::RngCore + rand::CryptoRng),
    ) -> Result<Signatures> {
        let ed_sig = ed25519_dalek::Signer::try_sign(&self.ed25519, digest)
            .map_err(|_| Error::Signature("Ed25519 imzalama başarısız"))?;
        // FIPS 204 varsayılanı hedged imzalamadır; fault-injection dayanıklılığı
        // için rastgeleleştirilmiş varyant kullanılır. Deterministik varyant
        // yalnızca ACVP test vektörleri için tests/acvp.rs'de kullanılır.
        let expanded = self.ml_dsa.expanded_key();
        let mut bridge = Rng010(rng);
        let ml_sig =
            ml_dsa::signature::RandomizedSigner::try_sign_with_rng(expanded, &mut bridge, digest)
                .map_err(|_| Error::Signature("ML-DSA-65 imzalama başarısız"))?;
        let ml_encoded = ml_sig.encode();
        let mut ml_dsa = [0u8; ML_DSA_65_SIGNATURE_LEN];
        if ml_encoded.len() != ML_DSA_65_SIGNATURE_LEN {
            return Err(Error::Crypto("ML-DSA-65 imza uzunluğu beklenmedik"));
        }
        ml_dsa.copy_from_slice(ml_encoded.as_slice());
        Ok(Signatures {
            ed25519: ed_sig.to_bytes(),
            ml_dsa,
        })
    }
}

/// Bir imza açık anahtarı dosyasındaki metni okur.
pub fn read_signer_public_file(path: &std::path::Path) -> Result<SignerPublic> {
    let file = std::fs::File::open(path)?;
    let mut text = String::new();
    std::io::Read::take(file, 16 * 1024).read_to_string(&mut text)?;
    SignerPublic::decode_text(&text)
}

/// Bir imza açık anahtarı dosyasını (`sable-sign-pub-v1:...`) atomik olarak,
/// mevcut bir dosyanın üzerine yazmadan yazar.
pub fn write_signer_public_file(path: &std::path::Path, public: &SignerPublic) -> Result<()> {
    use std::io::Write;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    let mut tmp = tempfile::Builder::new()
        .prefix(".sable-sigpub-")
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signer_keys_roundtrip_and_sign_verify() {
        let signing = SigningIdentity::generate().unwrap();
        let public = signing.public();
        assert_eq!(public.to_bytes().len(), SIGNER_PUBLIC_LEN);
        assert_eq!(
            public.encode_text().len(),
            SIGNER_PUBLIC_TEXT_PREFIX.len() + SIGNER_PUBLIC_LEN * 2
        );
        let parsed = SignerPublic::decode_text(&format!("  {}\n", public.encode_text())).unwrap();
        assert_eq!(parsed, public);
        assert_eq!(public.fingerprint_hex().len(), 64);

        let seeds = signing.to_seed_bytes();
        assert_eq!(seeds.len(), SIGNING_SEED_LEN);
        let restored = SigningIdentity::from_seed_bytes(&seeds).unwrap();
        assert_eq!(restored.public(), public);

        let digest = [0x5Au8; SIGNING_DIGEST_LEN];
        let sig = signing.sign_digest(&digest).unwrap();
        public
            .verify_digest(&digest, &sig.ed25519, &sig.ml_dsa)
            .unwrap();
        let mut wrong = digest;
        wrong[0] ^= 1;
        assert!(public
            .verify_digest(&wrong, &sig.ed25519, &sig.ml_dsa)
            .is_err());
        let mut bad_ed = sig.ed25519;
        bad_ed[0] ^= 1;
        assert!(public.verify_digest(&digest, &bad_ed, &sig.ml_dsa).is_err());
        let mut bad_ml = sig.ml_dsa;
        bad_ml[0] ^= 1;
        assert!(public
            .verify_digest(&digest, &sig.ed25519, &bad_ml)
            .is_err());
        assert!(SignerPublic::decode_text("sable-sign-pub-v1:zz").is_err());
        // Ed25519 identity noktası (küçük mertebeli) açık anahtar olarak reddedilmeli.
        let mut weak = vec![0u8; SIGNER_PUBLIC_LEN];
        weak[0] = 1;
        assert!(matches!(
            SignerPublic::from_bytes(&weak),
            Err(Error::Key(_))
        ));

        // Signer public-key writer must not overwrite an existing file.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("signer.sigpub");
        write_signer_public_file(&path, &public).unwrap();
        let before = std::fs::read(&path).unwrap();
        assert!(matches!(
            write_signer_public_file(&path, &public),
            Err(Error::Io(_))
        ));
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[test]
    fn signing_key_sizes_are_stable() {
        assert_eq!(ED25519_SIGNATURE_LEN, 64);
        assert_eq!(ML_DSA_65_PUBLIC_KEY_LEN, 1952);
        assert_eq!(ML_DSA_65_SIGNATURE_LEN, 3309);
        assert_eq!(SIGNER_PUBLIC_LEN, 1984);
    }
}
