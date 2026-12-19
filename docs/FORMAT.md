# Sable Tel Biçimi — Sürüm 1

> Durum: deneysel MVP biçimi. 1.0 öncesi geriye uyumluluk garanti edilmez.
> Tüm çok baytlı tamsayılar **küçük endian**'dır (açıkça belirtilmedikçe).
> Boyutlar bayttır. Bu belgede "MUST" gereklilik, "SHOULD" öneri anlamındadır.

Üç biçim vardır: konteyner (`.sdr`), gizli kimlik dosyası (`.sdrk`) ve açık anahtar
metni (`.sdrpub`).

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

Türetilen değerler:

```text
recipient_id = SHA-256("sable/v1/recipient-id" || x25519_pk || ml_kem_768_ek)[0..16]
fingerprint  = SHA-256("sable/v1/identity-fingerprint" || x25519_pk || ml_kem_768_ek)  (32 B)
```

`recipient_id` 16 bayttır, `inspect` ve sarmalarda alıcıyı eşlemek için kullanılır;
güvenlik kararı için tek başına yeterli değildir. Tam parmak izi bant dışı doğrulanmalıdır.

## 2. Gizli kimlik dosyası (`.sdrk`)

Toplam uzunluk: **2498 bayt** (50 başlık + 2432 şifreli blok + 16 GCM etiketi).

### 2.1 Başlık (50 bayt)

| Offset | Boyut | Alan | Değer / not |
|---:|---:|---|---|
| 0 | 4 | sihir | ASCII `SBLK` |
| 4 | 2 | sürüm | 1 |
| 6 | 2 | KDF kimliği | 1 = Argon2id |
| 8 | 2 | AEAD kimliği | 1 = AES-256-GCM |
| 10 | 4 | `m_cost` | Argon2id bellek maliyeti, KiB |
| 14 | 4 | `t_cost` | Argon2id yineleme sayısı |
| 18 | 4 | `p_cost` | Argon2id paralellik derecesi |
| 22 | 16 | `salt` | rastgele tuz |
| 38 | 12 | `nonce` | AES-GCM nonce (rastgele) |
| 50 | 2432 | `ciphertext` | gizli blok (2432 B) + GCM etiketi (16 B) |
| 2498 | — | son | toplam 2498 bayt |

### 2.2 Anahtar türetme ve AEAD

```text
KDF girdisi = ASCII "sable/v1/identity-file-aead-key" || parola (UTF-8 baytları)
file_key    = Argon2id(version = 0x13, m_cost KiB, t_cost, p_cost,
                       password = KDF girdisi, salt = salt, output = 32 B)
```

- `file_key` AES-256-GCM anahtarıdır.
- AAD = başlığın 50 baytı.
- AEAD nonce = `nonce` (12 B).
- Düz metin bloğu = `identity_secret (2432 B)`:
  - `0..32`: X25519 gizli anahtarı (32 B),
  - `32..2432`: ML-KEM-768 çözümleme anahtarı (2400 B, FIPS 203 kodlaması).
- Şifreli blok = düz metin (2432 B) || GCM etiketi (16 B) = 2448 B.

### 2.3 Okuyucu doğrulamaları

- Toplam uzunluk tam 2498 olmalıdır.
- Sihir `SBLK`, sürüm 1, KDF 1, AEAD 1 olmalıdır; diğerleri `Unsupported` hatasıdır.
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
```

### 3.1 Sabit başlık (39 bayt)

| Offset | Boyut | Alan | Değer / not |
|---:|---:|---|---|
| 0 | 4 | sihir | ASCII `SBLE` |
| 4 | 2 | sürüm | 1 |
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

KEK = HKDF-SHA-256(salt = file_id,
                   IKM = IKM,
                   info = ASCII "sable/v1/hkdf-hybrid-kem-to-kek")[0..32]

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
        || ASCII "sable/v1/chunk"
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
- `final = 1` parçasından sonra akışta başka bayt olmamalıdır.
- Sayaç taşması (2³² parça) hata verir; pratikte dosya boyutu sınırı çok büyüktür.
- Başlık her parçanın AAD'sinde olduğundan alıcı listesi, `file_id`, parametreler veya
  sarmalar değiştirilirse parça doğrulaması başarısız olur.
- Parça sırası nonce ve AAD'deki sayaçla bağlıdır; parçaların yeri değiştirilemez,
  tekrarlanamaz veya atlanamaz.

Şifre çözücü, `final = 1` gelene kadar parça okumaya devam eder. Bu noktadan önce EOF
gelirse biçim hatası; son parçadan sonra veri gelirse yine biçim hatası verir. Parça
kimlik doğrulaması başarısız olursa `Authentication` hatası döndürülür ve o parça
`output`'a yazılmaz. Önceki parçalar yazılmış olabileceğinden CLI geçici dosya kullanır.

### 3.5 Okuyucu sınırları ve hata ayrımı

| Durum | Hata |
|---|---|
| İlk 39 bayt okunamıyor / sihir farklı | `Format` |
| Sürüm ≠ 1, suite ≠ 1, chunk_size ≠ 65536 | `Unsupported` |
| Ayrılmış bayt ≠ 0, alıcı sayısı 0 veya > 1024 | `Format` |
| Alıcı girdileri eksik | `Format` |
| Alıcı eşleşmiyor veya sarma AEAD'si başarısız | `Authentication` |
| Parça çerçevesi kesik, uzunluk/bayrak/sıra kuralı ihlali, sonradan veri | `Format` |
| Parça GCM etiketi başarısız | `Authentication` |
| Alıcı kimliği çakışması (aynı kimlik iki kez) | şifreleyicide `Key` hatası |

Hata mesajları hangi alıcının veya hangi alanın başarısız olduğunu ayırt etmez.
`inspect` yalnızca başlığı okur; kriptografik doğrulama yapmadığını kullanıcıya bildirir.

## 4. Sürümleme ve genişletilebilirlik

- `version` ve `suite` alanları ayrı ayrıdır. v1'de yalnızca sürüm 1 / suite 1 kabul
  edilir; bilinmeyen değerler sessizce yorumlanmaz, reddedilir.
- Yeni primitif veya parametre seti yeni suite kimliği gerektirir. Eski dosyalar
  okunabilir kalmalıdır (kripto çevikliği hedefi; 1.0 öncesi garanti değildir).
- Başlıktaki `file_id` ve `nonce_prefix` rastgeledir; dosyalar birbirinden bağımsız
  anahtarlarla şifrelenir.
- AAD'lerdeki `"sable/v1/..."` alan adları bağlam ayrımı (domain separation) içindir.

## 5. Test vektörü durumu

Bu sürümde deterministic (sabit RNG'li) KAT/ACVP vektörleri yayımlanmamıştır. Testler
uçtan uca tur, sınır ve bozulma senaryolarını kapsar; resmi FIPS 203 KAT'ları ve ACVP
girdileri yol haritasındadır. Gelecekteki vektörler bu belgeye eklenecektir.
