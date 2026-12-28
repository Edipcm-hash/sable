# Sable — Mimari ve Tasarım

> **Türkçe** | [English](ARCHITECTURE.en.md)

> Durum: v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü). Bağımsız denetim yok. Bu belge tasarımı anlatır; güvenlik
> iddiası olarak okunmamalıdır. Tehditler ve karşı önlemler
> [THREAT_MODEL.md](THREAT_MODEL.md) dosyasındadır.

## 1. Hedef ve yaklaşım

Sable'ın hedefi, bir dosyayı **alıcının uzun vadeli açık anahtarına** şifrelemek ve yalnızca
o alıcının gizli anahtarıyla çözülebilir kılmaktır. "Kuantum sonrası" gereksinim, klasik
kriptonun kırılacağı varsayımı altında da gizliliği korumaktır (harvest-now-decrypt-later
dahil).

Sable standart kriptografik primitiflerin olgun uygulamalarını birleştirir; kendi tel
biçimini, protokolünü ve anahtar yönetimini tanımlar. Deneysel araştırma hattı üretim
ürününden ayrıdır (bkz. [ROADMAP.md](ROADMAP.md)).

Neden hibrit?

- **X25519** klasik güvenlik sağlar; olgun ve hızlıdır. Kuantum bilgisayarında Shor
  algoritmasına karşı korumasızdır.
- **ML-KEM-768** (FIPS 203, NIST güvenlik kategorisi 3) kafes tabanlı kuantum sonrası
  KEM'dir.
- İkisinin paylaşılan sırları aynı anahtara bağlanır. En az bir bileşen güvenli kaldığı
  sürece gizlilik korunmayı hedefler; yeni kuantum sonrası şemalara geçişte klasik
  güvenlikten de ödün verilmez. (Hibrit birleştirme kurgusu bağımsız incelenmemiştir.)

Simetrik tarafta AES-256-GCM ve SHA-256/HKDF kullanılır. AES-256, Grover etkisi altında
~128 bit güvenlik hedefiyle seçilmiştir.

## 2. Modüller

| Modül | Sorumluluk |
|---|---|
| `src/identity.rs` | X25519 + ML-KEM-768 gizli/açık anahtar çifti; açık anahtar metni; 16 baytlık alıcı kimliği ve SHA-256 parmak izi; Argon2id + AES-256-GCM ile `.sdrk` sarması |
| `src/container.rs` | Hibrit KEM sarması, HKDF, 64 KiB parçalı AES-256-GCM akışı, başlık kodlama/doğrulama, `inspect` |
| `src/signing.rs` | Ed25519 + ML-DSA-65 hibrit imza anahtarları, 64 baytlık özet imzalama/doğrulama, `.sigpub` kodlaması |
| `src/armor.rs` | Sıkı `SABLE MESSAGE` ASCII armor kodlama/çözme |
| `src/ssh.rs` | `-R` / `--ssh-key` için klasik X25519-SSH alıcı/çözme dönüşümü |
| `src/age.rs` | age v1 köprüsü: X25519, scrypt, `ssh-ed25519`, armor |
| `src/openpgp.rs` | rpgp ile OpenPGP SEIPD v1 şifreleme/çözme, ayrık/clearsigned/yalnız imzalı imzalama ve açık sertifikalı imza doğrulaması |
| `src/tpm.rs` | İsteğe bağlı TPM 2.0 mühürlü parola dosyası (`tpm-seal` ve saydam açma) |
| `src/recovery.rs` | Kimlik parolası için çevrimdışı N-of-K eşikli kurtarma paylaşımları (GF(256) üzerinde Shamir, sıkı paylaşım biçimi) |
| `src/mem.rs`, `src/winacl.rs` | En iyi çaba kilitli/sıfırlanan tamponlar ve Windows DACL yardımcıları |
| `src/error.rs` | Genel hata türleri; kimlik doğrulama hataları tek tip mesajla döner |
| `src/main.rs` | CLI komutları: `doctor`, `quickstart`, `trust`, `keygen`, `passwd`, `encrypt`, `decrypt`, `rekey`, `verify`, `inspect`, `identity`, `age-encrypt`, `age-decrypt`, `openpgp-encrypt`, `openpgp-decrypt`, `openpgp-verify`, `openpgp-sign`, `tpm-seal`, `recovery-split`, `recovery-combine`; geçici dosya + yeniden adlandırma ile çıktı; parola okuma |
| `tests/roundtrip.rs` | Uçtan uca, parça sınırları, bozulma, yanlış anahtar, biçim reddi testleri |
| `tests/signing.rs` | v2 imzalı konteyner turu, sınır boyutları, imza/footer bozulma ve red testleri |
| `tests/cli.rs` | Gerçek ikiliyle süreç seviyesinde CLI testleri |
| `tests/recovery.rs` | Eşikli kurtarma paylaşımları, kurtarılan parolayla çözme ve red yolları için CLI testleri |

