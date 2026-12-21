//! Sınır ve koruma (guard) testleri: parametre doğrulama, alıcı sayısı üst
//! sınırı ve gizli anahtar bayt uzunluklarının reddi.

use sable::container::MAX_RECIPIENTS;
use sable::identity::{seal_identity, Identity, IdentityFileParams};
use sable::{encrypt, Error};

#[test]
fn argon2id_parameter_limits_are_enforced() {
    let identity = Identity::generate().unwrap();

    // (m_cost_kib, t_cost, p_cost, beklenen)
    let rejected = [
        (8 * 1024 - 1, 2, 1),   // m güvenli aralığın altında
        (256 * 1024 + 1, 2, 1), // m güvenli aralığın üstünde
        (19_456, 0, 1),         // t = 0
        (19_456, 17, 1),        // t üst sınırı aşmış
        (19_456, 1, 0),         // p = 0
        (19_456, 1, 9),         // p üst sınırı aşmış
    ];
    for &(m, t, p) in &rejected {
        let params = IdentityFileParams {
            m_cost_kib: m,
            t_cost: t,
            p_cost: p,
        };
        assert!(
            seal_identity(&identity, "test-passphrase", params).is_err(),
            "parametreler ({m}, {t}, {p}) reddedilmeliydi"
        );
    }

    // (m >= 8 KiB, p <= 8) aralıklarında `m < 8p` dalı pratikte erişilemez;
    // (8*1024, 1, 2) kabul edilir çünkü 8192 >= 8*2. Uygulama bu dalı
    // savunma-içi-derinlik olarak tutar.
    let accepted = [(8 * 1024, 1, 1), (8 * 1024, 1, 2), (19_456, 2, 1)];
    for &(m, t, p) in &accepted {
        let params = IdentityFileParams {
            m_cost_kib: m,
            t_cost: t,
            p_cost: p,
        };
        assert!(
            seal_identity(&identity, "test-passphrase", params).is_ok(),
            "parametreler ({m}, {t}, {p}) kabul edilmeliydi"
        );
    }
}

#[test]
fn recipient_count_above_max_is_rejected_before_dedup() {
    let identity = Identity::generate().unwrap();
    let public = identity.recipient_public();

    // 1025 kopya: üst sınır kontrolü aynı-alıcı (dedup) kontrolünden önce
    // çalıştığı için "alıcı sayısı üst sınırı" hatası dönmeli.
    let many = vec![public.clone(); MAX_RECIPIENTS + 1];
    let mut out = Vec::new();
    let err = encrypt(&mut &b""[..], &mut out, &many).unwrap_err();
    assert!(
        matches!(err, Error::Key(_)),
        "alıcı sayısı üst sınırı Key hatası döndürmeliydi: {err:?}"
    );
    assert!(out.is_empty(), "reddedilen şifreleme çıktı yazmamalı");
}

#[test]
fn identity_from_secret_bytes_rejects_wrong_lengths() {
    let identity = Identity::generate().unwrap();
    let secret = identity.to_secret_bytes();
    assert_eq!(secret.len(), 2496);

    // 2431 ve 2497 bayt reddedilmeli; 2432 bayt v1 (imzasız) kimlik olarak
    // kabul edilmeli.
    assert!(Identity::from_secret_bytes(&secret[..2431]).is_err());
    let mut too_long = secret.to_vec();
    too_long.push(0);
    assert!(Identity::from_secret_bytes(&too_long).is_err());

    let v1 = Identity::from_secret_bytes(&secret[..2432]).expect("2432 bayt kabul edilmeli");
    assert_eq!(v1.recipient_public(), identity.recipient_public());
    assert!(
        v1.signing_identity().is_none(),
        "2432 baytlık kimlik imzasız olmalı"
    );
}
