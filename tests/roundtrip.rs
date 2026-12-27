//! Sable uçtan uca ve bozulma testleri.
//!
//! Bu testler MVP'nin temel işlevsel doğruluğunu ve temel bütünlük kontrollerini
//! sınar. Kriptografik güvenlik kanıtı değildir; bağımsız denetimin yerini tutmaz.

use sable::container::{
    CHUNK_SIZE, FORMAT_VERSION, MAX_RECIPIENTS, SUITE_HYBRID_X25519_MLKEM768_AES256GCM,
};
use sable::identity::{inspect_identity_file, IdentityFileParams};
use sable::{
    decrypt, encrypt, inspect, read_identity_file, read_public_key_file, write_identity_file,
    write_public_key_file, Error, Identity, RecipientPublic,
};

const HEADER_FIXED_LEN: usize = 39;
const ENTRY_LEN: usize = 1196;
const TAG_LEN: usize = 16;

fn encrypt_vec(plaintext: &[u8], recipients: &[RecipientPublic]) -> Vec<u8> {
    let mut out = Vec::new();
    encrypt(&mut &plaintext[..], &mut out, recipients).expect("şifreleme başarısız");
    out
}

fn try_decrypt_vec(ciphertext: &[u8], identity: &Identity) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    decrypt(&mut &ciphertext[..], &mut out, identity)?;
    Ok(out)
}

fn header_len(recipient_count: usize) -> usize {
    HEADER_FIXED_LEN + recipient_count * ENTRY_LEN
}

#[test]
fn roundtrip_various_sizes_including_chunk_boundaries() {
    let alice = Identity::generate().unwrap();
    let recipient = alice.recipient_public();
    let chunk = CHUNK_SIZE as usize;

    let sizes = [
        0usize,
        1,
        15,
        16,
        17,
        1024,
        chunk - 1,
        chunk,
        chunk + 1,
        chunk + 16,
        2 * chunk - 1,
        2 * chunk,
        2 * chunk + 1,
        3 * chunk + 37,
    ];

    for size in sizes {
        let mut plaintext = vec![0u8; size];
        for (i, byte) in plaintext.iter_mut().enumerate() {
            *byte = (i.wrapping_mul(31).wrapping_add(7) & 0xff) as u8;
        }
        let ciphertext = encrypt_vec(&plaintext, std::slice::from_ref(&recipient));
        assert!(
            ciphertext.len() > HEADER_FIXED_LEN + ENTRY_LEN,
            "boyut {size}"
        );
        let recovered =
            try_decrypt_vec(&ciphertext, &alice).unwrap_or_else(|e| panic!("boyut {size}: {e}"));
        assert_eq!(recovered, plaintext, "boyut {size}");

        let info = inspect(&mut &ciphertext[..]).unwrap();
        assert_eq!(info.version, FORMAT_VERSION);
        assert_eq!(info.suite, SUITE_HYBRID_X25519_MLKEM768_AES256GCM);
        assert_eq!(info.chunk_size, CHUNK_SIZE);
        assert_eq!(info.recipients.len(), 1);
        assert_eq!(
            info.recipients[0].recipient_id_hex,
            recipient.recipient_id_hex()
        );
        assert_eq!(info.file_id_hex.len(), 32);
    }
}

#[test]
fn ciphertext_format_shape() {
    let alice = Identity::generate().unwrap();
    let recipient = alice.recipient_public();
    let ciphertext = encrypt_vec(b"merhaba", std::slice::from_ref(&recipient));
    assert_eq!(&ciphertext[..4], b"SBLE");
    assert_eq!(u16::from_le_bytes([ciphertext[4], ciphertext[5]]), 1);
    assert_eq!(u16::from_le_bytes([ciphertext[6], ciphertext[7]]), 1);
    assert_eq!(
        u32::from_le_bytes([ciphertext[8], ciphertext[9], ciphertext[10], ciphertext[11]]),
        CHUNK_SIZE
    );
    assert_eq!(ciphertext[20], 0);
    assert_eq!(u16::from_le_bytes([ciphertext[21], ciphertext[22]]), 1);
    assert_eq!(
        &ciphertext[HEADER_FIXED_LEN..HEADER_FIXED_LEN + 16],
        &recipient.recipient_id()
    );
    // Tek parça: 4 bayt uzunluk + 1 bayt son bayrağı + 7 bayt düz metin + 16 bayt etiket.
    let frame = &ciphertext[header_len(1)..];
    let ct_len = u32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]) as usize;
    assert_eq!(ct_len, 7 + TAG_LEN);
    assert_eq!(frame[4], 1);
    assert_eq!(frame.len(), 5 + ct_len);
}