Kütüphane `#![forbid(unsafe_code)]` içerir. Doğrudan kripto bağımlılıkları `Cargo.lock`
içinde `ml-kem 0.3.8`, `ml-dsa 0.1.3`, `ed25519-dalek 3.0.0`, `x25519-dalek 3.0.0`
(`curve25519-dalek 5.1.0`), `aes-gcm 0.11.1`, `hkdf 0.13.0`, `sha2 0.11.3`,
`argon2 0.6.0`, `pgp 0.23.1` ve `scrypt 0.12.0` sürümlerine çözülür. İsteğe bağlı
`hardwareseal 0.1.1` bağımlılığı TPM desteği için eski bir RustCrypto nesli getirir; bu
yinelenen sürümler `deny.toml` içinde kayıtlıdır. `ml-dsa` README'si bağımsız denetim
yapılmadığını belirtir.

## 3. Anahtar hiyerarşisi

```text
Kimlik (Identity)
├── X25519 gizli anahtarı (32 B)  ── açık anahtar (32 B)
├── ML-KEM-768 çözümleme (dk, 2400 B) ── kapsülleme anahtarı (ek, 1184 B)
├── [v2] Ed25519 gizli tohumu (32 B) ── açık anahtar (32 B)
└── [v2] ML-DSA-65 gizli tohumu (32 B) ── açık anahtar (1952 B)

RecipientPublic = X25519_pk (32 B) || ML-KEM-768_ek (1184 B)   = 1216 B
recipient_id    = SHA-256("sable/v1/recipient-id" || RecipientPublic)[0..16]
fingerprint     = SHA-256("sable/v1/identity-fingerprint" || RecipientPublic)

SignerPublic    = Ed25519_pk (32 B) || ML-DSA-65_pk (1952 B)   = 1984 B
signer_fingerprint = SHA-256("sable/v1/signer-fingerprint" || SignerPublic)

Dosya başına:
  file_id  (16 B, rastgele)        nonce_prefix (8 B, rastgele)
  CEK      (32 B, rastgele)        ← içerik anahtarı
  Alıcı başına:
    eph X25519 anahtar çifti (geçici)
    ML-KEM-768 kapsüllemesi → ss_ml (32 B)
    ss_x = X25519(eph_sk, alıcı_pk) (32 B)
    KEK  = HKDF-SHA-256(salt=file_id,
                        ikm=ss_x||ss_ml||eph_pk||mlkem_ct||alıcı_pk||alıcı_ek,
                        info="sable/v1/hkdf..." (v1) veya "sable/v2/hkdf..." (v2))[0..32]
    wrapped_CEK = AES-256-GCM(KEK, wrap_nonce, CEK, aad=wrap_aad)
```

`wrap_aad` = sabit başlık (39 B) || recipient_id (16 B) || eph_pk (32 B) ||
`mlkem_ct` (1088 B) || `wrap_nonce` (12 B). Ayrıntılı tel biçimi: [FORMAT.md](FORMAT.md).

