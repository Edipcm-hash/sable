# Sable Tel Biçimi — Sürüm 1 ve 2

> **Türkçe** | [English](FORMAT.en.md)

> Durum: v2.3.0 Beta / Experimental (Blue Beetle — Anahtar Yönetimi ve Birlikte Çalışabilirlik Sürümü) — tel v1/v2 ve
> kimlik v1/v2 **v2.0'dan beri değişmedi**; Beta / Experimental etiketi sürdükçe biçim
> dış geri bildirimle değişebilir (bkz. docs/COMPATIBILITY.md).
> Tüm çok baytlı tamsayılar **küçük endian**'dır (açıkça belirtilmedikçe).
> Boyutlar bayttır. Bu belgede "MUST" gereklilik, "SHOULD" öneri anlamındadır.

Biçimler: konteyner (`.sdr`; v1 imzasız, v2 imzalı), gizli kimlik dosyası (`.sdrk`;
v1 şifreleme, v2 şifreleme+imza), şifreleme açık anahtarı (`.sdrpub`) ve gönderen imza
açık anahtarı (`.sigpub`).

v2.0 Beta / Experimental (Terra — Dağıtım ve ASCII Armor Sürümü) konteyner biçiminde
hiçbir şeyi değiştirmez: tel v1/v2, kimlik v1/v2 ve bu belgedeki tüm offset/boyutlar
v1.9 ile bayt bayt aynıdır. **Format-Frozen** etiketi kaldırıldı; Beta / Experimental
etiketi sürdükçe gelecek v2.x sürümleri biçimi değiştirebilir. v2.1–v2.3.0'da tel
biçiminde değişiklik yapılmadı.

## 1. Açık anahtar metni (`.sdrpub`)

Tek satırlık ASCII metin:

```text
sable-pub-v1:<hex>
```

- `<hex>`: 1216 baytlık birleşik açık anahtarın küçük harfli onaltılık gösterimi
  (2432 hex karakter).
- Birleşik açık anahtar = `x25519_pk (32 B) || ml_kem_768_ek (1184 B)`.
- Okuyucu baştaki/sondaki boşluğu (satır sonları dahil) atar; gövdede boşluk kabul etmez.
- ML-KEM-768 kapsülleme anahtarı 1184 bayt, X25519 açık anahtarı 32 bayttır.
- Açık anahtar dosyası bir kez yazılır; `keygen` varsayılan olarak `--out` dosyasının
  uzantısını `.sdrpub` yapar (ör. `alice.sdrk` → `alice.sdrpub`).

### 1.1 Gönderen imza açık anahtarı (`.sigpub`) — v0.2

```text
sable-sign-pub-v1:<hex>
```

- `<hex>`: 1984 baytlık birleşik imza doğrulama anahtarının küçük harfli onaltılık
  gösterimi (3968 hex karakter).
- Birleşik anahtar = `ed25519_pk (32 B) || ml_dsa_65_pk (1952 B)`.
- Parmak izi = `SHA-256("sable/v1/signer-fingerprint" || ed25519_pk || ml_dsa_65_pk)`
  (32 B). CLI `identity <dosya>` her iki açık anahtar türünü de tanır.
- `keygen` varsayılan olarak `.sdrpub` yolundan `.sigpub` uzantılı yolu türetir
  (ör. `alice.sdrpub` → `alice.sigpub`); `--signer-public-out` ile değiştirilebilir.
- Anahtarın kime ait olduğu bu dosyayla kendiliğinden kanıtlanmaz; parmak izi güvenilir
  kanaldan doğrulanmalıdır.

Türetilen değerler:

```text
recipient_id = SHA-256("sable/v1/recipient-id" || x25519_pk || ml_kem_768_ek)[0..16]
fingerprint  = SHA-256("sable/v1/identity-fingerprint" || x25519_pk || ml_kem_768_ek)  (32 B)
```

`recipient_id` 16 bayttır, `inspect` ve sarmalarda alıcıyı eşlemek için kullanılır;
güvenlik kararı için tek başına yeterli değildir. Tam parmak izi bant dışı doğrulanmalıdır.

## 2. Gizli kimlik dosyası (`.sdrk`)

Toplam uzunluk: v1'de **2498 bayt** (50 başlık + 2432 şifreli blok + 16 GCM etiketi),
v2'de **2562 bayt** (50 başlık + 2496 şifreli blok + 16 GCM etiketi).

