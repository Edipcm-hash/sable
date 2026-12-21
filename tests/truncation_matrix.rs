//! Kesme (truncation) matrisi: kesilmiş konteynerler asla kısmi/eksik düz
//! metin `Ok`'u üretmemelidir.
//!
//! İnvariant: her kesme noktasında çözme ya `Err` döner ya da `Ok` ise çıktı
//! orijinal düz metnin birebir aynısıdır. Hiçbir kesme noktası panik
//! üretmemelidir (panik testi başarısız kılar). Hem imzasız v1 hem imzalı v2
//! konteyner biçimi kapsanır; v2'de `SIGNATURE_FOOTER_LEN` (5365 bayt) ile
//! ilgili footer kesim noktaları dahildir.

use sable::container::{
    decrypt, decrypt_with_info, encrypt, encrypt_signed, CHUNK_SIZE, SIGNATURE_FOOTER_LEN,
};
use sable::decrypt_checked;
use sable::identity::Identity;

const HEADER_FIXED_LEN: usize = 39;
const ENTRY_LEN: usize = 1196;

fn plaintext(len: usize) -> Vec<u8> {
    (0..len).map(|i| ((i * 37 + 11) % 251) as u8).collect()
}

fn header_len(recipient_count: usize) -> usize {
    HEADER_FIXED_LEN + recipient_count * ENTRY_LEN
}

fn try_decrypt(ciphertext: &[u8], identity: &Identity) -> Result<Vec<u8>, sable::Error> {
    let mut out = Vec::new();
    decrypt(&mut &ciphertext[..], &mut out, identity)?;
    Ok(out)
}

#[test]
fn truncation_never_yields_partial_plaintext() {
    let alice = Identity::generate().unwrap();
    let signer = alice
        .signing_identity()
        .expect("v2 kimlik imza anahtarı içerir");
    let data = plaintext(200_000);
    assert!(
        data.len() >= 3 * CHUNK_SIZE as usize,
        "düz metin en az 3 tam parça içermeli"
    );

    let mut v1 = Vec::new();
    encrypt(
        &mut &data[..],
        &mut v1,
        std::slice::from_ref(&alice.recipient_public()),
    )
    .unwrap();
    let mut v2 = Vec::new();
    encrypt_signed(
        &mut &data[..],
        &mut v2,
        std::slice::from_ref(&alice.recipient_public()),
        signer,
    )
    .unwrap();
    assert_eq!(v1.len(), header_len(1) + 4 * 5 + data.len() + 4 * 16);
    assert_eq!(
        v2.len(),
        header_len(1) + 4 * 5 + data.len() + 4 * 16 + SIGNATURE_FOOTER_LEN
    );

    let cases: [(&str, &[u8]); 2] = [("v1-imzasız", &v1), ("v2-imzalı", &v2)];

    for (name, container) in cases {
        let len = container.len();
        let hlen = header_len(1);
        let mut points = vec![
            1usize,
            4,
            20,
            38,
            39,
            39 + 16,
            39 + ENTRY_LEN, // ilk alıcı girdisi sonrası (= header_sonu)
            hlen - 1,
            hlen,
            hlen + 1,
            hlen + 4,
            hlen + 5,
            hlen + 5 + 8,
            hlen + 5 + CHUNK_SIZE as usize / 2, // ilk parça şifreli metni ortası
            len / 2,                            // gövde ortası
            len - 1,                            // son bayt kesimi
        ];
        if container[4] == 2 {
            // v2: imza footer'ıyla ilgili kesim noktaları.
            points.extend([
                len - SIGNATURE_FOOTER_LEN + 1,    // footer'ın 1 baytı kalmış
                len - SIGNATURE_FOOTER_LEN + 1992, // footer öneki tam, imzalar kesik
            ]);
        }
        points.sort_unstable();
        points.dedup();

        for point in points {
            assert!(point <= len, "{name}: kesim noktası {point} boyutu aşıyor");
            let truncated = &container[..point];

            // sable::decrypt
            if let Ok(out) = try_decrypt(truncated, &alice) {
                assert_eq!(
                    out, data,
                    "{name}: {point} baytta kesim Ok döndü ama düz metin eksik/kısmi"
                );
            }

            // sable::decrypt_with_info
            let mut out = Vec::new();
            if let Ok(_info) = decrypt_with_info(&mut &truncated[..], &mut out, &alice) {
                assert_eq!(
                    out, data,
                    "{name}: {point} baytta kesim (with_info) Ok döndü ama düz metin eksik/kısmi"
                );
            }
        }
    }
}

