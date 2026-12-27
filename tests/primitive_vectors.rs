//! Sable'ın dayandığı kriptografik primitifler için bağımsız dış test
//! vektörleri (known-answer tests).
//!
//! Bu vektörler Sable kodundan değil, doğrudan RFC'lerden ve NIST/GCM
//! spesifikasyonundan alınmıştır. Amaç: bağımlı kriptografi kütüphanelerinin
//! davranışının standart referans uygulamalarla birebir örtüştüğünü kanıtlamak
//! (B-002 kapanışı). Vektör değerleri RFC metinlerinden doğrulanmıştır:
//! RFC 5869 (HKDF), RFC 7748 §5.2 (X25519), RFC 8032 §7.1 (Ed25519),
//! RFC 9106 §5.3 (Argon2id) ve McGrew-Viega/NIST SP 800-38D Ek B (AES-GCM).

use aes_gcm::aead::inout::InOutBuf;
use aes_gcm::aead::{AeadInOut, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{Algorithm, Argon2, AssociatedData, Params, ParamsBuilder, Version};
use ed25519_dalek::{Signature as EdSignature, VerifyingKey as EdVerifyingKey};
use hkdf::Hkdf;
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};

fn hex_bytes<const N: usize>(hex_str: &str) -> [u8; N] {
    let bytes = hex::decode(hex_str).expect("test vektörü geçerli hex olmalı");
    bytes
        .try_into()
        .unwrap_or_else(|_| panic!("test vektörü {N} bayt olmalı"))
}

struct HkdfCase {
    name: &'static str,
    ikm: &'static str,
    /// `None`: RFC 5869 "salt not provided" durumu (A.3); sonuç boş tuz ile aynıdır.
    salt: Option<&'static str>,
    info: &'static str,
    okm: &'static str,
}

#[test]
fn hkdf_sha256_rfc5869_test_cases_1_2_3() {
    let cases = [
        HkdfCase {
            name: "A.1 (temel)",
            ikm: "0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b",
            salt: Some("000102030405060708090a0b0c"),
            info: "f0f1f2f3f4f5f6f7f8f9",
            okm: "3cb25f25faacd57a90434f64d0362f2a\
                  2d2d0a90cf1a5a4c5db02d56ecc4c5bf\
                  34007208d5b887185865",
        },
        HkdfCase {
            name: "A.2 (uzun girdi/çıktı)",
            ikm: "000102030405060708090a0b0c0d0e0f\
                  101112131415161718191a1b1c1d1e1f\
                  202122232425262728292a2b2c2d2e2f\
                  303132333435363738393a3b3c3d3e3f\
                  404142434445464748494a4b4c4d4e4f",
            salt: Some(
                "606162636465666768696a6b6c6d6e6f\
                 707172737475767778797a7b7c7d7e7f\
                 808182838485868788898a8b8c8d8e8f\
                 909192939495969798999a9b9c9d9e9f\
                 a0a1a2a3a4a5a6a7a8a9aaabacadaeaf",
            ),
            info: "b0b1b2b3b4b5b6b7b8b9babbbcbdbebf\
                   c0c1c2c3c4c5c6c7c8c9cacbcccdcecf\
                   d0d1d2d3d4d5d6d7d8d9dadbdcdddedf\
                   e0e1e2e3e4e5e6e7e8e9eaebecedeeef\
                   f0f1f2f3f4f5f6f7f8f9fafbfcfdfeff",
            okm: "b11e398dc80327a1c8e7f78c596a4934\
                  4f012eda2d4efad8a050cc4c19afa97c\
                  59045a99cac7827271cb41c65e590e09\
                  da3275600c2f09b8367793a9aca3db71\
                  cc30c58179ec3e87c14c01d5c1f3434f\
                  1d87",
        },
        HkdfCase {
            name: "A.3 (boş tuz/info)",
            ikm: "0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b",
            salt: None,
            info: "",
            okm: "8da4e775a563c18f715f802a063c5a31\
                  b8a11f5c5ee1879ec3454e5f3c738d2d\
                  9d201395faa4b61a96c8",
        },
    ];

    for case in cases {
        let ikm = hex::decode(case.ikm).expect("IKM hex geçersiz");
        let salt = case.salt.map(|s| hex::decode(s).expect("tuz hex geçersiz"));
        let info = hex::decode(case.info).expect("info hex geçersiz");
        let expected = hex::decode(case.okm).expect("OKM hex geçersiz");

        let hkdf = Hkdf::<Sha256>::new(salt.as_deref(), &ikm);
        let mut okm = vec![0u8; expected.len()];
        hkdf.expand(&info, &mut okm)
            .expect("HKDF genişletme başarısız");
        assert_eq!(okm, expected, "RFC 5869 test {}", case.name);
    }
}

