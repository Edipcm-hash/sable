# Native OpenPGP birlikte çalışabilirliği — rpgp ile klasik açık anahtarlı şifreleme

> **Türkçe** | [English](OPENPGP_INTEROP.en.md)

**Durum:** v2.2.0 sonrası güncel geliştirme derlemesi (yayınlanan v2.2.0 varlıklarında
henüz yok). Beta / Experimental. Bağımsız denetim yok. `pgp` (rpgp) 0.23.1 crate'i
üzerine kuruludur.

Sable, açıkça verilen OpenPGP sertifikaları ve gizli anahtarları için sıradan
**OpenPGP** mesajlarını şifreleyip çözebilir. Bu rpgp üzerine bir köprüdür; çıktı bir
OpenPGP mesajıdır, Sable konteyneri değildir ve Sable gönderen imzası taşımaz. **Klasik
OpenPGP** açık anahtar algoritmalarını (RSA, ECDH Curve25519, EdDSA) kullanır. RFC
9980'in kuantum sonrası OpenPGP uzantısını **uygulamaz**. Gömülü imzalar isteğe bağlı
olarak açıkça verilen sertifikalarla `--verify-key` ile doğrulanabilir; `openpgp-verify`
ayrıca yalnız imzalı mesajları, clearsigned mesajları ve ayrık imzaları verilen
sertifikalarla doğrular.

```sh
# Bir veya daha fazla OpenPGP sertifikasına şifrele (ikili veya ASCII zırhlı anahtar dosyası)
sable openpgp-encrypt rapor.txt --recipient alice.asc -o rapor.txt.gpg
sable openpgp-encrypt rapor.txt --recipient alice.asc --recipient bob.asc \
  --armor -o rapor.txt.gpg.asc

# GnuPG çözer; Sable bir OpenPGP anahtarına şifreler
gpg --decrypt rapor.txt.gpg > rapor.txt
gpg --encrypt --recipient alice@example.org -o rapor.txt.gpg rapor.txt

# Sable, dışa aktarılmış bir gizli anahtarla OpenPGP mesajını çözer
sable openpgp-decrypt rapor.txt.gpg --key alice-secret.asc -o rapor.txt

# Parola korumalı OpenPGP gizli anahtarı (Sable kimlik parolalarından ayrıdır)
sable openpgp-decrypt rapor.txt.gpg --key alice-secret.asc \
  --passphrase-file keypass.txt -o rapor.txt

# Birden fazla anahtar sırayla denenir; eşleşen ilk anahtar mesajı açar
sable openpgp-decrypt rapor.txt.gpg --key bob-secret.asc --key alice-secret.asc \
  -o rapor.txt

# Gömülü OpenPGP imzasını verilen sertifikayla zorunlu olarak doğrula
sable openpgp-decrypt rapor.txt.gpg --key alice-secret.asc \
  --verify-key alice.asc -o rapor.txt

# Yalnız imzalı, clearsigned ve ayrık OpenPGP imzalarının bağımsız doğrulaması
sable openpgp-verify imzali-mesaj.asc --key alice.asc -o rapor.txt
sable openpgp-verify rapor.txt --key alice.asc --signature rapor.txt.sig
```

`--recipient`, `--key` ve `--verify-key` tekrarlanabilir. `openpgp-verify` içinde `--key`
doğrulama sertifikalarını adlandırır. Anahtar dosyaları ASCII zırhlı veya ikili
olabilir ve her biri 8 MiB ile sınırlıdır. Varsayılan çıktı adı şifrelemede
`<girdi>.gpg` (`--armor` ile `<girdi>.gpg.asc`), çözmede `.gpg`/`.asc` uzantısı
kaldırılmış girdi adıdır; açıkça seçmek için `-o` kullanın. Var olan çıktı dosyaları
`--force` olmadan asla üzerine yazılmaz.

## Uygulananlar

- **Şifreleme:** SEIPD v1, AES-256 ve her alıcı için açık anahtarla şifrelenmiş oturum
  anahtarı (PKESK) içeren bir OpenPGP mesajı. Şifreleme anahtarları sertifikadan
  OpenPGP anahtar bayraklarıyla seçilir (iletişim/depolama şifreleme); anahtar bayrağı
  paketi olmayan uyumlu alt anahtarlar algoritma yeteneğine geri düşer. Kullanılabilir
  şifreleme anahtarı olmayan sertifika reddedilir. Girdi ve çıktı akış hâlindedir.
  İsteğe bağlı ASCII armor (`--armor`) standart `PGP MESSAGE` başlığıyla yazılır.
