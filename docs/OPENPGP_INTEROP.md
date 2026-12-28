# Native OpenPGP birlikte çalışabilirliği — rpgp ile klasik şifreleme, çözme ve imzalama

> **Türkçe** | [English](OPENPGP_INTEROP.en.md)

**Durum:** şifreleme, çözme ve açık sertifikalı doğrulama **v2.3.0** (Blue Beetle)
sürümünde yayınlandı; **OpenPGP imzalama** (`openpgp-sign`: ayrık, clearsigned ve yalnız
imzalı mesajlar) ve **imzalı+şifreli mesajlar** (`openpgp-encrypt --sign-key`) **v2.4.0**
(Jericho) sürümünde, **parola tabanlı (simetrik) mesajlar**
(`openpgp-encrypt --symmetric`, `openpgp-decrypt --symmetric`) **v2.5.0** (Killer Frost)
sürümünde yayınlandı. Beta / Experimental. Bağımsız denetim yok. `pgp` (rpgp) 0.23.1
crate'i üzerine kuruludur.

Sable, açıkça verilen OpenPGP sertifikaları ve gizli anahtarları için sıradan
**OpenPGP** mesajlarını şifreleyip çözebilir ve sıradan **OpenPGP imzaları** üretebilir.
Bu rpgp üzerine bir köprüdür; çıktı bir OpenPGP mesajı veya imzasıdır, Sable konteyneri
değildir ve Sable gönderen imzası taşımaz. **Klasik OpenPGP** açık anahtar
algoritmalarını (RSA, ECDH Curve25519, EdDSA) ve parola tabanlı mesajlarda
yinelemeli-tuzlu SHA-256 S2K ile AES-256 kullanır. RFC 9980'in kuantum sonrası OpenPGP
uzantısını **uygulamaz**. Gömülü imzalar isteğe bağlı olarak açıkça verilen
sertifikalarla `--verify-key` ile doğrulanabilir; `openpgp-verify` ayrıca yalnız imzalı
mesajları, clearsigned mesajları ve ayrık imzaları verilen sertifikalarla doğrular;
`openpgp-sign` ise bunları üretir. `openpgp-encrypt --sign-key` şifrelemeden önce imza
ekler; alıcı gömülü OpenPGP imzasını `openpgp-decrypt --verify-key` ile doğrular.
Parola tabanlı mesajlar, alıcı sertifikaları yerine `--symmetric` ve bir mesaj parolası
kullanır; aynı imza seçenekleri geçerlidir.

```sh
# Bir veya daha fazla OpenPGP sertifikasına şifrele (ikili veya ASCII zırhlı anahtar dosyası)
sable openpgp-encrypt rapor.txt --recipient alice.asc -o rapor.txt.gpg
sable openpgp-encrypt rapor.txt --recipient alice.asc --recipient bob.asc \
  --armor -o rapor.txt.gpg.asc
sable openpgp-encrypt rapor.txt --recipient alice.asc --sign-key sender-secret.asc \
  -o rapor.txt.gpg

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

# Dışa aktarılmış OpenPGP gizli anahtarıyla imzala (SHA-256)
sable openpgp-sign rapor.txt --key alice-secret.asc -o rapor.txt.sig
sable openpgp-sign rapor.txt --key alice-secret.asc --armor -o rapor.txt.sig.asc
sable openpgp-sign notlar.txt --key alice-secret.asc --clearsign -o notlar.txt.asc
sable openpgp-sign rapor.txt --key alice-secret.asc --inline --armor \
  -o rapor.txt.signed.asc
gpg --verify rapor.txt.sig.asc rapor.txt

# Parola tabanlı (simetrik) mesaj, imzasız ve imzalı
sable openpgp-encrypt rapor.txt --symmetric --message-passphrase-file parola.txt \
  -o rapor.txt.gpg
sable openpgp-encrypt rapor.txt --symmetric --message-passphrase-file parola.txt \
  --sign-key alice-secret.asc -o rapor.txt.gpg
sable openpgp-decrypt rapor.txt.gpg --symmetric --passphrase-file parola.txt \
  -o rapor.txt
sable openpgp-decrypt rapor.txt.gpg --symmetric --passphrase-file parola.txt \
  --verify-key alice.asc -o rapor.txt
gpg --pinentry-mode loopback --passphrase-file parola.txt --decrypt rapor.txt.gpg
```

