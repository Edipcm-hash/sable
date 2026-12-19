# Sable — Mimari ve Tasarım

> Durum: v0.1.0 MVP. Bağımsız denetim yok. Bu belge tasarımı anlatır; güvenlik
> iddiası olarak okunmamalıdır. Tehditler ve karşı önlemler
> [THREAT_MODEL.md](THREAT_MODEL.md) dosyasındadır.

## 1. Hedef ve yaklaşım

Sable'ın hedefi, bir dosyayı **alıcının uzun vadeli açık anahtarına** şifrelemek ve yalnızca
o alıcının gizli anahtarıyla çözülebilir kılmaktır. "Kuantum sonrası" gereksinim, klasik
kriptonun kırılacağı varsayımı altında da gizliliği korumaktır (harvest-now-decrypt-later
dahil).

Temel karar: **kendi primitifimizi tasarlamıyoruz.** Blok şifre, hash, KEM veya imza icat
etmek yerine standart primitiflerin olgun uygulamalarını birleştiriyor, kendi biçimimizi,
protokolümüzü ve anahtar yönetimimizi yazıyoruz. Kullanıcının ilk önerdiği "S-box/round
tasarımı, 2 kat round, SP 800-22 testleri" gibi adımlar üretim yolu değildir; öğrenme
amaçlı ayrı bir araştırma hattına aittir (bkz. [ROADMAP.md](ROADMAP.md)).

Neden hibrit?

- **X25519** klasik güvenlik sağlar; olgun ve hızlıdır. Kuantum bilgisayarında Shor
  algoritmasına karşı korumasızdır.
- **ML-KEM-768** (FIPS 203, NIST güvenlik kategorisi 3) kafes tabanlı kuantum sonrası
  KEM'dir.
- İkisinin paylaşılan sırları aynı anahtara bağlanır. En az bir bileşen güvenli kaldığı
  sürece gizlilik korunmayı hedefler; yeni kuantum sonrası şemalara geçişte klasik
  güvenlikten de ödün verilmez. (Hibrit birleştirme kurgusu bağımsız incelenmemiştir.)

Simetrik tarafta AES-256-GCM ve SHA-256/HKDF kullanılır. Grover, kaba kuvvet saldırısını
karekök hızlandırır; AES-256 bu bağlamda ~128 bit güvenlik hedefiyle seçilmiştir. Yeni
bir blok şifre tasarlamak kuantum sonrası dayanıklılık sağlamaz.

## 2. Modüller

| Modül | Sorumluluk |
|---|---|
| `src/identity.rs` | X25519 + ML-KEM-768 gizli/açık anahtar çifti; açık anahtar metni; 16 baytlık alıcı kimliği ve SHA-256 parmak izi; Argon2id + AES-256-GCM ile `.sdrk` sarması |
| `src/container.rs` | Hibrit KEM sarması, HKDF, 64 KiB parçalı AES-256-GCM akışı, başlık kodlama/doğrulama, `inspect` |
| `src/error.rs` | Genel hata türleri; kimlik doğrulama hataları tek tip mesajla döner |
| `src/main.rs` | `keygen`, `encrypt`, `decrypt`, `inspect`, `identity` komutları; geçici dosya + yeniden adlandırma ile çıktı (`--force` yolunda önce silme); parola okuma |
| `tests/roundtrip.rs` | Uçtan uca, parça sınırları, bozulma, yanlış anahtar, biçim reddi testleri |
| `tests/cli.rs` | Gerçek ikiliyle süreç seviyesinde CLI testleri |

Kütüphane `#![forbid(unsafe_code)]` içerir. Kriptografik işlemler için kullanılan başlıca
kütüphaneler: `ml-kem 0.2.3` (RustCrypto, `zeroize` özelliği açık), `x25519-dalek 2.0.1`,
`aes-gcm 0.10.3`, `hkdf 0.12.4`, `sha2 0.10.9`, `argon2 0.5.3`. Sürümler `Cargo.lock`
içinde pinlidir.

## 3. Anahtar hiyerarşisi