### 2.1 Başlık (50 bayt)

| Offset | Boyut | Alan | Değer / not |
|---:|---:|---|---|
| 0 | 4 | sihir | ASCII `SBLK` |
| 4 | 2 | sürüm | 1 (yalnızca şifreleme) veya 2 (şifreleme + imza) |
| 6 | 2 | KDF kimliği | 1 = Argon2id |
| 8 | 2 | AEAD kimliği | 1 = AES-256-GCM |
| 10 | 4 | `m_cost` | Argon2id bellek maliyeti, KiB |
| 14 | 4 | `t_cost` | Argon2id yineleme sayısı |
| 18 | 4 | `p_cost` | Argon2id paralellik derecesi |
| 22 | 16 | `salt` | rastgele tuz |
| 38 | 12 | `nonce` | AES-GCM nonce (rastgele) |
| 50 | 2432 / 2496 | `ciphertext` | v1'de gizli blok 2432 B, v2'de 2496 B; + 16 B GCM etiketi |
| 2498 / 2562 | — | son | v1'de 2498, v2'de 2562 bayt |

### 2.2 Anahtar türetme ve AEAD

```text
KDF girdisi = ASCII "sable/v1/identity-file-aead-key" || parola (UTF-8 baytları)
file_key    = Argon2id(version = 0x13, m_cost KiB, t_cost, p_cost,
                       password = KDF girdisi, salt = salt, output = 32 B)
```

- `file_key` AES-256-GCM anahtarıdır.
- AAD = başlığın 50 baytı.
- AEAD nonce = `nonce` (12 B).
- v1 düz metin bloğu = `identity_secret_v1 (2432 B)`:
  - `0..32`: X25519 gizli anahtarı (32 B),
  - `32..2432`: ML-KEM-768 çözümleme anahtarı (2400 B, FIPS 203 kodlaması).
- v2 düz metin bloğu = `identity_secret_v2 (2496 B)`:
  - `0..2432`: v1 gövdesi (X25519 gizli + ML-KEM-768 DK),
  - `2432..2464`: Ed25519 gizli tohumu (32 B),
  - `2464..2496`: ML-DSA-65 gizli tohumu (32 B). Genişletilmiş ML-DSA gizli anahtarı
    FIPS 204 `ML-DSA.KeyGen_internal(seed)` ile bu tohumdan türetilir.
- Şifreli blok = düz metin (v1 2432 / v2 2496 B) || GCM etiketi (16 B).
- `keygen` yeni kimlikleri v2 üretir. v1 kimlik dosyaları okunabilir; imza anahtarı
  içermedikleri için `--sign` ile kullanılamazlar.

### 2.3 Okuyucu doğrulamaları

- Toplam uzunluk sürüme göre tam 2498 (v1) veya 2562 (v2) olmalıdır.
- Sihir `SBLK`, sürüm 1 veya 2, KDF 1, AEAD 1 olmalıdır; diğerleri `Unsupported` hatasıdır.
- Argon2id parametreleri güvenli aralıklarda olmalıdır: `m_cost` 8192..=262144 KiB,
  `t_cost` 1..=16, `p_cost` 1..=8 ve `m_cost >= 8 * p_cost`. Bu, kötü niyetli dosyanın
  bellek bombasına dönüşmesini engeller.
- Yapısal olarak geçerli bir başlıktaki veya şifreli bloktaki değişiklik (AEAD
  doğrulaması başarısız) `Authentication` hatası verir; parola doğru olsa bile.
  Sihir, sürüm, KDF/AEAD kimliği, uzunluk veya parametre aralığı gibi yapısal
  ihlaller `Format`/`Unsupported` döner.
- Parola boş olamaz. CLI anahtar üretiminde en az 8 karakter ister; kütüphane yalnızca
  boş olmama kuralını uygular.

Varsayılan Argon2id parametreleri: `m_cost = 19456` KiB, `t_cost = 2`, `p_cost = 1`.
CLI bunları `--argon-mem-kib`, `--argon-t`, `--argon-p` ile değiştirebilir.

## 3. Konteyner (`.sdr`)

