//! Classical-only SSH Ed25519 recipient support for the explicit `X25519-SSH` suite.
//!
//! An OpenSSH `ssh-ed25519` key is converted to X25519 for Diffie-Hellman.
//! **This path is not post-quantum and does not use ML-KEM**: an Ed25519 SSH key
//! has no ML-KEM secret half. Containers encrypted to an SSH recipient use suite 2
//! and are labelled classical-only by the CLI. Sender signatures (if requested)
//! remain the normal hybrid Ed25519 + ML-DSA-65 v2 footer.

use ed25519_dalek::{SigningKey, VerifyingKey};
use ssh_key::{PrivateKey, PublicKey};
use x25519_dalek::{PublicKey as XPublicKey, StaticSecret};

use crate::error::{Error, Result};
use crate::identity::RecipientPublic;

/// A prepared SSH Ed25519 decryption key: its converted X25519 secret and the
/// matching classical SSH recipient marker.
pub struct SshKey {
    secret: StaticSecret,
    recipient: RecipientPublic,
}

impl SshKey {
    pub(crate) fn recipient(&self) -> &RecipientPublic {
        &self.recipient
    }

    pub(crate) fn secret(&self) -> &StaticSecret {
        &self.secret
    }
}

/// Parses an OpenSSH `ssh-ed25519 AAAA…` public key line and converts it to the
/// classical X25519 recipient marker.
pub fn recipient_from_openssh_public(text: &str) -> Result<RecipientPublic> {
    let key = PublicKey::from_openssh(text.trim())
        .map_err(|_| Error::Key("SSH açık anahtarı geçerli bir OpenSSH anahtarı değil"))?;
    if !key.algorithm().is_ed25519() {
        return Err(Error::Key(
            "yalnız ssh-ed25519 açık anahtarları destekleniyor (RSA/ECDSA değil)",
        ));
    }
    let public = key
        .key_data()
        .ed25519()
        .ok_or(Error::Key("SSH Ed25519 açık anahtarı okunamadı"))?;
    let verifying = VerifyingKey::try_from(public)
        .map_err(|_| Error::Key("SSH Ed25519 açık anahtarı geçersiz eğri noktası"))?;
    let x25519 = verifying.to_montgomery().to_bytes();
    Ok(RecipientPublic::from_ssh_x25519(x25519))
}

/// Parses an OpenSSH Ed25519 private key (optionally passphrase-encrypted) and
/// derives the matching X25519 decryption key.
pub fn key_from_openssh_private(text: &str, passphrase: Option<&str>) -> Result<SshKey> {
    let mut key = PrivateKey::from_openssh(text)
        .map_err(|_| Error::Key("SSH gizli anahtarı geçerli bir OpenSSH anahtarı değil"))?;
    if key.is_encrypted() {
        let password = passphrase.ok_or(Error::Passphrase(
            "SSH gizli anahtarı parola korumalı; --passphrase-file veya etkileşimli parola gerekli",
        ))?;
        key = key.decrypt(password.as_bytes()).map_err(|_| {
            Error::Passphrase("SSH gizli anahtarı açılamadı (parola yanlış veya dosya bozuk)")
        })?;
    }
    if !key.algorithm().is_ed25519() {
        return Err(Error::Key(
            "yalnız ssh-ed25519 gizli anahtarları destekleniyor (RSA/ECDSA değil)",
        ));
    }
    let keypair = key
        .key_data()
        .ed25519()
        .ok_or(Error::Key("SSH Ed25519 gizli anahtarı okunamadı"))?;
    // ed25519-dalek derives the X25519 scalar from the seed exactly as described
    // by its `to_scalar_bytes` contract; the matching X25519 public key is
    // `verifying_key.to_montgomery()`.
    let signing = SigningKey::from_bytes(keypair.private.as_ref());
    let secret = StaticSecret::from(signing.to_scalar_bytes());
    let recipient = RecipientPublic::from_ssh_x25519(XPublicKey::from(&secret).to_bytes());
    Ok(SshKey { secret, recipient })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::{
        decrypt_ssh_with_info, encrypt_with_rng, inspect, SUITE_X25519_SSH_ED25519_AES256GCM,
    };
    use crate::rng_bridge::os_rng;
    use ssh_key::private::{Ed25519Keypair, Ed25519PrivateKey};
    use ssh_key::public::Ed25519PublicKey;
    use std::io::Cursor;

    /// Builds a throwaway OpenSSH Ed25519 key pair in memory; no private key
    /// fixture is stored in the repository.
    fn test_ssh_keys() -> (String, String) {
        let seed = [7u8; 32];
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
    fn public_conversion_matches_private_conversion() {
        let (private, public) = test_ssh_keys();
        let from_public = recipient_from_openssh_public(&public).unwrap();
        let from_private = key_from_openssh_private(&private, None).unwrap();
        assert_eq!(
            from_public.recipient_id(),
            from_private.recipient().recipient_id()
        );
        assert!(from_public.is_ssh_classical());
    }

    #[test]
    fn ssh_recipient_roundtrip_uses_classical_suite() {
        let (private, public) = test_ssh_keys();
        let recipient2 = recipient_from_openssh_public(&public).unwrap();
        let ssh_key = key_from_openssh_private(&private, None).unwrap();
        let mut rng = os_rng();
        let plaintext = b"ssh classical roundtrip";
        let mut ciphertext = Vec::new();
        encrypt_with_rng(
            &mut &plaintext[..],
            &mut ciphertext,
            &[recipient2],
            &mut rng,
        )
        .unwrap();
        let mut cur = Cursor::new(&ciphertext);
        let header = inspect(&mut cur).unwrap();
        assert_eq!(header.suite, SUITE_X25519_SSH_ED25519_AES256GCM);
        let mut recovered = Vec::new();
        decrypt_ssh_with_info(&mut Cursor::new(&ciphertext), &mut recovered, &ssh_key).unwrap();
        assert_eq!(recovered, plaintext);
    }
}
