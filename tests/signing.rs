//! v0.2: hibrit gönderen imzası (Ed25519 + ML-DSA-65) ve v2 konteyner testleri.

use sable::container::{
    decrypt_with_info, encrypt, encrypt_signed, inspect, verify_signature, CHUNK_SIZE,
    SIGNATURE_FOOTER_LEN, SIGNED_FORMAT_VERSION,
};
use sable::decrypt_checked;
use sable::error::Error;
use sable::identity::Identity;
use sable::signing::{SigningIdentity, SIGNING_DIGEST_LEN};

fn plaintext(len: usize) -> Vec<u8> {
    (0..len).map(|i| ((i * 37 + 11) % 251) as u8).collect()
}

#[test]
fn signed_roundtrip_boundaries_and_signer_info() {
    let alice = Identity::generate().unwrap();
    let bob = Identity::generate().unwrap();
    let carol = Identity::generate().unwrap();
    let signer = alice
        .signing_identity()
        .expect("v2 kimlik imza anahtarı içerir");
    let signer_public = alice.signer_public().unwrap();

    for len in [
        0usize,
        1,
        1000,
        CHUNK_SIZE as usize - 1,
        CHUNK_SIZE as usize,
        CHUNK_SIZE as usize + 1,
        2 * CHUNK_SIZE as usize + 123,
    ] {
        let data = plaintext(len);
        let recipients = vec![bob.recipient_public(), carol.recipient_public()];
        let mut container = Vec::new();
        encrypt_signed(&mut &data[..], &mut container, &recipients, signer).unwrap();
        assert_eq!(&container[..4], b"SBLE");
        assert_eq!(
            u16::from_le_bytes([container[4], container[5]]),
            SIGNED_FORMAT_VERSION
        );
        let chunk_count = len.max(1).div_ceil(CHUNK_SIZE as usize);
        assert_eq!(
            container.len(),
            39 + 2 * 1196 + len + chunk_count * 21 + SIGNATURE_FOOTER_LEN
        );
        let header = inspect(&mut &container[..]).unwrap();
        assert_eq!(header.version, 2);
        assert_eq!(header.recipients.len(), 2);
        assert_eq!(
            verify_signature(&mut &container[..]).unwrap(),
            signer_public
        );

        for recipient in [&bob, &carol] {
            let mut plain = Vec::new();
            let info = decrypt_with_info(&mut &container[..], &mut plain, recipient).unwrap();
            assert_eq!(plain, data);
            assert_eq!(info.format_version, 2);
            assert_eq!(info.signer.as_ref(), Some(&signer_public));
        }
    }
}

#[test]
fn unsigned_container_has_no_signer() {
    let alice = Identity::generate().unwrap();
    let data = b"v1 uyumlu imzasiz konteyner";
    let mut container = Vec::new();
    encrypt(&mut &data[..], &mut container, &[alice.recipient_public()]).unwrap();
    let mut plain = Vec::new();
    let info = decrypt_with_info(&mut &container[..], &mut plain, &alice).unwrap();
    assert_eq!(plain, data);
    assert_eq!(info.format_version, 1);
    assert!(info.signer.is_none());
    assert!(matches!(
        verify_signature(&mut &container[..]),
        Err(Error::Signature(_))
    ));
}

#[test]
fn signed_container_rejects_tampering_in_header_frames_and_footer() {
    let alice = Identity::generate().unwrap();
    let data = plaintext(70_000);
    let signer = alice.signing_identity().unwrap();
    let mut container = Vec::new();
    encrypt_signed(
        &mut &data[..],
        &mut container,
        &[alice.recipient_public()],
        signer,
    )
    .unwrap();
    let header_len = 39 + 1196;
    let footer_start = container.len() - SIGNATURE_FOOTER_LEN;

    // Başlık içindeki bir bayt (AAD/anahtar sarması kırılır).
    let mut bad = container.clone();
    bad[header_len + 100] ^= 1;
    assert!(decrypt_with_info(&mut &bad[..], &mut Vec::new(), &alice).is_err());

    // Şifreli gövdedeki bir bayt (AEAD).
    let mut bad = container.clone();
    bad[header_len + 5 + 100] ^= 1;
    assert!(matches!(
        decrypt_with_info(&mut &bad[..], &mut Vec::new(), &alice),
        Err(Error::Authentication) | Err(Error::Signature(_))
    ));

    // Footer sihir / sürüm / suite alanları.
    let mut bad = container.clone();
    bad[footer_start] ^= 1;
    assert!(matches!(
        decrypt_with_info(&mut &bad[..], &mut Vec::new(), &alice),
        Err(Error::Format(_))
    ));
    let mut bad = container.clone();
    bad[footer_start + 4] ^= 1;
    assert!(matches!(
        decrypt_with_info(&mut &bad[..], &mut Vec::new(), &alice),
        Err(Error::Unsupported(_))
    ));
    let mut bad = container.clone();
    bad[footer_start + 6] ^= 1;
    assert!(matches!(
        decrypt_with_info(&mut &bad[..], &mut Vec::new(), &alice),
        Err(Error::Unsupported(_))
    ));

    // Ed25519 açık anahtarı / imzası ve ML-DSA-65 imzası ayrı ayrı bozulur.
    for offset in [
        footer_start + 8,
        footer_start + 8 + 32,    // ML-DSA-65 açık anahtarı
        footer_start + 1992,      // Ed25519 imzası
        footer_start + 1992 + 64, // ML-DSA-65 imzası
        container.len() - 1,
    ] {
        let mut bad = container.clone();
        bad[offset] ^= 1;
        match decrypt_with_info(&mut &bad[..], &mut Vec::new(), &alice) {
            Err(Error::Signature(_)) => {}
            other => panic!("imza bölgesi bozulunca Signature hatası beklenirdi: {other:?}"),
        }
    }

    // Kesilmiş footer ve footer sonrası fazladan veri.
    let mut bad = container.clone();
    bad.pop();
    assert!(matches!(
        decrypt_with_info(&mut &bad[..], &mut Vec::new(), &alice),
        Err(Error::Format(_))
    ));
    let mut bad = container.clone();
    bad.push(0);
    assert!(matches!(
        decrypt_with_info(&mut &bad[..], &mut Vec::new(), &alice),
        Err(Error::Format(_))
    ));

    // Tam metin hâlâ geçerli.
    let mut plain = Vec::new();
    let info = decrypt_with_info(&mut &container[..], &mut plain, &alice).unwrap();
    assert_eq!(plain, data);
    assert!(info.signer.is_some());
}

