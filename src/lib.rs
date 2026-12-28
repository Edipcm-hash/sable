//! # Sable
//!
//! Kuantum sonrası çağ için hibrit dosya şifreleme **beta sürümü**.
//!
//! Sable, kendi kriptografik primitifini icat etmez. Standart primitiflerin
//! olgun Rust kriptografi kütüphanelerindeki uygulamalarını birleştirir.
//! Kullandığımız kütüphanelerin ve bu birleştirmenin bağımsız denetimi
//! yoktur; ayrıntılar için README ve tehdit modeline bakın:
//!
//! * Anahtar kapsülleme: **X25519 + ML-KEM-768** hibrit KEM (FIPS 203 ML-KEM)
//! * Anahtar türetme: **HKDF-SHA-256**
//! * İçerik şifreleme: **AES-256-GCM** (AEAD), 64 KiB parçalı akış
//! * Kimlik dosyası: **Argon2id + AES-256-GCM**
//!
//! > **UYARI:** Bu sürüm bir beta'dır; bağımsız denetimden
//! > geçmemiştir ve üretimde gerçek sırları korumak için kullanılmamalıdır.
//! > Ayrıntılar için `README.md` ve `docs/THREAT_MODEL.md` dosyalarına bakın.
//!
//! ## Üst düzey API
//!
//! ```
//! use sable::{decrypt, encrypt, Identity};
//!
//! let alice = Identity::generate().expect("kimlik");
//! let recipient = alice.recipient_public();
//!
//! let plaintext = b"merhaba kuantum sonrasi dunya";
//! let mut ciphertext = Vec::new();
//! encrypt(&mut &plaintext[..], &mut ciphertext, &[recipient]).expect("şifrele");
//!
//! let mut recovered = Vec::new();
//! decrypt(&mut &ciphertext[..], &mut recovered, &alice).expect("çöz");
//! assert_eq!(recovered, plaintext);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod age;
pub mod armor;
pub mod container;
pub mod error;
pub mod identity;
mod mem;
pub mod openpgp;
pub mod recovery;
mod rng_bridge;
pub mod signing;
pub mod ssh;
pub mod tpm;
#[cfg(windows)]
/// internal: Windows ACL sertleştirme yardımcıları (CLI bin crate'iyle paylaşılır).
pub mod winacl;

pub use container::{
    decrypt, decrypt_checked, decrypt_ssh_with_info, decrypt_with_info, encrypt, encrypt_signed,
    encrypt_signed_with_rng, encrypt_with_rng, inspect, DecryptionInfo, HeaderInfo,
    RecipientSummary, CHUNK_SIZE, FORMAT_VERSION, MAX_RECIPIENTS, SIGNATURE_FOOTER_LEN,
    SIGNED_FORMAT_VERSION, SUITE_HYBRID_X25519_MLKEM768_AES256GCM,
    SUITE_X25519_SSH_ED25519_AES256GCM,
};
pub use error::{Error, Result};
pub use identity::{
    inspect_identity_file, open_identity, read_identity_file, read_public_key_file, seal_identity,
    write_identity_file, write_public_key_file, Identity, IdentityFileParams, IdentityFileSummary,
    RecipientPublic, RECIPIENT_ID_LEN, RECIPIENT_PUBLIC_LEN,
};
pub use signing::{
    read_signer_public_file, write_signer_public_file, Signatures, SignerPublic, SigningIdentity,
    SIGNER_PUBLIC_LEN, SIGNING_SEED_LEN,
};

/// Ürünün okunabilir adı.
pub const PRODUCT_NAME: &str = "Sable";
/// Kütüphane sürümü.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// Keep the AES round-key zeroization guarantee explicit: removing the `zeroize`
// feature forwarding must fail the build rather than silently weaken memory hygiene.
const _: fn() = || {
    fn assert_zeroize_on_drop<T: zeroize::ZeroizeOnDrop>() {}
    assert_zeroize_on_drop::<aes::Aes256>();
    assert_zeroize_on_drop::<sha2::Sha256>();
    assert_zeroize_on_drop::<sha2::Sha512>();
    assert_zeroize_on_drop::<sha2::block_api::Sha256VarCore>();
    assert_zeroize_on_drop::<sha2::block_api::Sha512VarCore>();
};