`.sdrk` gizli anahtar dosyası dosyada açık parola tutmaz: parola + 16 baytlık tuz ile
Argon2id (varsayılan 19 MiB, t=2, p=1) 32 baytlık anahtar türetir; gizli anahtar bloğu
(v1'de 2432 B, v2'de 2496 B) AES-256-GCM ile mühürlenir, başlık AAD'dir. v2 bloğu
şifreleme anahtarlarına ek olarak Ed25519 ve ML-DSA-65 tohumlarını (32+32 B) taşır;
genişletilmiş ML-DSA gizli anahtarı tohumdan türetilir. Bu dosyanın parolasını
kaybetmek veri kaybıdır. v1 kimlik dosyaları okunur (imza anahtarı yoktur).

## 4. Akışlar

### 4.1 Anahtar üretimi (`keygen`)

1. `OsRng` ile X25519 + ML-KEM-768 şifreleme anahtar çiftleri **ve** Ed25519 +
   ML-DSA-65 imza anahtar çiftleri üretilir (v2 kimlik).
2. `.sdrpub` (1216 B) ve `.sigpub` (1984 B) açık anahtar dosyaları yazılır; gizli kimlik
   (v2 `.sdrk`, 2562 B) sarmalanıp geçici dosya üzerinden yazılır. Gizli dosyanın
   yazımı başarısız olursa açık dosyalar kaldırılır.
3. Kullanıcıya alıcı kimliği, şifreleme parmak izi ve imza parmak izi gösterilir.
   Her iki parmak izi de güvenilir kanaldan doğrulanmalıdır; aksi hâlde anahtar
   değiştirme (key substitution) mümkündür.

### 4.2 Şifreleme (`encrypt` / `encrypt_with_rng`)

1. Alıcı sayısı 1..=1024 doğrulanır; aynı `recipient_id` iki kez verilemez.
2. `file_id`, `nonce_prefix`, `CEK` rastgele üretilir. Sabit başlık oluşturulur.
3. Her alıcı için taze geçici X25519 anahtarı ve ML-KEM kapsüllemesi yapılır; iki paylaşılan
   sır (ve ortak bağlam) HKDF ile 32 baytlık KEK'e dönüştürülür; CEK AES-256-GCM ile
   sarılır. Alıcı girdisi başlığa eklenir.
4. Tam başlık (sabit kısım + tüm alıcı girdileri) çıktıya yazılır. İmza yoksa
   sürüm 1, varsa sürüm 2 kullanılır; HKDF info ve parça AAD'si sürüme göre v1/v2
   alan adı seçer.
5. Girdi 64 KiB'lik parçalara okunur. Her parça için:
   `nonce = nonce_prefix (8 B) || sayaç (4 B, big-endian)`,
   `aad = tam_başlık || "sable/v1/chunk" veya "sable/v2/chunk" || sayaç || son_bayrağı`.
   Şifreli metin `u32 uzunluk | u8 son_bayrağı | ct+tag` olarak yazılır.
6. Boş dosya tek bir son parçadır (0 bayt düz metin + GCM etiketi).
7. **İmzalı ise:** başlık ve tüm parça çerçeveleri boyunca SHA-512 akışıyla
   `digest = SHA-512("sable/v2/signature" || container_prefix || footer_prefix)`
   hesaplanır. 64 baytlık `digest` Ed25519 ve ML-DSA-65 ile ayrı ayrı imzalanır;
   açık anahtarlar + imzalar 5365 baytlık footer olarak yazılır. Ayrıntı:
   [FORMAT.md](FORMAT.md) §3.6. İmza, şifreli konteyner üzerinde encrypt-then-sign
   mantığıyla alınır; başlık ve tüm parça çerçevelerini kapsar.

Tampon 64 KiB'dır; dosya tamamı belleğe alınmaz. Çıktı CLI'da geçici dosyaya yazılır ve
işlem ancak başarıyla biterse hedef ada taşınır.

### 4.3 Şifre çözme (`decrypt`)

1. Başlık sınırlı uzunlukta okunur; sihir, sürüm, suite, parça boyutu, ayrılmış bayt ve
   alıcı sayısı doğrulanır. Desteklenmeyen sürüm/suite açıkça reddedilir.