#[test]
fn decrypt_checked_rejects_bad_signature_without_plaintext() {
    // B-007: imza doğrulanmadan düz metin yayınlanmamalıdır. İmza bölgesinde
    // tek bayt bozulmuş v2 konteynerde `decrypt_checked` önce imzayı doğrular,
    // Error::Signature döner ve çıktıya hiçbir bayt yazmaz.
    let alice = Identity::generate().unwrap();
    let data = plaintext(70_000);
    let signer = alice.signing_identity().unwrap();
    let mut container = Vec::new();
    encrypt_signed(
        &mut &data[..],
        &mut container,
        &[alice.recipient_public()],
        signer,
    )
    .unwrap();

    // Footer: 1992 bayt önek + 64 bayt Ed25519 imzası + 3309 bayt ML-DSA-65.
    // Ed25519 imza baytlarından birini değiştir.
    let footer_start = container.len() - SIGNATURE_FOOTER_LEN;
    container[footer_start + 1992] ^= 1;

    let mut out = Vec::new();
    let result = decrypt_checked(
        &mut std::io::Cursor::new(container.as_slice()),
        &mut out,
        &alice,
    );
    assert!(
        matches!(&result, Err(Error::Signature(_))),
        "bozuk imza Signature hatası üretmeli, dönen: {result:?}"
    );
    assert!(
        out.is_empty(),
        "geçersiz imzada hiç düz metin yayınlanmamalı"
    );
}

#[test]
fn decrypt_checked_decrypts_signed_and_unsigned() {
    let alice = Identity::generate().unwrap();
    let data = plaintext(70_000);

    // v2 imzalı: tam düz metin ve doğrulanmış gönderen bilgisi.
    let signer = alice.signing_identity().unwrap();
    let signer_public = alice.signer_public().unwrap();
    let mut v2 = Vec::new();
    encrypt_signed(&mut &data[..], &mut v2, &[alice.recipient_public()], signer).unwrap();
    let mut plain = Vec::new();
    let info =
        decrypt_checked(&mut std::io::Cursor::new(v2.as_slice()), &mut plain, &alice).unwrap();
    assert_eq!(plain, data);
    assert_eq!(info.format_version, SIGNED_FORMAT_VERSION);
    assert_eq!(info.signer.as_ref(), Some(&signer_public));

    // v1 imzasız: tam düz metin, imzalayan yok.
    let mut v1 = Vec::new();
    encrypt(&mut &data[..], &mut v1, &[alice.recipient_public()]).unwrap();
    let mut plain = Vec::new();
    let info =
        decrypt_checked(&mut std::io::Cursor::new(v1.as_slice()), &mut plain, &alice).unwrap();
    assert_eq!(plain, data);
    assert_eq!(info.format_version, 1);
    assert!(info.signer.is_none());
}

#[test]
fn signatures_are_randomized() {
    // B-027: ML-DSA-65, FIPS 204 varsayılanı olan hedged (rastgeleleştirilmiş)
    // varyantla imzalanır. Aynı özet için üretilen iki imza farklı olmalıdır;
    // deterministik varyant olsaydı birebir aynı olurdu. (Ed25519, RFC 8032
    // gereği deterministiktir; bu test ML-DSA bileşenini denetler.)
    let signing = SigningIdentity::generate().unwrap();
    let public = signing.public();

    let digest = [0x42u8; SIGNING_DIGEST_LEN];
    let sig1 = signing.sign_digest(&digest).unwrap();
    let sig2 = signing.sign_digest(&digest).unwrap();
    assert_ne!(
        sig1.ml_dsa, sig2.ml_dsa,
        "aynı özet için ML-DSA imzaları farklı olmalı"
    );

    public
        .verify_digest(&digest, &sig1.ed25519, &sig1.ml_dsa)
        .unwrap();
    public
        .verify_digest(&digest, &sig2.ed25519, &sig2.ml_dsa)
        .unwrap();
}