#[test]
fn multiple_recipients_can_all_decrypt() {
    let alice = Identity::generate().unwrap();
    let bob = Identity::generate().unwrap();
    let carol = Identity::generate().unwrap();
    let recipients = vec![
        alice.recipient_public(),
        bob.recipient_public(),
        carol.recipient_public(),
    ];
    let plaintext = b"uc aliciya da ayni dosya";
    let ciphertext = encrypt_vec(plaintext, &recipients);
    assert_eq!(
        ciphertext.len(),
        header_len(3) + 5 + plaintext.len() + TAG_LEN
    );
    for identity in [&alice, &bob, &carol] {
        assert_eq!(try_decrypt_vec(&ciphertext, identity).unwrap(), plaintext);
    }
    let info = inspect(&mut &ciphertext[..]).unwrap();
    assert_eq!(info.recipients.len(), 3);
    assert_eq!(
        info.recipients[0].recipient_id_hex,
        alice.recipient_public().recipient_id_hex()
    );
    assert_eq!(
        info.recipients[1].recipient_id_hex,
        bob.recipient_public().recipient_id_hex()
    );
    assert_eq!(
        info.recipients[2].recipient_id_hex,
        carol.recipient_public().recipient_id_hex()
    );

    let mallory = Identity::generate().unwrap();
    assert!(matches!(
        try_decrypt_vec(&ciphertext, &mallory),
        Err(Error::Authentication)
    ));
}

#[test]
fn encryption_rejects_empty_and_duplicate_recipients() {
    let alice = Identity::generate().unwrap();
    let recipient = alice.recipient_public();

    let mut out = Vec::new();
    let err = encrypt(&mut &b"x"[..], &mut out, &[]).unwrap_err();
    assert!(matches!(err, Error::Key(_)));

    let mut out = Vec::new();
    let err = encrypt(&mut &b"x"[..], &mut out, &[recipient.clone(), recipient]).unwrap_err();
    assert!(matches!(err, Error::Key(_)));
}

#[test]
fn wrong_identity_and_tampered_header_are_rejected() {
    let alice = Identity::generate().unwrap();
    let mallory = Identity::generate().unwrap();
    let ciphertext = encrypt_vec(b"gizli mesaj", &[alice.recipient_public()]);

    assert!(matches!(
        try_decrypt_vec(&ciphertext, &mallory),
        Err(Error::Authentication)
    ));

    // Başlığın kritik alanlarında tek bit değişikliği ya biçim hatası ya da
    // kimlik doğrulama hatası vermeli; asla düz metin döndürmemeli.
    let positions = [
        0usize,
        4,
        6,
        8,
        12,
        20,
        21,
        23,
        39,        // sabit başlık
        39,        // alıcı kimliği
        39 + 16,   // geçici X25519 açık anahtarı
        39 + 48,   // ML-KEM şifreli metni
        39 + 1136, // sarma nonce'u
        39 + 1148, // sarılmış CEK
        39 + ENTRY_LEN - 1,
    ];
    for pos in positions {
        let mut tampered = ciphertext.clone();
        tampered[pos] ^= 0x01;
        let result = try_decrypt_vec(&tampered, &alice);
        assert!(
            result.is_err(),
            "başlık baytı {pos} değişikliği yakalanmadı"
        );
    }
}