```text
+----------------------------------------------------------+
| Sabit başlık (39 bayt)                                   |
+----------------------------------------------------------+
| Alıcı girdisi 1 (1196 bayt)                              |
| ...                                                      |
| Alıcı girdisi N (1196 bayt)                              |
+----------------------------------------------------------+
| Parça 0: u32 ct_len | u8 son_bayrağı | ct (ct_len bayt)  |
| Parça 1 ...                                              |
+----------------------------------------------------------+
| [Yalnızca v2] İmza footer'ı (5365 bayt)                 |
+----------------------------------------------------------+
```

v1 = **imzasız** konteyner (yukarıdaki footer yoktur). v2 = **imzalı** konteyner;
son parça çerçevesinden hemen sonra sabit uzunlukta imza footer'ı gelir. v2'de
footer zorunludur; v1'de footer bulunamaz.

### 3.1 Sabit başlık (39 bayt)

| Offset | Boyut | Alan | Değer / not |
|---:|---:|---|---|
| 0 | 4 | sihir | ASCII `SBLE` |
| 4 | 2 | sürüm | 1 (imzasız) veya 2 (imzalı) |
| 6 | 2 | suite | 1 = X25519+ML-KEM-768 / HKDF-SHA-256 / AES-256-GCM |
| 8 | 4 | `chunk_size` | 65536 (v1 sabiti) |
| 12 | 8 | `nonce_prefix` | rastgele |
| 20 | 1 | ayrılmış | 0 olmalı |
| 21 | 2 | `recipient_count` | N, 1..=1024 |
| 23 | 16 | `file_id` | rastgele |

Toplam = 39 bayt. `recipient_count` alanı offset 21'dedir. Başlığın tamamı
`39 + 1196*N` bayttır.

### 3.2 Alıcı girdisi (1196 bayt)

| Girdi içi offset | Boyut | Alan |
|---:|---:|---|
| 0 | 16 | `recipient_id` |
| 16 | 32 | `eph_x25519_pub` (geçici X25519 açık anahtarı) |
| 48 | 1088 | `mlkem_ct` (ML-KEM-768 şifreli metni) |
| 1136 | 12 | `wrap_nonce` (AES-GCM nonce) |
| 1148 | 48 | `wrapped_cek` (32 B şifreli CEK + 16 B GCM etiketi) |

Toplam = 1196 bayt.

### 3.3 Alıcı başına CEK sarma

Şifreleyen, alıcının açık anahtarını `x25519_pk || mlkem_ek` olarak bilir.

```text
eph_sk, eph_pk  = taze X25519 anahtar çifti (her alıcı girdisi için)
ss_x            = X25519(eph_sk, alıcı_x25519_pk)     // 32 B, katkısız (hepsi sıfır) ise reddet
(mlkem_ct, ss_ml) = ML-KEM-768.Encaps(alıcı_mlkem_ek)  // ss_ml 32 B

IKM = ss_x || ss_ml || eph_pub(32) || mlkem_ct(1088)
      || alıcı_x25519_pk(32) || alıcı_mlkem_ek(1184)   // toplam 2400 B

info = "sable/v1/hkdf-hybrid-kem-to-kek" (v1)
       veya "sable/v2/hkdf-hybrid-kem-to-kek" (v2)
KEK = HKDF-SHA-256(salt = file_id,
                   IKM = IKM,
                   info = info)[0..32]

wrap_nonce = rastgele 12 B
wrap_aad   = sabit_başlık (39 B) || recipient_id (16 B) || eph_pub (32 B)
             || mlkem_ct (1088 B) || wrap_nonce (12 B)

wrapped_cek = AES-256-GCM(anahtar = KEK, nonce = wrap_nonce,
                          düz metin = CEK (32 B), aad = wrap_aad)
              // 32 B şifreli + 16 B etiket = 48 B
```

`CEK` dosya başına rastgele 32 bayttır. Her alıcı girdisi kendi taze geçici X25519
anahtarını ve kendi ML-KEM kapsüllemesini kullanır. Çözümleme tarafında aynı formüller
alıcının gizli anahtarlarıyla yeniden hesaplanır:

```text
ss_x  = X25519(alıcı_x25519_sk, eph_pub)
ss_ml = ML-KEM-768.Decaps(alıcı_mlkem_dk, mlkem_ct)
KEK   = yukarıdaki gibi
CEK   = AES-256-GCM.Open(KEK, wrap_nonce, wrapped_cek, aad = wrap_aad)
```

