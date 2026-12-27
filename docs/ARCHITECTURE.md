# Sable — Mimari ve Tasarım

> **Türkçe** | [English](ARCHITECTURE.en.md)

> Durum: v1.9 Format-Frozen, Unaudited (Speedy — Verification & Prototype Release). Bağımsız denetim yok. Bu belge tasarımı anlatır; güvenlik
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
| `src/error.rs` | Genel hata türleri; kimlik doğrulama hataları tek tip mesajla döner |
| `src/main.rs` | `keygen`, `encrypt` (`--sign`), `decrypt` (`--from`, `--json`, `--require-signature`), `inspect`, `identity` komutları; geçici dosya + yeniden adlandırma ile çıktı (`--force` yolunda mevcut çıktı yedek ada taşınır ve yayın başarısız olursa geri yüklenir); parola okuma |
| `tests/roundtrip.rs` | Uçtan uca, parça sınırları, bozulma, yanlış anahtar, biçim reddi testleri |
| `tests/signing.rs` | v2 imzalı konteyner turu, sınır boyutları, imza/footer bozulma ve red testleri |
| `tests/cli.rs` | Gerçek ikiliyle süreç seviyesinde CLI testleri |

Kütüphane `#![forbid(unsafe_code)]` içerir. Kriptografik işlemler için kullanılan başlıca
kütüphaneler: `ml-kem 0.3.8` (RustCrypto, `zeroize` özelliği açık), `ml-dsa 0.1.3`
(RustCrypto, `zeroize`), `ed25519-dalek 3.0.0`, `x25519-dalek 3.0.0` (ikisi de
`curve25519-dalek 5.1.0`),
`aes-gcm 0.10.3`, `hkdf 0.13.0`, `sha2 0.11.3`, `argon2 0.5.3`. Sürümler `Cargo.lock`
içinde pinlidir. `ml-dsa` README'si bağımsız denetim yapılmadığını belirtir.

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

## 6. Bilinçli olarak kapsam dışı — v1.9 Format-Frozen, Unaudited (Speedy — Verification & Prototype Release)

- Gönderen imzasının zorunlu olması, PKI/trust anchor, anahtar sahipliği, iptal/rotasyon ve
  imza tekrarına karşı tazelik (nonce/zaman damgası). v2 isteğe bağlı imza sunar; imzasız
  v1 kabul edilir ve `--from` ancak kullanıcı isterse imzayı zorunlu kılar.
- Metadata gizliliği, dolgu (padding) ile boyut gizleme.
- Anahtar değişimi protokolü, sunucu, çok kullanıcılı erişim yönetimi, anahtar rotasyonu,
  iptal, kurtarma, HSM/TPM entegrasyonu.
- İleriye dönük gizlilik (alıcı uzun vadeli anahtarı ele geçerse geçmiş dosyaların
  korunması), post-compromise security.