#[test]
fn tampered_ciphertext_frame_and_truncation_are_rejected() {
    let alice = Identity::generate().unwrap();
    let recipient = alice.recipient_public();
    let chunk = CHUNK_SIZE as usize;
    let plaintext: Vec<u8> = (0..(2 * chunk + 5)).map(|i| (i % 251) as u8).collect();
    let ciphertext = encrypt_vec(&plaintext, std::slice::from_ref(&recipient));
    let hlen = header_len(1);

    // İlk parçanın şifreli metninde tek bit değişikliği.
    let mut tampered = ciphertext.clone();
    tampered[hlen + 5] ^= 0x80;
    let mut out = Vec::new();
    assert!(matches!(
        decrypt(&mut &tampered[..], &mut out, &alice),
        Err(Error::Authentication)
    ));
    assert!(out.is_empty(), "bozuk ilk parça hiç yazılmamalı");

    // Son parçanın etiketinde tek bit değişikliği.
    let mut tampered = ciphertext.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0x01;
    let mut out = Vec::new();
    assert!(matches!(
        decrypt(&mut &tampered[..], &mut out, &alice),
        Err(Error::Authentication)
    ));
    assert_eq!(out.len(), 2 * chunk, "bozuk son parça yazılmamalı");
    assert_eq!(out, plaintext[..2 * chunk]);

    // A failed decrypt must not poison later calls.
    assert_eq!(try_decrypt_vec(&ciphertext, &alice).unwrap(), plaintext);

    // İlk parçanın "son parça" bayrağını değiştirmek: bayrak AAD'de olduğu için
    // ya kimlik doğrulama ya da uzunluk kuralı hatası.
    let mut tampered = ciphertext.clone();
    tampered[hlen + 4] = 1;
    assert!(try_decrypt_vec(&tampered, &alice).is_err());

    // Gövdeyi kes.
    let mut truncated = ciphertext.clone();
    truncated.truncate(truncated.len() - 1);
    assert!(matches!(
        try_decrypt_vec(&truncated, &alice),
        Err(Error::Format(_))
    ));

    // Son parçadan sonra veri ekle.
    let mut appended = ciphertext.clone();
    appended.extend_from_slice(b"fazlalik");
    assert!(matches!(
        try_decrypt_vec(&appended, &alice),
        Err(Error::Format(_))
    ));

    // İlk parçanın şifreli metnini ikinci parçanınkiyle değiştir (ikisi de tam
    // boyutlu parça). Sayaç AAD'de olduğu için reddedilmeli.
    let first_ct_start = hlen + 5;
    let first_ct_len = (CHUNK_SIZE as usize) + TAG_LEN;
    let second_ct_start = first_ct_start + first_ct_len + 5;
    assert!(second_ct_start + first_ct_len <= ciphertext.len());
    let mut swapped = ciphertext.clone();
    let first: Vec<u8> = ciphertext[first_ct_start..first_ct_start + first_ct_len].to_vec();
    let second: Vec<u8> = ciphertext[second_ct_start..second_ct_start + first_ct_len].to_vec();
    swapped[first_ct_start..first_ct_start + first_ct_len].copy_from_slice(&second);
    swapped[second_ct_start..second_ct_start + first_ct_len].copy_from_slice(&first);
    assert!(try_decrypt_vec(&swapped, &alice).is_err());

    // Baştaki parçayı tamamen silmek: artık ilk çerçeve, sayacı 0 sanılır ama
    // bayrak 0 olduğundan tam parça beklenir; içerik ikinci parça olur ve
    // kimlik doğrulama başarısız olur.
    let skipped: Vec<u8> = ciphertext[..hlen]
        .iter()
        .chain(ciphertext[second_ct_start - 5..].iter())
        .copied()
        .collect();
    assert!(try_decrypt_vec(&skipped, &alice).is_err());
}

#[test]
fn malformed_inputs_fail_cleanly() {
    let alice = Identity::generate().unwrap();
    for data in [&b""[..], b"SBLE", b"rastgele veri", &[0u8; 100][..]] {
        let mut out = Vec::new();
        let result = decrypt(&mut &data[..], &mut out, &alice);
        assert!(result.is_err());
    }

    // Geçerli başlık, fakat gövde yok.
    let ciphertext = encrypt_vec(b"abc", &[alice.recipient_public()]);
    let header_only = &ciphertext[..header_len(1)];
    let mut out = Vec::new();
    assert!(matches!(
        decrypt(&mut &header_only[..], &mut out, &alice),
        Err(Error::Format(_))
    ));

    // inspect başlıktan sonraki gövdeyi tüketmemeli.
    let mut cursor = std::io::Cursor::new(ciphertext.as_slice());
    let info = inspect(&mut cursor).unwrap();
    assert_eq!(info.recipients.len(), 1);
    assert_eq!(cursor.position() as usize, header_len(1));
}