ML-KEM-768 çözümlemesi FIPS 203'teki örtük reddetme (implicit rejection) davranışı
uyarınca "hata" döndürmez; yanlış şifreli metin sahte bir paylaşılan sır üretir ve sarma
AEAD'si başarısız olur. Bu yüzden dışarıya genel `Authentication` hatası verilir.

### 3.4 Parçalar

Her parça çerçevesi:

| Alan | Boyut | Not |
|---|---:|---|
| `ct_len` | 4 | şifreli metin + etiket uzunluğu; 16..=65552 |
| `final` | 1 | 0 = devam, 1 = son parça |
| `ciphertext` | `ct_len` | AES-256-GCM çıktısı (16 B etiket dahil) |

`i` = 0'dan başlayan parça sayacı (u32).

```text
nonce = nonce_prefix (8 B) || i (4 B, büyük endian)
aad   = tam_başlık (39 + 1196*N bayt)
        || ASCII "sable/v1/chunk" (v1) veya "sable/v2/chunk" (v2)
        || i (4 B, büyük endian)
        || final_baytı (1 B: 0x00 veya 0x01)

ciphertext = AES-256-GCM(anahtar = CEK, nonce = nonce,
                         düz metin = parça (<= 65536 B), aad = aad)
```

Kurallar:

- `ct_len >= 16` ve `ct_len <= 65552` olmalıdır; düz metin uzunluğu `ct_len - 16`'dır.
- `final = 0` olan parçaların düz metin uzunluğu **tam 65536** olmalıdır.
- `final = 1` olan parçanın düz metin uzunluğu 0..=65536 olabilir. Boş dosya tek bir
  son parçadır (düz metin 0 bayt, `ct_len = 16`).
- v1'de `final = 1` parçasından sonra akışta başka bayt olmamalıdır. v2'de hemen
  imza footer'ı gelmeli, footer'dan sonra başka bayt gelmemelidir.
- Sayaç taşması (2³² parça) hata verir; pratikte dosya boyutu sınırı çok büyüktür.
- Başlık her parçanın AAD'sinde olduğundan alıcı listesi, `file_id`, parametreler veya
  sarmalar değiştirilirse parça doğrulaması başarısız olur.
- Parça sırası nonce ve AAD'deki sayaçla bağlıdır; parçaların yeri değiştirilemez,
  tekrarlanamaz veya atlanamaz.

Şifre çözücü, `final = 1` gelene kadar parça okumaya devam eder. Bu noktadan önce EOF
gelirse biçim hatası; v1'de son parçadan sonra veri gelirse yine biçim hatası verir.
v2'de son parçadan sonra footer okunur, iki imza da doğrulanır; footer'dan sonra
veri gelirse biçim hatası verir. Parça
kimlik doğrulaması başarısız olursa `Authentication` hatası döndürülür ve o parça
`output`'a yazılmaz. Önceki parçalar yazılmış olabileceğinden CLI geçici dosya kullanır.

### 3.5 Okuyucu sınırları ve hata ayrımı

| Durum | Hata |
|---|---|
| İlk 39 bayt okunamıyor / sihir farklı | `Format` |
| Sürüm 1/2 dışı, suite ≠ 1, chunk_size ≠ 65536 | `Unsupported` |
| Ayrılmış bayt ≠ 0, alıcı sayısı 0 veya > 1024 | `Format` |
| Alıcı girdileri eksik | `Format` |
| Alıcı eşleşmiyor veya sarma AEAD'si başarısız | `Authentication` |
| Parça çerçevesi kesik, uzunluk/bayrak/sıra kuralı ihlali, sonradan veri | `Format` |
| Parça GCM etiketi başarısız | `Authentication` |
| Alıcı kimliği çakışması (aynı kimlik iki kez) | şifreleyicide `Key` hatası |
| v2 footer sihri/sürümü/suite'i geçersiz veya footer kesik | `Format` / `Unsupported` |
| v2 footer'daki açık anahtar veya imza kodlaması geçersiz | `Signature` |
| v2 Ed25519 veya ML-DSA-65 imzası doğrulanamadı (her ikisi de gerekli) | `Signature` |

Hata mesajları hangi alıcının veya hangi alanın başarısız olduğunu ayırt etmez.
`inspect` yalnızca başlığı okur; kriptografik doğrulama yapmadığını kullanıcıya bildirir.