#[test]
fn x25519_rfc7748_section_5_2_vector() {
    let alice_sk = StaticSecret::from(hex_bytes::<32>(
        "77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a",
    ));
    let alice_pk = PublicKey::from(&alice_sk);
    assert_eq!(
        hex::encode(alice_pk.to_bytes()),
        "8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a",
        "Alice açık anahtarı RFC 7748 §5.2 ile eşleşmeli"
    );

    let bob_sk = StaticSecret::from(hex_bytes::<32>(
        "5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb",
    ));
    let bob_pk = PublicKey::from(&bob_sk);
    assert_eq!(
        hex::encode(bob_pk.to_bytes()),
        "de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f",
        "Bob açık anahtarı RFC 7748 §5.2 ile eşleşmeli"
    );

    let bob_pk = PublicKey::from(hex_bytes::<32>(
        "de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f",
    ));
    let shared = alice_sk.diffie_hellman(&bob_pk);
    assert_eq!(
        hex::encode(shared.to_bytes()),
        "4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742",
        "paylaşılan sır RFC 7748 §5.2 ile eşleşmeli"
    );

    // Bob tarafından da aynı paylaşılan sır elde edilmeli.
    let alice_pk = PublicKey::from(hex_bytes::<32>(
        "8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a",
    ));
    let shared_bob = bob_sk.diffie_hellman(&alice_pk);
    assert_eq!(
        hex::encode(shared_bob.to_bytes()),
        hex::encode(shared.to_bytes())
    );
}