#[test]
fn header_rejects_unsupported_fields_and_excessive_counts() {
    let alice = Identity::generate().unwrap();
    let ciphertext = encrypt_vec(b"abc", &[alice.recipient_public()]);

    // Sürüm 2 artık kabul edilir (başlık incelemesi; imza footer'ı aranmaz).
    let mut v2 = ciphertext.clone();
    v2[4] = 2;
    assert_eq!(inspect(&mut &v2[..]).unwrap().version, 2);

    // Sürüm 3 desteklenmez.
    let mut v3 = ciphertext.clone();
    v3[4] = 3;
    assert!(matches!(inspect(&mut &v3[..]), Err(Error::Unsupported(_))));

    // Suite 2 artık X25519-SSH (classical-only) olarak kabul edilir.
    let mut suite2 = ciphertext.clone();
    suite2[6] = 2;
    assert_eq!(inspect(&mut &suite2[..]).unwrap().suite, 2);

    // Suite 3 desteklenmez.
    let mut suite3 = ciphertext.clone();
    suite3[6] = 3;
    assert!(matches!(
        inspect(&mut &suite3[..]),
        Err(Error::Unsupported(_))
    ));

    // Sıfır alıcı.
    let mut zero = ciphertext.clone();
    zero[21] = 0;
    zero[22] = 0;
    assert!(matches!(inspect(&mut &zero[..]), Err(Error::Format(_))));

    // Üst sınırın üstünde alıcı sayısı (henüz veri okumadan reddedilmeli).
    let mut too_many = ciphertext.clone();
    let count = (MAX_RECIPIENTS as u16 + 1).to_le_bytes();
    too_many[21] = count[0];
    too_many[22] = count[1];
    assert!(matches!(inspect(&mut &too_many[..]), Err(Error::Format(_))));

    // Ayrılmış bayt sıfır değil.
    let mut reserved = ciphertext.clone();
    reserved[20] = 1;
    assert!(matches!(inspect(&mut &reserved[..]), Err(Error::Format(_))));
}

#[test]
fn identity_files_roundtrip_and_wrong_passphrase_fails() {
    let dir = tempfile::tempdir().unwrap();
    let alice = Identity::generate().unwrap();
    let params = IdentityFileParams {
        m_cost_kib: 8 * 1024,
        t_cost: 1,
        p_cost: 1,
    };
    let secret_path = dir.path().join("alice.sdrk");
    let public_path = dir.path().join("alice.sdrpub");

    write_identity_file(&secret_path, &alice, "dogru-parola-123", params).unwrap();
    write_public_key_file(&public_path, &alice.recipient_public()).unwrap();

    let reopened = read_identity_file(&secret_path, "dogru-parola-123").unwrap();
    assert_eq!(reopened.recipient_public(), alice.recipient_public());
    assert_eq!(reopened.signer_public(), alice.signer_public());
    assert!(reopened.signing_identity().is_some());
    assert!(matches!(
        read_identity_file(&secret_path, "yanlis-parola"),
        Err(Error::Authentication)
    ));
    let read_public = read_public_key_file(&public_path).unwrap();
    assert_eq!(read_public, alice.recipient_public());

    let summary = inspect_identity_file(&secret_path).unwrap();
    assert_eq!(summary.version, 2);
    assert_eq!(summary.m_cost_kib, 8 * 1024);
    assert_eq!(summary.t_cost, 1);
    assert_eq!(summary.p_cost, 1);

    // Parola korumalı dosya üzerinden tam şifreleme/çözme turu.
    let plaintext = b"dosyadan gelen kimlikle cozum";
    let ciphertext = encrypt_vec(plaintext, std::slice::from_ref(&read_public));
    let decrypted = try_decrypt_vec(&ciphertext, &reopened).unwrap();
    assert_eq!(decrypted, plaintext);

    // Public writers must not silently replace an existing key file (also closes
    // the keygen check-then-write race).
    let secret_before = std::fs::read(&secret_path).unwrap();
    assert!(matches!(
        write_identity_file(&secret_path, &alice, "dogru-parola-123", params),
        Err(Error::Io(_))
    ));
    assert_eq!(std::fs::read(&secret_path).unwrap(), secret_before);
    let public_before = std::fs::read(&public_path).unwrap();
    assert!(matches!(
        write_public_key_file(&public_path, &alice.recipient_public()),
        Err(Error::Io(_))
    ));
    assert_eq!(std::fs::read(&public_path).unwrap(), public_before);

    // Kimlik dosyasının herhangi bir baytı bozulursa açılmamalı.
    let mut sealed = std::fs::read(&secret_path).unwrap();
    sealed[50 + 100] ^= 0x01;
    assert!(matches!(
        sable::identity::open_identity(&sealed, "dogru-parola-123"),
        Err(Error::Authentication)
    ));
}

#[cfg(unix)]
#[test]
fn identity_file_permissions_are_private_on_unix() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let identity = Identity::generate().unwrap();
    let path = dir.path().join("secret.sdrk");
    let params = IdentityFileParams {
        m_cost_kib: 8 * 1024,
        t_cost: 1,
        p_cost: 1,
    };
    write_identity_file(&path, &identity, "dogru-parola-123", params).unwrap();
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "identity file must be owner read/write only");
}