- **Anahtar ayrıştırma:** sertifikalar ve gizli anahtarlar ASCII armor veya ikili
  OpenPGP verisinden okunur. Kendinden imzalar ve alt anahtar bağlamaları yüklemede
  rpgp'nin `verify_bindings` çağrısıyla doğrulanır. Bu tam bir sertifika doğrulama
  motoru değildir: son kullanma, iptal ve güven bu bağlama kontrolünün ötesinde
  değerlendirilmez ve güven ağı (web of trust) yoktur.
- **Şifre çözme:** bir veya daha fazla gizli anahtar ve parola korumalı gizli anahtarlar
  için isteğe bağlı parola. rpgp mesajı çözer ve doğrular; ZIP/ZLIB/BZIP2 ve
  sıkıştırılmamış mesajlar işlenir. Yanlış anahtar, yanlış parola ve kurcalanmış
  şifreli metin başarısız olur.
- **Gömülü imza doğrulama:** `--verify-key <CERT>` (tekrarlanabilir), çözülen mesajın
  verilen sertifikalardan en az birinin birincil anahtarı veya imzalama alt anahtarıyla
  doğrulanan bir OpenPGP imzası taşımasını zorunlu kılar. İmzasız mesaj veya hiçbir
  sertifikanın doğrulamadığı imza komutu başarısız kılar; düz metin geçici dosyası
  silinir ve çıktı dosyası bırakılmaz. `--verify-key` verilmezse imzalar doğrulanmaz
  ve CLI açık uyarı basar. Bu yalnız açık sertifika doğrulamasıdır: güven ağı, anahtar
  sunucusu, iptal/son kullanma politikası veya RFC 9980 PQ imzası yoktur.
- **Bağımsız doğrulama (`openpgp-verify`):** yalnız imzalı OpenPGP mesajlarını (ikili
  veya armorlu; `-o` ile gömülü düz metni yazar), clearsigned mesajları (yalnız
  doğrulama; clearsigned düz metin çıkarımı desteklenmez) ve ayrık imzaları
  (`--signature <SIG>`, girdi veri dosyasıdır) doğrular. `--key <CERT>` doğrulama
  sertifikalarını verir; birincil anahtarlar ve imzalama alt anahtarları denenir.
  Yanlış sertifikalar, kurcalanmış veri/mesajlar, geçersiz imzalar ve şifreli girdiler
  reddedilir. Başarısız yalnız-imzalı doğrulama çıktı dosyası bırakmaz. Bu yalnız açık
  sertifika doğrulamasıdır: güven ağı, anahtar sunucusu, iptal/son kullanma politikası
  veya RFC 9980 PQ imzası yoktur.
- **Çıktı güvenliği:** çıktı, çıktı dizinindeki geçici dosyaya yazılır ve başarıda
  yeniden adlandırılır; Windows'ta çözülmüş düz metin geçici dosyaları mümkün olduğunca
  ACL ile sıkılaştırılır ve hatada silinir. Başarısız çözme çıktı dosyası bırakmaz.

## GnuPG 2.4.9 ile doğrulandı

Yerel birlikte çalışabilirlik testleri, yeni üretilmiş anahtarlarla (repoda anahtar
yok) GnuPG 2.4.9 kullandı. İki yön de çalıştırıldı:

| Senaryo | Sonuç |
|---|---|
| Ed25519 + cv25519 anahtarı, Sable → GnuPG ve GnuPG → Sable, 0, 1, 65535, 65536, 65537, 131077 bayt | hepsi eşleşti |
| RSA-2048 birincil + RSA-2048 şifreleme alt anahtarı, iki yön | eşleşti |
| Çoklu alıcı (iki sertifika), iki yön, her iki alıcının anahtarı | eşleşti |
| Birden fazla `--key` dosyası, önce yanlış sonra doğru anahtar | eşleşti |
| Parola korumalı gizli anahtar, iki yön; yanlış veya eksik parola | çözme doğru; yanlış/eksik parola çıktısız reddedildi |
| GPG sıkıştırması ZIP, ZLIB, BZIP2 ve yok → Sable | eşleşti |
| ASCII zırhlı mesajlar, iki yön | eşleşti |
| GPG imzalı+şifreli mesaj → Sable | düz metin çözüldü; `--verify-key` yoksa uyarır; doğru `--verify-key` ile doğrulanan parmak izini bildirir; yanlış sertifika veya imzasız mesaj çıktısız reddedildi |
| Veri üzerinde GPG ayrık imzası → `sable openpgp-verify` | doğru sertifika doğrulandı; yanlış sertifika ve kurcalanmış veri reddedildi |
| GPG yalnız imzalı ve clearsigned mesajlar → `sable openpgp-verify` | doğru sertifikayla doğrulandı; yanlış sertifika reddedildi; yalnız imzalı düz metin yazıldı, clearsigned `--output` reddedildi |
| Kurcalanmış şifreli metin ve yanlış OpenPGP anahtarı | çıktısız reddedildi |

[`scripts/check_openpgp_interop.py`](../scripts/check_openpgp_interop.py) betiği bu
koşuyu yeniden üretir. İzole bir GnuPG ana dizininde geçici anahtarlar üretir, sonra
bunları siler ve CI'ın ana test işinde koşar (iş, runner'ın GnuPG'sini kullanır; yoksa
`gnupg` kurar). Repodaki `cargo test` takımı ayrıca GnuPG gerektirmeden OpenPGP gidiş
dönüşlerini, armor'u, kurcalama/yanlış anahtar reddini ve CLI üzerine yazma davranışını
kapsar.

## Açıkça desteklenmeyenler

- **OpenPGP imzalama, güven ağı, anahtar sunucuları, WKD ve anahtar keşfi.**
  `openpgp-encrypt` imzalamaz. Doğrulama yalnız açık sertifikalarla yapılır (gömülü
  imzalar `openpgp-decrypt --verify-key`, bağımsız imzalar `openpgp-verify` ile);
  iptal/son kullanma politikası ve clearsigned düz metin çıkarımı yoktur; şifreli
  mesajların imzaları ancak `openpgp-decrypt --verify-key` ile çözülerek kontrol
  edilebilir. `--verify-key` veya `openpgp-verify` kullanılmazsa imzalar doğrulanmaz
  ve CLI uyarır. Doğrulama başarılı olmadıkça çözülen OpenPGP düz metnini imzayla
  doğrulanmış saymayın.
- **Simetrik/yalnız parolalı OpenPGP mesajları** (SKESK, `gpg --symmetric`). Yalnız
  verilen gizli anahtarlarla açık anahtarlı şifrelenmiş mesajlar desteklenir.
- **RFC 9980 kuantum sonrası OpenPGP algoritmaları** (ML-KEM/ML-DSA/SLH-DSA
  bileşimleri), v6/deneysel anahtarlar ve rpgp'nin `draft-pqc` özelliği. Bu derleme
  böyle bir özelliği etkinleştirmez ve yalnız klasik v4 anahtarları test eder. Köprü
  kuantum sonrası değildir.
- **Akıllı kartlar, OpenPGP kartları, gpg-agent ve donanım belirteçleri.** Burada
  kullanmak için gizli anahtarı bir dosyaya aktarın (tercihen parola korumalı). Sable
  OpenPGP anahtar dosyasının durağan korumasını yönetmez; dışa aktarılmış gizli anahtar
  dosyaları hassastır.
- **Sable hibrit PQ şifrelemesi veya Sable gönderen imzaları.** OpenPGP yolu rpgp ve
  klasik algoritmaları kullanır; Sable'ın X25519 + ML-KEM-768 veya Ed25519 + ML-DSA-65
  mekanizmalarının hiçbiri burada yer almaz.
- Tam OpenPGP sertifika politikası: son kullanma, iptal, atanmış iptal ediciler ve güven
  kararları Sable tarafından uygulanmaz. Politika kararları için GnuPG veya başka bir
  OpenPGP doğrulama aracı kullanın.
- RFC uyumluluk iddiası, bağımsız denetim veya üretim hazırlığı iddiası yoktur. Yalnız
  GnuPG 2.4.9 ile birlikte çalışabilirlik test edildi. Bkz. [STATUS](STATUS.md),
  [THREAT_MODEL](THREAT_MODEL.md) ve [AGE_INTEROP](AGE_INTEROP.md).