`--recipient`, `--key` ve `--verify-key` tekrarlanabilir. `openpgp-verify` içinde `--key`
doğrulama sertifikalarını adlandırır. Anahtar dosyaları ASCII zırhlı veya ikili
olabilir ve her biri 8 MiB ile sınırlıdır. Varsayılan çıktı adı şifrelemede
`<girdi>.gpg` (`--armor` ile `<girdi>.gpg.asc`), çözmede `.gpg`/`.asc` uzantısı
kaldırılmış girdi adı, ayrık imzada `<girdi>.sig` (`--armor` ile `.sig.asc`),
clearsigned metinde `<girdi>.asc` ve yalnız imzalı mesajda `<girdi>.signed` (`--armor`
ile `.signed.asc`) olur; açıkça seçmek için `-o` kullanın. Var olan çıktı dosyaları
`--force` olmadan asla üzerine yazılmaz.

## Uygulananlar

- **Şifreleme:** SEIPD v1, AES-256 ve her alıcı için açık anahtarla şifrelenmiş oturum
  anahtarı (PKESK) içeren bir OpenPGP mesajı. Şifreleme anahtarları sertifikadan
  OpenPGP anahtar bayraklarıyla seçilir (iletişim/depolama şifreleme); anahtar bayrağı
  paketi olmayan uyumlu alt anahtarlar algoritma yeteneğine geri düşer. Kullanılabilir
  şifreleme anahtarı olmayan sertifika reddedilir. Girdi ve çıktı akış hâlindedir.
  İsteğe bağlı ASCII armor (`--armor`) standart `PGP MESSAGE` başlığıyla yazılır.
  `--sign-key <SECRET_KEY>` ile şifrelemeden önce SHA-256 OpenPGP imzası eklenir;
  `openpgp-sign` ile aynı imza anahtarı seçimi ve parola kuralları kullanılır. Alıcı,
  imzayı zorunlu kılmak ve doğrulamak için `--verify-key` vermelidir; bu seçenek
  olmadan çözme, imzanın doğrulanmadığını belirten uyarı verir.
- **Anahtar ayrıştırma:** sertifikalar ve gizli anahtarlar ASCII armor veya ikili
  OpenPGP verisinden okunur. Kendinden imzalar ve alt anahtar bağlamaları yüklemede
  rpgp'nin `verify_bindings` çağrısıyla doğrulanır. Bu tam bir sertifika doğrulama
  motoru değildir: son kullanma, iptal ve güven bu bağlama kontrolünün ötesinde
  değerlendirilmez ve güven ağı (web of trust) yoktur.
- **Şifre çözme:** bir veya daha fazla gizli anahtar ve parola korumalı gizli anahtarlar
  için isteğe bağlı parola. rpgp mesajı çözer ve doğrular; ZIP/ZLIB/BZIP2 ve
  sıkıştırılmamış mesajlar işlenir. Yanlış anahtar, yanlış parola ve kurcalanmış
  şifreli metin başarısız olur. `--symmetric` ile (`--key` ile birlikte kullanılamaz)
  `--passphrase-file` / `--passphrase` değeri mesaj parolasıdır ve rpgp gizli anahtar
  yerine SKESK ile şifrelenmiş oturum anahtarını çözer.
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
- **İmzalama (`openpgp-sign`):** tek ve açıkça verilen bir OpenPGP gizli anahtarıyla
  SHA-256 kullanarak imzalar. Varsayılan çıktı ayrık ikili imzadır; `--armor` ASCII
  zırhlı yapar. `--clearsign` clearsigned metin mesajı üretir (girdi geçerli UTF-8
  olmalıdır; çıktı her zaman zırhlıdır); `--inline` girdiyi literal veri olarak taşıyan
  yalnız imzalı OpenPGP mesajı üretir (ikili veya zırhlı). OpenPGP anahtar bayrakları
  imzalama alt anahtarını işaretlediyse o tercih edilir; aksi halde imzalayabilen birincil
  anahtar kullanılır. Anahtar bayrağı paketi olmayan anahtarlar algoritma yeteneğine geri
  düşer. Parola korumalı gizli anahtarlar `--passphrase-file` veya `--passphrase`
  kullanır. Çıktı atomik yazılır; başarısız imza çıktı bırakmaz. Anahtar seçimi iptal
  veya son kullanmayı değerlendirmez. `openpgp-encrypt --sign-key`, aynı imza anahtarı
  seçimiyle şifrelemeden önce tek bir imza ekler; çoklu imzalayan desteklenmez.