2. Kimliğin `recipient_id` değeriyle eşleşen her alıcı girdisi için sarma açılır.
   Eşleşme yoksa veya hiçbiri açılmazsa genel `Authentication` hatası döner.
3. Parçalar sırayla okunur: bayrak/uzunluk doğrulanır, nonce ve AAD yeniden kurulur,
   AES-GCM ile açılır. Son olmayan parçaların tam 64 KiB olması zorunludur.
4. Son parça bayrağından sonra v1'de EOF beklenir. v2'de 5365 baytlık imza footer'ı
   okunur; sihir/sürüm/suite doğrulanır, Ed25519 ve ML-DSA-65 imzalarının ikisi de
   hesaplanan SHA-512 özeti üzerinde doğrulanır. Eksik footer `Format`, bilinmeyen
   footer sürümü/suite'i `Unsupported`, imza/açık anahtar hatası `Signature` döner.
   Footer'dan sonra fazladan bayt hata verir.
5. Düz metin parçaları `output`'a yazılır. Bir parça doğrulandıktan sonra yazılır; sonraki
   parça bozuksa önceki parçalar yazılmış olabilir. CLI bu yüzden çıktıyı geçici dosyaya
   yazar ve yalnızca tüm işlem başarılı olursa yayımlar. Kütüphane kullanıcıları da aynı
   kurala uymalıdır. v2 imza doğrulaması da bu nedenle `decrypt` dönmeden önce yapılır;
   geçersiz imza `Error::Signature` üretir ve çıktı yayımlanmamalıdır.

## 5. Tasarım gerekçeleri ve güvenlik değişmezleri

| Karar | Gerekçe |
|---|---|
| Hibrit KEM (X25519 + ML-KEM-768) | Klasik ve kuantum sonrası varsayımlardan en az biri tutarsa gizlilik; geçiş dönemi için standart yaklaşım (TLS hibritleri gibi) |
| Hibrit gönderen imzası (Ed25519 + ML-DSA-65) | Klasik veya kuantum sonrası imza varsayımlarından en az biri tutarsa kaynak doğrulama; `ml-dsa` bağımsız denetlenmedi |
| v2 imza footer'ı (encrypt-then-sign) | İmza başlık + alıcı girdileri + tüm şifreli parçaları ve imza açık anahtarlarını SHA-512 transcript'iyle bağlar; içerik önce AEAD ile bütünlük korumalıdır |
| Her dosya için taze CEK | İçerik anahtarı dosya başına rastgele; bir dosyanın anahtarı diğerini etkilemez |
| Parça başına AEAD + sayaç | Büyük dosyalarda sınırlı bellek; yeniden sıralama/tekrar/kesme saldırılarını sayaç + son bayrağı ile engelleme |
| Başlığın tamamı AAD'de | Alıcı listesi, parametreler, file_id ve sarılmış CEK sonradan değiştirilemez |
| Sarma AAD'si alıcı girdisinin tüm alanlarını kapsar | Alıcı kimliği, geçici anahtar, KEM şifreli metni ve nonce değiştirilemez |
| Desteklenmeyen sürüm/suite'i reddetme | Sessiz downgrade yok; ileride çeviklik için ayrı kimlikler |
| Sabit üst sınırlar (alıcı ≤ 1024, parça ≤ 64 KiB+16) | Hatalı/kinetiksel veriyle bellek tüketimini sınırlama |
| Genel hata mesajları | Hangi alıcı/alanın başarısız olduğunu dışarıya sızdırmama |
| `zeroize` | Gizli anahtar, paylaşılan sır ve CEK gibi tamponları düşerken/sonrasında sıfırlama |
| Sayfa hizalı kilitli tamponlar | Kısa ömürlü parça düz metni ve kimlik sırrı serileştirmesi için en iyi çaba düzeyinde `mlock`/`VirtualLock`; kilit reddedilirse tampon yine sıfırlanır |
| `#![forbid(unsafe_code)]` | Bellek güvenliği hatalarını kaynak dil düzeyinde engelleme |
| Kendi primitifi yok | Bağımsız kriptanaliz görmemiş tasarımların riskini almama |

### Güvenlik değişmezleri (uygulamanın koruması gerekenler)