### 3.6 v2 gönderen imzası footer'ı (5365 bayt)

Son parça çerçevesinin hemen ardından gelir. Tüm alanlar küçük endian'dır:

| Footer içi offset | Boyut | Alan |
|---:|---:|---|
| 0 | 4 | sihir: ASCII `SBSL` |
| 4 | 2 | footer sürümü = 1 |
| 6 | 2 | imza suite = 1 (Ed25519 + ML-DSA-65) |
| 8 | 32 | `ed25519_pk` |
| 40 | 1952 | `ml_dsa_65_pk` (FIPS 204 kodlaması) |
| 1992 | 64 | `ed25519_sig` |
| 2056 | 3309 | `ml_dsa_65_sig` |
| 5365 | — | son |

İmzalanan özet:

```text
container_prefix = başlık (39 + 1196*N B) || tüm parça çerçeveleri (son parça dahil)
footer_prefix    = footer'ın 0..1992 baytı (sihir..ml_dsa_65_pk)
digest           = SHA-512( ASCII "sable/v2/signature" || container_prefix || footer_prefix )
```

- `digest` 64 bayttır. Ed25519 ve ML-DSA-65 (pure, boş bağlam) aynı 64 baytlık özeti
  imzalar; her iki imza da zorunludur ve bağımsız olarak doğrulanır. Biri geçersizse
  tüm konteyner reddedilir (`Error::Signature`).
- İmza, şifreli konteynerin tamamını (başlık, alıcı girdileri, tüm parça çerçeveleri)
  ve imza açık anahtarlarını bağlar. Footer'ın Ed25519/ML-DSA imza alanları
  footer_prefix dışındadır; yine de değiştirilirlerse imza doğrulaması başarısız olur.
- Footer AEAD AAD'sine dahil değildir; güvenilirliği imza doğrulamasından gelir.
  Bu yüzden `decrypt` akışında düz metin parçaları yazılmaya başlandıktan sonra imza
  doğrulaması yapılabilir; başarısızlıkta bile `output`'a kısmi düz metin yazılmış
  olabilir. CLI çıktıyı geçici dosyada tutar ve ancak tüm işlem başarılıysa yayımlar.
- Footer'daki açık anahtar self-contained'dır; bir dosyanın "bir anahtar tarafından
  imzalandığını" doğrulamak için yeterlidir. Anahtarın kime ait olduğu için `.sigpub`
  parmak izi bant dışı doğrulanmalı veya `--from <alice.sigpub>` ile beklenen anahtar
  sabitlenmelidir.
- İmza üretimi: `encrypt_signed` (kütüphane) / `sable encrypt --sign <kimlik>` (CLI).
  v0.2'de her konteynerde tek bir imza açık anahtarı/çifti vardır.

### 3.1 ASCII armor

`sable encrypt --armor` aynı ikili konteyneri UTF-8 metin zarfına sarar:

```text
-----BEGIN SABLE MESSAGE-----
<konteynerin Base64'ü, satırda 64 sütun>
-----END SABLE MESSAGE-----
```

- Yük, bu belgede anlatılan olağan ikili konteynerdir; armor hiçbir başlık, footer, AAD
  veya doğrulama kuralını değiştirmez.
- Base64 standart alfabe ve `=` dolgusu kullanır; satırlar 64 karakterdir, son satır
  kısa olabilir. Başlangıç/bitiş işaretleri tam olmalıdır. Blok çevresindeki ve Base64
  satırları arasındaki boş satırlar yok sayılır; başka herhangi bir Base64 dışı veri
  reddedilir.
- `decrypt`, `verify` ve `inspect` başlangıç işaretini otomatik algılar ve geçici bir
  ikili dosyaya çözer; `encrypt` üzerindeki `--armor` tek çıktı anahtarıdır.
- Armor bir kodlamadır; şifreleme veya imza değildir. Gerçekliği yalnızca alttaki
  konteynerin AEAD ve isteğe bağlı gönderen imzasından gelir.

### 3.2 SSH Ed25519 alıcı suite'i (suite 2, classical-only)