- Yan kanal sertleştirmesi (maskeleme, sabit zamanlama kanıtı) ve tam bellek kilitleme
  kapsamı (uzun ömürlü anahtar nesneleri, çekirdek dump'ları, hibernation) kapsam dışıdır;
  yalnızca kısa ömürlü tamponlarda en iyi çaba `mlock`/`VirtualLock` vardır.
- Resmi FIPS 203/204 sertifikasyonu/tam ACVP uyumu, bağımsız denetim, biçim kararlılığı.
- Kullanıcı kimlik doğrulaması dışındaki yetkilendirme, çok kişili politika.

Ayrıntılı tehdit listesi ve artık riskler: [THREAT_MODEL.md](THREAT_MODEL.md).

## 7. Mevcut durum

- Derleme: `cargo build --offline` — başarılı (bu ortamda `scripts/build.ps1` ile).
- Testler: Windows'ta **38**, Unix'te **39** test başarılı (12 birim, 5 ACVP vektör, 4 CLI,
  2 sağlamlık, 9 uçtan uca, 3 imzalı konteyner, 1 deterministik known-answer, 1 JSON
  sözleşme, 1 doküman;
  Unix'e özel 1 dosya izni testi).
  `cargo clippy --all-targets -- -D warnings` ve `cargo fmt --check` temiz.
- Doğrulama: `tests/acvp.rs` NIST ACVP-Server vektörleriyle ML-KEM-768 ve ML-DSA-65
  için **115 vaka**; `tests/robustness.rs` mutasyon/rastgele girdi ve anahtar metni
  testleri; v1.2'de `tests/primitive_vectors.rs` (RFC 5869 HKDF-SHA-256, RFC 7748
  X25519, RFC 8032 Ed25519, RFC 9106 Argon2id, NIST AES-256-GCM vektörleri),
  `tests/truncation_matrix.rs` ve `tests/guards.rs` eklendi; `fuzz/` altında
  `inspect`, `decrypt`, `public_keys`, `identity`, `verify`,
  `valid_mutations` (geçerli imzalı konteyner üzerine XOR mutasyonu) hedefleri;
  `tests/known_answer.rs` sabit altyapılı deterministik konteyner/AEAD
  altın özetleri; CI `.github/workflows/ci.yml`.
- Bellek/sertleştirme: `src/mem.rs` sayfa hizalı `LockedBytes<N>` (mlock/VirtualLock,
  kilit reddedilirse yine `zeroize`); 64 KiB `LockedBuffer` parça düz metni/kimlik
  serileştirmesi, 4 KiB kullanılabilir alanlı `LockedKey` ise geçici CEK ve KEK için
  kullanılır; `examples/timing_probe.rs` keşifsel DudeCT probu (sabit zamanlılık
  kanıtı değildir).
- Performans: AES-256-GCM parça şifreleme/çözme yerinde (in-place) yapılır ve parça
  başına ciphertext tamponu yeniden kullanılır; `examples/transform_bench.rs` bellek
  içi throughput ölçümü sağlar (yaklaşık sonuçlar sürüm notlarında; gürültülü smoke).
- Kullanılabilirlik: `sable inspect <dosya> --json` başlık özetini kararlı JSON
  alanlarıyla yazar; `signature_verified` `null`'dır çünkü inspect imza doğrulamaz
  (doğrulanmış sonuç için `verify --json` / `decrypt --json` kullanın).
- Değerlendirme: `scripts/test_me.py` (Test Me v10) geçici klasörde sentetik veriyle
  black-box smoke çalıştırır (86 kontrol); `docs/TEST_ME.md` dış değerlendiriciler için L0–L7 yol
  haritasıdır; CI bu smoke betiğini de çalıştırır. Sürüm notları `release-notes/`
  klasöründe toplanır.
- Otomasyon: `sable verify <dosya> --json`, `sable identity <anahtar> --json` ve
  (v1.2) `sable decrypt <dosya> --json` başarıda kararlı JSON yazar; hatalar
  stderr + sıfır dışı çıkış kodudur ve başarı JSON'u basılmaz.
- İmza doğrulama: `sable verify <dosya> [--from <sigpub>]` v2 imzasını şifre çözmeden
  ve parola olmadan doğrular; imzalayanın parmak izini yazdırır, `--from` ile beklenen
  anahtarı sabitler, v1/bozuk/kesik konteynerleri reddeder.
- Tedarik zinciri: `scripts/generate_sbom.py` Cargo metadata'sından CycloneDX 1.5 SBOM
  üretir (`sbom.cdx.json`); `deny.toml` ile `cargo deny check` (advisory, lisans, ban,
  kaynak) CI'da çalışır. `scripts/check_reproducible.py` iki release derlemesini
  yol eşleme ve `SOURCE_DATE_EPOCH=0` ile karşılaştırır; CI'da ayrı `reproducible`
  işi vardır (kontrollü ortam kontrolü, ortamlar arası garanti değil). Belgeler
  İngilizce/Türkçe çift dosyalar ve sayfa başındaki dil bağlantılarıyla sunulur.
  `scripts/validate_sbom.py` SBOM'un yapısal tutarlılığını doğrular;
  `scripts/package_release.py` sürüm arşivi, `RELEASE_MANIFEST.json` ve
  `SHA256SUMS` üretir. Artefaktlar GitHub sürümüne eklenir; imza/SLSA provenance
  yoktur. Ayrıntılar [RELEASE_PROCESS.md](RELEASE_PROCESS.md).
  Sable Lab ayrı [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab)
  deposundadır; bu depo CI'ı Lab testlerini çalıştırmaz.
- Elle CLI duman testi: kimlik üretimi (v2 + `.sigpub`), iki alıcılı şifreleme,
  imzalı v2 şifreleme, `--from` ile imza doğrulama/yanlış gönderen reddi,
  yanlış parola/anahtar reddi, başlık/gövde/imza bozulması reddi, çıktı üzerine yazma koruması.
- Sonraki adımlar: [ROADMAP.md](ROADMAP.md).