#[test]
fn ed25519_rfc8032_section_7_1_test_1() {
    let pk = hex_bytes::<32>("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
    let sig = hex_bytes::<64>(
        "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555\
         fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
    );

    let verifying = EdVerifyingKey::from_bytes(&pk).expect("RFC 8032 açık anahtarı geçerli olmalı");
    let signature = EdSignature::from_bytes(&sig);
    verifying
        .verify_strict(b"", &signature)
        .expect("RFC 8032 TEST 1 imzası doğrulanmalı");

    // Tek bit bozulmuş imza reddedilmeli.
    let mut bad = sig;
    bad[0] ^= 0x01;
    let bad_signature = EdSignature::from_bytes(&bad);
    assert!(
        verifying.verify_strict(b"", &bad_signature).is_err(),
        "bozulmuş imza reddedilmeli"
    );
}

#[test]
fn argon2id_rfc9106_section_5_3_vector() {
    // RFC 9106 §5.3 (Argon2id, sürüm 0x13): m = 32 KiB, t = 3, p = 4,
    // etiket 32 bayt. RFC vektörü isteğe bağlı secret (K) ve associated data (X)
    // içerir; bu yüzden `new_with_secret` + `ParamsBuilder::data` kullanılır.
    let params = ParamsBuilder::new()
        .m_cost(32)
        .t_cost(3)
        .p_cost(4)
        .output_len(32)
        .data(AssociatedData::new(&[0x04; 12]).expect("AD uzunluğu geçerli"))
        .build()
        .expect("RFC 9106 parametreleri geçerli olmalı");
    let argon = Argon2::new_with_secret(&[0x03; 8], Algorithm::Argon2id, Version::V0x13, params)
        .expect("secret uzunluğu geçerli olmalı");

    let mut out = [0u8; 32];
    argon
        .hash_password_into(&[0x01; 32], &[0x02; 16], &mut out)
        .expect("Argon2id hesaplama başarısız");
    assert_eq!(
        hex::encode(out),
        "0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659",
        "Argon2id etiketi RFC 9106 §5.3 ile eşleşmeli"
    );
}

#[test]
fn argon2id_reference_implementation_vector_without_secret_or_ad() {
    // phc-winner-argon2 referans uygulaması src/test.c (v0x13): Argon2id,
    // t=2, m=2^16 KiB, p=1, "password"/"somesalt". Secret ve AD içermeyen düz
    // `Params::new` + `Argon2::new` + `hash_password_into` yolunu kapsar.
    let params = Params::new(65536, 2, 1, Some(32)).expect("parametreler geçerli olmalı");
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut out = [0u8; 32];
    argon
        .hash_password_into(b"password", b"somesalt", &mut out)
        .expect("Argon2id hesaplama başarısız");
    assert_eq!(
        hex::encode(out),
        "09316115d5cf24ed5a15a31a3ba326e5cf32edc24702987c02b6566f61913cf7",
        "Argon2id etiketi referans test.c ile eşleşmeli"
    );
}

#[test]
fn aes256_gcm_mcgrew_viega_test_cases_16_and_17() {
    // McGrew-Viega / NIST SP 800-38D Ek B: 256 bit sıfır anahtar, 96 bit sıfır
    // nonce, boş AAD.
    let key = [0u8; 32];
    let nonce = Nonce::from([0u8; 12]);
    let cipher = Aes256Gcm::new_from_slice(&key).expect("anahtar boyutu geçerli");

    // Test Case 16: boş düz metin; yalnızca etiket üretilir.
    let mut empty: [u8; 0] = [];
    let tag16 = cipher
        .encrypt_inout_detached(&nonce, &[], InOutBuf::from(&mut empty[..]))
        .expect("GCM şifreleme başarısız");
    assert_eq!(
        hex::encode(tag16),
        "530f8afbc74536b9a963b4f1c4cb738b",
        "boş düz metin etiketi McGrew-Viega TC16 ile eşleşmeli"
    );

    // Test Case 17: 16 bayt sıfır düz metin.
    let mut buf = [0u8; 16];
    let tag17 = cipher
        .encrypt_inout_detached(&nonce, &[], InOutBuf::from(&mut buf[..]))
        .expect("GCM şifreleme başarısız");
    assert_eq!(
        hex::encode(buf),
        "cea7403d4d606b6e074ec5d3baf39d18",
        "şifreli metin McGrew-Viega TC17 ile eşleşmeli"
    );
    assert_eq!(
        hex::encode(tag17),
        "d0d1c8a799996bf0265b98b5d48ab919",
        "etiket McGrew-Viega TC17 ile eşleşmeli"
    );

    // Doğru etiketle çözme turu.
    let ciphertext = buf;
    let mut recovered = ciphertext;
    cipher
        .decrypt_inout_detached(&nonce, &[], InOutBuf::from(&mut recovered[..]), &tag17)
        .expect("doğru etiketle çözme başarılı olmalı");
    assert_eq!(
        recovered, [0u8; 16],
        "çözülen düz metin orijinaliyle aynı olmalı"
    );

    // Yanlış etiket kesinlikle reddedilmeli.
    let mut bad_tag = tag17;
    bad_tag[0] ^= 0x01;
    let mut ct = ciphertext;
    assert!(
        cipher
            .decrypt_inout_detached(&nonce, &[], InOutBuf::from(&mut ct[..]), &bad_tag)
            .is_err(),
        "yanlış etiketle çözme hata döndürmeli"
    );
}