```text
Kimlik (Identity)
├── X25519 gizli anahtarı (32 B)  ── açık anahtar (32 B)
└── ML-KEM-768 çözümleme (dk, 2400 B) ── kapsülleme anahtarı (ek, 1184 B)

RecipientPublic = X25519_pk (32 B) || ML-KEM-768_ek (1184 B)   = 1216 B
recipient_id    = SHA-256("sable/v1/recipient-id" || RecipientPublic)[0..16]
fingerprint     = SHA-256("sable/v1/identity-fingerprint" || RecipientPublic)

Dosya başına:
  file_id  (16 B, rastgele)        nonce_prefix (8 B, rastgele)
  CEK      (32 B, rastgele)        ← içerik anahtarı
  Alıcı başına:
    eph X25519 anahtar çifti (geçici)
    ML-KEM-768 kapsüllemesi → ss_ml (32 B)
    ss_x = X25519(eph_sk, alıcı_pk) (32 B)
    KEK  = HKDF-SHA-256(salt=file_id,
                        ikm=ss_x||ss_ml||eph_pk||mlkem_ct||alıcı_pk||alıcı_ek,
                        info="sable/v1/hkdf-hybrid-kem-to-kek")[0..32]
    wrapped_CEK = AES-256-GCM(KEK, wrap_nonce, CEK, aad=wrap_aad)
```

`wrap_aad` = sabit başlık (39 B) || recipient_id (16 B) || eph_pk (32 B) ||
`mlkem_ct` (1088 B) || `wrap_nonce` (12 B). Ayrıntılı tel biçimi: [FORMAT.md](FORMAT.md).

`.sdrk` gizli anahtar dosyası dosyada açık parola tutmaz: parola + 16 baytlık tuz ile
Argon2id (varsayılan 19 MiB, t=2, p=1) 32 baytlık anahtar türetir; gizli anahtar bloğu
(2432 B) AES-256-GCM ile mühürlenir, başlık AAD'dir. Bu dosyanın parolasını kaybetmek
veri kaybıdır.

## 4. Akışlar

### 4.1 Anahtar üretimi (`keygen`)

1. `OsRng` ile X25519 ve ML-KEM-768 anahtar çiftleri üretilir.
2. Açık anahtar dosyası yazılır (önce); gizli anahtar sarmalanıp geçici dosya üzerinden yazılır.
   Gizli dosyanın yazımı başarısız olursa açık dosya kaldırılır.
3. Kullanıcıya alıcı kimliği ve tam SHA-256 parmak izi gösterilir. Parmak izi bant dışı
   doğrulanmalıdır; aksi hâlde anahtar değiştirme (key substitution) mümkündür.

### 4.2 Şifreleme (`encrypt` / `encrypt_with_rng`)

1. Alıcı sayısı 1..=1024 doğrulanır; aynı `recipient_id` iki kez verilemez.
2. `file_id`, `nonce_prefix`, `CEK` rastgele üretilir. Sabit başlık oluşturulur.
3. Her alıcı için taze geçici X25519 anahtarı ve ML-KEM kapsüllemesi yapılır; iki paylaşılan
   sır (ve ortak bağlam) HKDF ile 32 baytlık KEK'e dönüştürülür; CEK AES-256-GCM ile
   sarılır. Alıcı girdisi başlığa eklenir.
4. Tam başlık (sabit kısım + tüm alıcı girdileri) çıktıya yazılır.
5. Girdi 64 KiB'lik parçalara okunur. Her parça için:
   `nonce = nonce_prefix (8 B) || sayaç (4 B, big-endian)`,
   `aad = tam_başlık || "sable/v1/chunk" || sayaç || son_bayrağı`.
   Şifreli metin `u32 uzunluk | u8 son_bayrağı | ct+tag` olarak yazılır.
6. Boş dosya tek bir son parçadır (0 bayt düz metin + GCM etiketi).

Tampon 64 KiB'dır; dosya tamamı belleğe alınmaz. Çıktı CLI'da geçici dosyaya yazılır ve
işlem ancak başarıyla biterse hedef ada taşınır.

### 4.3 Şifre çözme (`decrypt`)

1. Başlık sınırlı uzunlukta okunur; sihir, sürüm, suite, parça boyutu, ayrılmış bayt ve
   alıcı sayısı doğrulanır. Desteklenmeyen sürüm/suite açıkça reddedilir.
2. Kimliğin `recipient_id` değeriyle eşleşen her alıcı girdisi için sarma açılır.
   Eşleşme yoksa veya hiçbiri açılmazsa genel `Authentication` hatası döner.
3. Parçalar sırayla okunur: bayrak/longluk doğrulanır, nonce ve AAD yeniden kurulur,
   AES-GCM ile açılır. Son olmayan parçaların tam 64 KiB olması zorunludur.
4. Son parça bayrağından sonra EOF beklenir; fazladan bayt olursa hata verilir.
5. Düz metin parçaları `output`'a yazılır. Bir parça doğrulandıktan sonra yazılır; sonraki
   parça bozuksa önceki parçalar yazılmış olabilir. CLI bu yüzden çıktıyı geçici dosyaya
   yazar ve yalnızca tüm işlem başarılı olursa yayımlar. Kütüphane kullanıcıları da aynı
   kurala uymalıdır.