- Aynı CEK ile aynı nonce asla iki kez kullanılmaz: sayaç her parçada artar, dosya başına
  taze CEK üretilir, nonce öneki rastgeledir. Sayaç taşması hata verir.
- Alıcı girdileri yalnızca kendi AAD'leriyle açılan sarmalar üretir; bir alıcının
  sarmasını başka alıcıya taşımak doğrulamayı düşürür.
- Kimlik doğrulama başarısızsa çıktı kalıcı hâle gelmez (CLI).
- v2 imzalı konteynerde Ed25519 **ve** ML-DSA-65 imzalarının ikisi de doğrulanmadan
  başarı dönülmez. İmza; başlık, alıcı girdileri, tüm parça çerçeveleri ve footer'ın
  açık anahtar kısmını kapsar. v1 imzasız kabul edilir; `--from` verilmişse imzasız
  veya farklı imzalayan reddedilir.
- Gömülü imza açık anahtarı tek başına kimlik güvencesi değildir: kullanıcı `.sigpub`
  dosyasını parmak iziyle doğrulamalı veya `--from` ile sabitlemelidir. v2 footer'ı
  AEAD dışındadır; güvenilirliği yalnızca imza doğrulamasıdır.
- Gizli malzeme hata mesajlarına, stdout'a veya hata ayıklama çıktısına yazılmaz
  (`Identity` ve `RecipientPublic` `Debug` çıktıları sınırlıdır).

## 6. Bilinçli olarak kapsam dışı — v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü)

- Gönderen imzasının zorunlu olması, PKI/trust anchor, anahtar sahipliği, iptal/rotasyon ve
  imza tekrarına karşı tazelik (nonce/zaman damgası). v2 isteğe bağlı imza sunar; imzasız
  v1 kabul edilir ve `--from` ancak kullanıcı isterse imzayı zorunlu kılar.
- Metadata gizliliği, dolgu (padding) ile boyut gizleme.
- Anahtar değişimi protokolü, sunucu, çok kullanıcılı erişim yönetimi, otomatik anahtar
  rotasyonu, iptal, kurtarma servisi veya escrow, KMS/HSM entegrasyonu, donanım destekli
  Sable anahtarları ve ssh-agent. TPM 2.0 yalnızca bir parolayı bekleyişte mühürlemek
  için kullanılır (yalnız donanım varlığı). Çevrimdışı N-of-K kurtarma paylaşımları
  (`recovery-split` / `recovery-combine`, v2.6.0) parolayı böler; servis, donanım
  koruması veya paylaşım yenileme şeması değildir.
- İleriye dönük gizlilik (alıcı uzun vadeli anahtarı ele geçerse geçmiş dosyaların
  korunması), post-compromise security.
- Yan kanal sertleştirmesi (maskeleme, sabit zamanlama kanıtı) ve tam bellek kilitleme
  kapsamı (uzun ömürlü anahtar nesneleri, çekirdek dump'ları, hibernation) kapsam dışıdır;
  yalnızca kısa ömürlü tamponlarda en iyi çaba `mlock`/`VirtualLock` vardır.
- Resmi FIPS 203/204 sertifikasyonu/tam ACVP uyumu, bağımsız denetim, biçim kararlılığı.
- Kullanıcı kimlik doğrulaması dışındaki yetkilendirme, çok kişili politika.
- age v1 ve OpenPGP köprüleri ayrı klasik yollardır: RFC 9980 kuantum sonrası OpenPGP,
  OpenPGP güven ağı, iptal/son kullanma politikası veya clearsigned düz metin çıkarımı
  yoktur. OpenPGP imzalama (`openpgp-sign`) ve imzalı+şifreli mesajlar
  (`openpgp-encrypt --sign-key`) v2.4.0'da; parola tabanlı (simetrik) mesajlar (isteğe
  bağlı imzalı) v2.5.0'da yayınlandı. age tarafında `age1pq1`, `ssh-rsa` veya plugin
  desteği yoktur.

Ayrıntılı tehdit listesi ve artık riskler: [THREAT_MODEL.md](THREAT_MODEL.md).