- **Parola tabanlı şifreleme (`openpgp-encrypt --symmetric`):** PKESK alıcı paketi
  olmadan SKESK v4 + SEIPD v1 (AES-256) yazar. S2K belirteci rpgp'nin varsayılan sayısıyla
  yinelemeli-tuzlu SHA-256'dır; Argon2 değildir, bellek-sert değildir ve güçlü bir mesaj
  parolasının yerini tutmaz. `--sign-key` şifrelemeden önce SHA-256 OpenPGP imzası ekler;
  imza anahtarının parolası yine `--passphrase-file` / `--passphrase` ile, mesaj parolası
  `--message-passphrase-file` / `--message-passphrase` ile verilir. `--sign-key` yoksa
  `--passphrase*` seçenekleri mesaj parolası olarak kabul edilir. `--symmetric` ile
  `--recipient` birlikte kullanılamaz ve OpenPGP AEAD/SEIPD v2 kipi üretilmez.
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
| Sable ayrık imzası (ikili ve zırhlı) → GnuPG | eşleşen sertifikayla `GOODSIG`; kurcalanmış veri reddedildi |
| Sable clearsigned mesajı → GnuPG | doğrulandı; çıkarılan metin eşleşti (sondaki satır sonu normalize edildi) ve tire kaçışı geri alındı |
| Sable yalnız imzalı mesajı (ikili ve zırhlı) → GnuPG | doğrulandı; çıkarılan düz metin eşleşti |
| Parola korumalı anahtardan Sable imzası → GnuPG | doğrulandı; eksik/yanlış parola çıktısız reddedildi |
| Sable RSA ayrık imzası → GnuPG | doğrulandı |
| Sable imzalı+şifreli mesajı (ikili ve zırhlı) → GnuPG | çözüldü; `GOODSIG` ve düz metin eşleşti |
| Parola korumalı imza anahtarından Sable imzalı+şifreli mesajı → GnuPG | çözüldü ve doğrulandı; eksik/yanlış imza anahtarı parolası çıktısız reddedildi |
| Sable parola tabanlı (simetrik) mesajı → GnuPG | mesaj parolasıyla çözüldü; zırhlı varyant da eşleşti |
| GnuPG `--symmetric` mesajı → Sable | mesaj parolasıyla çözüldü |
| Sable imzalı parola tabanlı mesajı (parola korumalı imza anahtarı) → GnuPG | çözüldü; `GOODSIG` ve düz metin eşleşti |
| GnuPG imzalı `--symmetric` mesajı → Sable | çözüldü; gömülü imza doğru sertifikayla doğrulandı |
| Parola tabanlı mesajlarda yanlış parola (iki yön) | çıktısız reddedildi |
| `--symmetric` ile `--recipient` karışımı veya parolasız simetrik mesaj | çıktısız reddedildi |
| Kurcalanmış şifreli metin ve yanlış OpenPGP anahtarı | çıktısız reddedildi |

[`scripts/check_openpgp_interop.py`](../scripts/check_openpgp_interop.py) betiği bu
koşuyu yeniden üretir. İzole bir GnuPG ana dizininde geçici anahtarlar üretir, sonra
bunları siler ve CI'ın ana test işinde koşar (iş, runner'ın GnuPG'sini kullanır; yoksa
`gnupg` kurar). Repodaki `cargo test` takımı ayrıca GnuPG gerektirmeden OpenPGP gidiş
dönüşlerini, imzalama kiplerini, imzalı+şifreli ve imzalı+simetrik mesajları, parola
tabanlı mesajları, armor'u, kurcalama/yanlış anahtar reddini ve CLI üzerine yazma
davranışını kapsar.

## Açıkça desteklenmeyenler

- **Çoklu imza ve clearsigned düz metin çıkarımı.** `openpgp-sign` tek gizli anahtar alır
  ve `openpgp-encrypt --sign-key` tek imza gömer; çoklu imzalayan desteklenmez. Sable'da
  clearsigned düz metin çıkarımı yoktur; bunun için GnuPG kullanın.
- **Güven ağı, anahtar sunucuları, WKD ve anahtar keşfi.** Doğrulama yalnız açık
  sertifikalarla yapılır (gömülü imzalar `openpgp-decrypt --verify-key`, bağımsız
  imzalar `openpgp-verify` ile); iptal/son kullanma politikası yoktur; şifreli
  mesajların imzaları ancak `openpgp-decrypt --verify-key` ile çözülerek kontrol
  edilebilir. `--verify-key` veya `openpgp-verify` kullanılmazsa imzalar doğrulanmaz
  ve CLI uyarır. Doğrulama başarılı olmadıkça çözülen OpenPGP düz metnini imzayla
  doğrulanmış saymayın.
- **OpenPGP AEAD/SEIPD v2, Argon2 S2K ve karışık simetrik+alıcı mesajları.** Parola
  tabanlı mesajlar SKESK v4 + SEIPD v1 (AES-256) ve yinelemeli-tuzlu SHA-256 S2K ile
  sınırlıdır; ayrıca alıcı sertifikası taşıyamaz ve OpenPGP v6 veya RFC 9580 AEAD kipi
  üretilmez/aranmaz. `--symmetric` bir Sable konteyneri değildir; Sable hibrit
  şifrelemesi veya Sable imzası taşımaz.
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