## 5. Tasarım gerekçeleri ve güvenlik değişmezleri

| Karar | Gerekçe |
|---|---|
| Hibrit KEM (X25519 + ML-KEM-768) | Klasik ve kuantum sonrası varsayımlardan en az biri tutarsa gizlilik; geçiş dönemi için standart yaklaşım (TLS hibritleri gibi) |
| Her dosya için taze CEK | İçerik anahtarı dosya başına rastgele; bir dosyanın anahtarı diğerini etkilemez |
| Parça başına AEAD + sayaç | Büyük dosyalarda sınırlı bellek; yeniden sıralama/tekrar/kesme saldırılarını sayaç + son bayrağı ile engelleme |
| Başlığın tamamı AAD'de | Alıcı listesi, parametreler, file_id ve sarılmış CEK sonradan değiştirilemez |
| Sarma AAD'si alıcı girdisinin tüm alanlarını kapsar | Alıcı kimliği, geçici anahtar, KEM şifreli metni ve nonce değiştirilemez |
| Desteklenmeyen sürüm/suite'i reddetme | Sessiz downgrade yok; ileride çeviklik için ayrı kimlikler |
| Sabit üst sınırlar (alıcı ≤ 1024, parça ≤ 64 KiB+16) | Hatalı/kinetiksel veriyle bellek tüketimini sınırlama |
| Genel hata mesajları | Hangi alıcı/alanın başarısız olduğunu dışarıya sızdırmama |
| `zeroize` | Gizli anahtar, paylaşılan sır ve CEK gibi tamponları düşerken/sonrasında sıfırlama |
| `#![forbid(unsafe_code)]` | Bellek güvenliği hatalarını kaynak dil düzeyinde engelleme |
| Kendi primitifi yok | Bağımsız kriptanaliz görmemiş tasarımların riskini almama |

### Güvenlik değişmezleri (uygulamanın koruması gerekenler)

- Aynı CEK ile aynı nonce asla iki kez kullanılmaz: sayaç her parçada artar, dosya başına
  taze CEK üretilir, nonce öneki rastgeledir. Sayaç taşması hata verir.
- Alıcı girdileri yalnızca kendi AAD'leriyle açılan sarmalar üretir; bir alıcının
  sarmasını başka alıcıya taşımak doğrulamayı düşürür.
- Kimlik doğrulama başarısızsa çıktı kalıcı hâle gelmez (CLI).
- Gizli malzeme hata mesajlarına, stdout'a veya hata ayıklama çıktısına yazılmaz
  (`Identity` ve `RecipientPublic` `Debug` çıktıları sınırlıdır).

## 6. Bilinçli olarak kapsam dışı (v0.1.0)

- Gönderen imzası / karşılıklı kimlik doğrulama (ML-DSA veya hibrit imza sonraki sürüm).
- Metadata gizliliği, dolgu (padding) ile boyut gizleme.
- Anahtar değişimi protokolü, sunucu, çok kullanıcılı erişim yönetimi, anahtar rotasyonu,
  iptal, kurtarma, HSM/TPM entegrasyonu.
- İleriye dönük gizlilik (alıcı uzun vadeli anahtarı ele geçerse geçmiş dosyaların
  korunması), post-compromise security.
- Yan kanal sertleştirmesi (maskeleme, sabit zamanlama kanıtı), güvenli bellek kilitleme
  (`mlock`/`VirtualLock`), çekirdek dump'larına karşı koruma.
- Resmi FIPS/ACVP uyum testi, bağımsız denetim, biçim kararlılığı.
- Kullanıcı kimlik doğrulaması dışındaki yetkilendirme, çok kişili politika.

Ayrıntılı tehdit listesi ve artık riskler: [THREAT_MODEL.md](THREAT_MODEL.md).

## 7. Mevcut durum

- Derleme: `cargo build --offline` — başarılı (bu ortamda `scripts/build.ps1` ile).
- Testler: 18 test başarılı (5 birim, 9 entegrasyon, 3 CLI, 1 doküman testi).
- Elle CLI duman testi: kimlik üretimi, iki alıcılı şifreleme, iki alıcının da çözmesi,
  yanlış parola/anahtar reddi, başlık/gövde bozulması reddi, çıktı üzerine yazma koruması.
- Sonraki adımlar: [ROADMAP.md](ROADMAP.md).