## 7. Güncel durum (v2.6.0)

- **Testler ve CI:** Windows'ta 106, Unix'te 108 Rust testi (`cargo test --all-targets`)
  ve bir doctest. Ayrıca `clippy -D warnings`, `cargo deny`, Test Me v11 (86 kontrol),
  age 1.4.0 interop, sabitlenmiş
  C2SP/CCTV testkit'i (128 geçti, 19 PQ vektörü atlandı), GnuPG 2.4.9 OpenPGP interop
  ve yerel TPM 2.0 kontrolü (12/12; barındırılan CI'da değil). Koşu kimlikleri ve güncel
  sayılar için [STATUS](STATUS.md) belgesine bakın.
- **Biçim ve tehdit tasarımı:** v1/v2 konteynerleri, hibrit KEM/imza transcript'leri,
  AES-256-GCM parça çerçevelemesi ve JSON çıktıları bu dosya, [FORMAT](FORMAT.md) ve
  [THREAT_MODEL](THREAT_MODEL.md) belgelerinde anlatılır. SMT modeli yedi
  çerçeveleme/alan-ayırma kontrolünü; yedi libFuzzer hedefi ayrıştırma, şifre çözme,
  anahtar kodlama, imza ve mutasyon yollarını kapsar. rpgp, TPM, OpenPGP imzalama,
  simetrik mesaj veya kurtarma yolları için yeni bir v2.4.0–v2.6.0 fuzz kampanyası
  koşulmadı.
- **Anahtar yönetimi:** Argon2id korumalı `.sdrk` dosyaları, `passwd` ile yerinde
  rotasyon, yerel imzalayan güven deposu, isteğe bağlı TPM mühürlü parola ve kimlik
  parolası için çevrimdışı N-of-K eşikli kurtarma paylaşımları (v2.6.0; GF(256) üzerinde
  Shamir, paylaşımlarda parola doğrulayıcı yok, kurtarma servisi değil). KMS/HSM,
  donanım destekli Sable anahtarları, ssh-agent veya escrow servisi yoktur.
- **Birlikte çalışabilirlik:** klasik age v1 (X25519, scrypt, `ssh-ed25519`, ASCII
  armor) ve klasik OpenPGP (SEIPD v1 şifreleme/çözme; gömülü, yalnız imzalı,
  clearsigned ve ayrık imzaların açık sertifikalı doğrulaması; v2.4.0'da `openpgp-sign`
  ile ayrık/clearsigned/yalnız imzalı imzalama ve `openpgp-encrypt --sign-key` ile
  imzalı+şifreli mesajlar; v2.5.0'da `--symmetric` ile parola tabanlı (simetrik) ve
  imzalı+simetrik mesajlar). Bu yollar Sable
  konteynerlerinden ayrıdır ve kuantum sonrası değildir.
- **Tedarik zinciri ve dağıtım:** CycloneDX 1.5 SBOM (255 bileşen / 256 düğüm),
  `cargo deny`, kontrollü yerel tekrarlanabilirlik ve bloklayıcı barındırılan Windows
  tekrarlanabilirliği, yedi platform ZIP'i, crates.io, Homebrew, kurucular ve winget
  manifestleri. CI'da derlenen altı platform etiketi GitHub/Sigstore build-time SLSA
  provenance taşır (7 ZIP doğrulandı); yerel Windows GNU paketi ve birleşik sürüm dosyaları
  sürüm dosyası attestation'ı taşır. Kod imzalama veya notarization yoktur. Bkz.
  [RELEASE_PROCESS](RELEASE_PROCESS.md) ve [PROVENANCE](PROVENANCE.md).
- **Belgeler:** güncel kullanıcı belgeleri İngilizce/Türkçe çiftler halinde tutulur.
  Bazı katkıcı belgeleri ve tarihsel doğrulama kayıtları yalnız İngilizcedir. README
  demo GIF'i `scripts/make_demo.py` tarafından üretilir.
- **Sonraki adımlar:** [ROADMAP_NEXT](ROADMAP_NEXT.md).