#[test]
fn truncated_v2_footer_is_rejected_even_when_body_is_intact() {
    // v2'de gövde eksiksiz olsa bile footer'ın herhangi bir kısmı kesildiğinde
    // çözme Err dönmeli. Sınır bölgeleri örneklenir: Ed25519 imzası (64 B),
    // footer öneki (1992 B) ve ML-DSA-65 imzası (3309 B) sınırları. Gövde
    // küçük tutulur; amaç footer reddidir, gövde boyutu değil.
    let alice = Identity::generate().unwrap();
    let signer = alice.signing_identity().unwrap();
    let data = plaintext(1000);
    let mut container = Vec::new();
    encrypt_signed(
        &mut &data[..],
        &mut container,
        &[alice.recipient_public()],
        signer,
    )
    .unwrap();
    let len = container.len();
    let mut cuts: Vec<usize> = (1..=66).collect(); // Ed25519 imza alanı sınırı
    cuts.extend([1990, 1991, 1992, 1993, 1994]); // footer öneki sonu
    cuts.extend([3371, 3372, 3373, 3374]); // ML-DSA-65 imzası sonu
    cuts.extend([SIGNATURE_FOOTER_LEN - 2, SIGNATURE_FOOTER_LEN - 1]);
    cuts.sort_unstable();
    cuts.dedup();
    for cut in cuts {
        let truncated = &container[..len - cut];
        let mut out = Vec::new();
        assert!(
            decrypt_with_info(&mut &truncated[..], &mut out, &alice).is_err(),
            "footer'ın {cut} baytı kesildiğinde çözme Err dönmeli"
        );
    }
}

#[test]
fn corrupted_signature_region_decrypt_checked_rejects_before_plaintext() {
    // İmza bölgesinde (footer'ın imza kısmında) tek bayt bozulmuş v2
    // konteynerde `decrypt_checked` önce imzayı doğruladığı için Err döner ve
    // hiç düz metin yayınlamaz. Buna karşın `decrypt_with_info` parçaları
    // AEAD ile tek tek doğrulayıp yazdıktan sonra imzayı en sonda gördüğünden
    // düz metin yayınlamış olabilir — bu, akış API'sinin belgelenmiş mevcut
    // davranışıdır ve korunur.
    let alice = Identity::generate().unwrap();
    let signer = alice.signing_identity().unwrap();
    let data = plaintext(200_000);
    let mut container = Vec::new();
    encrypt_signed(
        &mut &data[..],
        &mut container,
        std::slice::from_ref(&alice.recipient_public()),
        signer,
    )
    .unwrap();

    // Footer: 1992 bayt önek + 64 bayt Ed25519 imzası + 3309 bayt ML-DSA-65.
    // Ed25519 imza baytlarından birini boz.
    let footer_start = container.len() - SIGNATURE_FOOTER_LEN;
    let mut bad = container.clone();
    bad[footer_start + 1992] ^= 1;

    let mut out = Vec::new();
    assert!(
        decrypt_checked(&mut std::io::Cursor::new(bad.as_slice()), &mut out, &alice).is_err(),
        "bozuk imza decrypt_checked tarafından reddedilmeli"
    );
    assert!(
        out.is_empty(),
        "decrypt_checked imza doğrulanmadan düz metin yayınlamamalı"
    );

    // decrypt_with_info mevcut akış davranışını korur: parçalar yazılır, imza
    // en sonda reddedilir.
    let mut out = Vec::new();
    assert!(
        decrypt_with_info(&mut &bad[..], &mut out, &alice).is_err(),
        "decrypt_with_info bozuk imzayı reddetmeli"
    );
    assert_eq!(out, data, "decrypt_with_info parçaları yazmış olabilir");
}