Suite kimliği `2` (`SUITE_X25519_SSH_ED25519_AES256GCM`), `sable encrypt -R
<ssh-ed25519.pub>` ile seçilen açıkça **classical-only** alıcı yoludur. **ML-KEM
içermez**; kuantum sonrası alıcı şifrelemesi olarak değerlendirilmemelidir. Sürüm 1
(imzasız) ve 2 (imzalı) kullanılabilir; v2 gönderen imzası yine Ed25519 + ML-DSA-65'tir.

- Başlık ve alıcı girdisi boyutları değişmez. Başlık `suite` alanı `2` olmalıdır. Her
  girdide `mlkem_ct` (1088 bayt) sıfır olmalıdır; alıcı işaretçisinde `x25519` =
  dönüştürülmüş Ed25519 açık anahtarı, `mlkem_ek` = 1184 sıfır bayt. `recipient_id =
  SHA-256("sable/v1/recipient-id" || x25519 || 1184 sıfır bayt)`, suite 1 ile aynı işlev.
- `ephemeral_pub` taze bir X25519 açık anahtarıdır; `shared_x = X25519(ephemeral_secret,
  recipient_x25519)` (katkısızsa reddedilir). ML-KEM paylaşılan sırrı yoktur.
- `IKM = shared_x || ephemeral_pub || recipient_x25519` (32 + 32 + 32 bayt).
  `KEK = HKDF-SHA-256(salt=file_id, IKM, info="sable/v1/hkdf-x25519-ssh-to-kek")` (sürüm
  1) veya `"sable/v2/hkdf-x25519-ssh-to-kek"` (sürüm 2). CEK sarma (AES-256-GCM, nonce
  `wrap_nonce`, AAD `wrap_aad`) ve parçalı yük suite 1 ile aynıdır; sıfır `mlkem_ct`
  baytları wrap AAD'dedir.
- Özel taraf Ed25519 tohumunu `ed25519-dalek`'in X25519 skaler sözleşmesiyle dönüştürür;
  `ssh-key` OpenSSH Ed25519 açık/gizli anahtarlarını ayrıştırır. RSA/ECDSA anahtarları
  ve SSH sertifikaları reddedilir. Sable ve SSH alıcıları tek konteynerde karıştırılamaz.
- **Güvenlik:** alıcı gizliliği yalnız klasik X25519'dur. X25519'un kuantum kırılmasına
  dayanmaz ve ileri gizlilik sağlamaz. Bkz. [SSH_KEYS](SSH_KEYS.md).

## 4. Sürümleme ve genişletilebilirlik

- `version` ve `suite` alanları ayrı ayrıdır. Sürüm 1 (imzasız) ve sürüm 2 (imzalı),
  suite 1 (hibrit X25519 + ML-KEM-768) veya suite 2 (klasik X25519-SSH) kabul eder.
  Bilinmeyen değerler sessizce yorumlanmaz, reddedilir.
- Yeni primitif veya parametre seti yeni suite kimliği gerektirir. Eski dosyaları
  okunabilir tutmak bir hedeftir; ancak Beta / Experimental etiketi sürdükçe garanti
  edilmez.
- Başlıktaki `file_id` ve `nonce_prefix` rastgeledir; dosyalar birbirinden bağımsız
  anahtarlarla şifrelenir.
- AAD'lerdeki `"sable/v1/..."` ve `"sable/v2/..."` alan adları bağlam ayrımı (domain
  separation) içindir; v1 ve v2 farklı HKDF info ve parça AAD alan adları kullanır.

## 5. Test vektörü durumu

Kayıtlı deterministik konteyner KAT'ları vardır (`tests/known_answer.rs`, 3 altın
özet). NIST ACVP internal-projection vektörleri 115 ML-KEM-768/ML-DSA-65 vakasını
kapsar (`tests/acvp.rs`, `tests/vectors/`). v1.2'den beri bağımsız primitif vektörleri
de test edilir (`tests/primitive_vectors.rs`): RFC 5869 HKDF-SHA-256, RFC 7748 X25519,
RFC 8032 Ed25519, RFC 9106 Argon2id ve NIST AES-256-GCM. v1.2'den beri fuzz paketi
ayrıca `valid_structural` hedefini (uzunluk değiştiren yapısal mutasyonlar) ve
commit'li bir seed corpus'u (`fuzz/corpus_seed/`) içerir; konteyner biçiminin kendisi
değişmemiştir. Resmi ACVP doğrulaması / FIPS sertifikasyonu kapsam dışıdır.
