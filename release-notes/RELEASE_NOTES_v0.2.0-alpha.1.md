# Sable v0.2.0-alpha.1 (Samurai Jack) — ALPHA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v0.2.0-alpha.1.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `v0.2.0-alpha.1`
**Durum:** **ALPHA — deneysel, bağımsız denetim yok, üretimde kullanmayın.**

v0.2, iki bağımsız geliştirmeyi birlikte getirir:

1. **Üretim Sable:** isteğe bağlı **Ed25519 + ML-DSA-65 hibrit gönderen imzası**
   (v2 konteyner ve v2 kimlik), `--sign` / `--from` CLI akışı.
2. **Sable Lab:** **SL-128 v0.2** — v0.1'de bulunan tur sabiti tekrarının düzeltilmesi,
   yeni KAT ve v0.2 ölçümleri.

Bu sürüm de bir mühendislik/öğrenme projesidir. Hiçbir bileşen bağımsız güvenlik
denetiminden geçmemiştir. Gerçek sırları bu araçla korumayın.

## 1. Sable — hibrit gönderen imzası (v2)

### 1.1 Ne ekleniyor?

Sable v0.1'de alıcıdan gizlilik vardı; **gönderen doğrulaması yoktu**. Alıcının açık
anahtarını bilen herkes onun çözebileceği bir dosya üretebiliyordu. v0.2'de:

- `sable encrypt ... --sign alice.sdrk` → **v2 imzalı konteyner** üretir.
- Gönderen, şifreli konteynerin tamamını **Ed25519 (RFC 8032)** ve **ML-DSA-65 (FIPS 204)**
  hibrit imzasıyla imzalar.
- Alıcı, imzayı çözerken doğrular; `--from alice.sigpub` verirse **beklenen gönderenin
  imza açık anahtarını** zorunlu kılar. Verilmezse imza doğrulanır ve parmak izi yazılır,
  fakat anahtarın kime ait olduğu kullanıcının doğrulamasına/`--from`'a kalır.
- İmzasız **v1 konteynerler** ve eski **v1 kimlik dosyaları** okunmaya devam eder.

### 1.2 v2 konteyner biçimi (özet)

v1 başlığı ve 64 KiB parçalı AES-256-GCM akışı korunur; başlık `version=2` olur.
Son parça çerçevesinden hemen sonra sabit **5365 baytlık imza footer'ı** gelir:

| Alan | Boyut |
|---|---:|
| sihir `SBSL` (4 B) + footer sürümü u16=1 + imza suite u16=1 | 8 B |
| `ed25519_pk` | 32 B |
| `ml_dsa_65_pk` | 1952 B |
| `ed25519_sig` | 64 B |
| `ml_dsa_65_sig` | 3309 B |

İmzalanan özet:

```text
digest = SHA-512( "sable/v2/signature"
                  || tüm başlık ve parça çerçeveleri (son parça dahil)
                  || footer'ın 0..1992 baytı (sihir..ml_dsa_65_pk) )
```

64 baytlık `digest` her iki algoritmayla da imzalanır/doğrulanır; **biri geçersizse
konteyner reddedilir** (`Error::Signature`). v2 başlıkta `version=2` kalır; v2 parça
AAD'si `sable/v2/chunk`, HKDF info'su `sable/v2/hkdf-hybrid-kem-to-kek` kullanır.
v1 için eski alan adları ve biçim aynen korunur. Ayrıntılı tel biçimi:
[docs/FORMAT.md](../docs/FORMAT.md) §3.6.

Footer AEAD'in dışındadır; güvenilirliği imza doğrulamasından gelir. `decrypt` düz metni
parça parça yazdıktan sonra imzayı doğrular; bu nedenle kütüphane çağıranı hata
durumunda kısmi çıktıyı yayımlamamalıdır. CLI çıktıyı geçici dosyada tutar ve ancak
tüm işlem başarılıysa hedefe taşır.

### 1.3 Kimlik v2 ve `.sigpub`

`keygen` artık her yeni kimlik için:

- `.sdrk` — **v2 kimlik**: X25519 + ML-KEM-768 gizli anahtarlarına ek olarak Ed25519 ve
  ML-DSA-65 **tohumları** (32+32 B) taşır; toplam 2496 B gizli blok, 2562 B dosya.
  Argon2id + AES-256-GCM sarması ve v1/v2 okuma aynı kalır.
- `.sdrpub` — değişmeyen v1 şifreleme açık anahtarı (1216 B); v1 dosyalar hâlâ geçerli.
- `.sigpub` — yeni gönderen imza açık anahtarı: `sable-sign-pub-v1:<hex>`, 1984 B
  (`ed25519_pk || ml_dsa_65_pk`). Parmak izi:
  `SHA-256("sable/v1/signer-fingerprint" || 1984 B)`.

`--signer-public-out <DOSYA>` `.sigpub` yolunu değiştirir; varsayılan, `.sdrpub`
yolundan `.sigpub` uzantısıyla türetilir. Yeni komutlar/seçenekler:

```powershell
# v2 imzalı üretim (parola gizli anahtarı açar; --passphrase-file otomasyon için)
sable encrypt belge.txt --to bob.sdrpub --sign alice.sdrk -o belge.imzali.sdr

# imzayı doğrula; beklenen gönderenin .sigpub dosyasını zorunlu kıl
sable decrypt belge.imzali.sdr --key bob.sdrk --from alice.sigpub

# imza açık anahtarının parmak izini göster
sable identity alice.sigpub
```

`decrypt` çıktısı `--from` ile eşleşen imzalı bir dosyada "Gönderen imzası doğrulandı
(Ed25519 + ML-DSA-65)" ve parmak izini yazar. `--from` verilmezse "İmza geçerli ... ancak
gönderen anahtarı sabitlenmedi" mesajıyla parmak izini gösterir; imzasız v1 dosyasında
"Konteyner imzasız (gönderen doğrulanmadı)" uyarısını yazar. `--from` imzasız veya farklı
imzalayan bir dosyayı reddeder; bu durumda çıktı dosyası oluşmaz. `inspect` yalnızca
başlığı okur, imzayı doğrulamaz.

### 1.4 Bağımlılıklar ve uyarılar

- Yeni bağımlılıklar: **`ml-dsa 0.1.3`** (RustCrypto; `alloc`, `getrandom`, `zeroize`
  özellikleri) ve **`ed25519-dalek 2.2.0`**. `Cargo.lock` pinlidir.
- `ml-dsa` README'si kütüphanenin **bağımsız olarak denetlenmediğini** açıkça söyler;
  `ml-kem` için de aynı durum geçerlidir. Hibrit imza birleştirmemiz, transcript alan
  adı ve footer biçimi bağımsız kriptografik inceleme görmedi; bir güvenlik iddiası değil,
  savunma derinliği hedefidir.
- İmza **isteğe bağlıdır**: `--sign` kullanılmazsa v1 imzasız dosya üretilir. Bir saldırgan
  bildiği alıcı açık anahtarına yeni bir imzasız v1 dosyası üretmeye devam edebilir.
  Gerçekten gönderen doğrulaması isteyen alıcı **`--from` kullanmalı veya imza
  parmak izini güvenilir kanaldan karşılaştırmalıdır**.
- Gömülü imza anahtarı "bu dosyayı bu anahtar imzaladı" der; "bu anahtar Alice'indir"
  demez. Sable PKI, anahtar sahipliği, iptal/rotasyon veya tazelik (zaman damgası)
  sağlamaz. Aynı imzalı dosya tekrar oynatılabilir.
- v1 konteynerlerin okunması bilinçli bir geriye uyumluluktur; v1 imzasız olduğu için
  `--from` ile reddedilir. Eski v1 kimliklerden imza anahtarı türetilemez; yeni bir v2
  kimlik üretilmelidir. v1/v2 biçimleri 1.0 öncesi kararlılık garantisi vermez.
- `--passphrase-file` (şifreleme tarafında) yalnızca `--sign` ile kullanılabilir.

### 1.5 Test ve doğrulama durumu (üretim)

| Kontrol | Sonuç |
|---|---|
| Üretim Rust testleri | **24/24** (7 birim, 9 uçtan uca, 3 imzalı konteyner, 4 CLI, 1 doküman) |
| Yeni imza testleri | tur, boş/1 B/64 KiB sınırları, iki alıcı, boş dosya, her iki imzanın ayrı bozulması, footer sihir/sürüm/suite, kesme, sona ekleme, `--from` yanlış/eksik |
| `cargo clippy --all-targets -- -D warnings` | temiz |
| `cargo fmt --check` | temiz |
| Bağımsız doğrulama ajanı | [independent-verification-v0.2.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.2.md) |
| v1 uyumluluğu | eski v1 konteynerler ve v1 kimlik dosyaları testlerle kapsanır |

Bağımsız doğrulama raporu sürümden önce eklenmiştir; bulguları ve kalan riskleri içerir.
Raporun PASS demesi güvenlik kanıtı değildir.

### 1.6 Hâlâ yapılmayanlar (üretim)

- Bağımsız kriptografik/kod incelemesi, fuzzing (`cargo-fuzz`), yan kanal/zamanlama
  ölçümü, resmi FIPS 203/204 KAT/ACVP uyumu, SBOM/`cargo audit`, tekrarlanabilir derleme
  ve imzalı sürüm yoktur.
- ML-DSA imzası için anahtar sahipliği/PKI, iptal, rotasyon, çoklu imza, imza tazeliği
  yoktur. `inspect` imzayı doğrulamaz.
- Meta veri gizliliği, ileriye dönük gizlilik, bellek kilitleme (mlock/VirtualLock),
  Windows ACL/DPAPI/TPM/HSM entegrasyonu, parola politikası ve büyük dosya performans
  optimizasyonları bu sürümde yoktur.
- Lisans hâlâ belirlenmedi (`publish = false`).

## 2. Sable Lab — SL-128 v0.2

Ayrıntılı not: [lab/docs/ANALYSIS_v0.2.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/ANALYSIS_v0.2.md). Üretim Sable bu
koddan bağımsızdır ve bu primitifi kullanmaz.

### 2.1 Tek tasarım değişikliği: RC tekrarının düzeltilmesi

v0.1'de 68 tur sabitinden 67'si benzersizdi; **`RC(4)=RC(39)=0x0747f649`** tekrarı vardı.
v0.2'de RC üreticisi SplitMix64 tabanlı son-karıştırıcıya geçirildi:

```text
z0 = ((KS_XOR<<32) | GOLDEN) XOR n
z1 = (z0 XOR (z0>>30)) * C1 mod 2^64
z2 = (z1 XOR (z1>>27)) * C2 mod 2^64
z_low/high = low32(z2 XOR (z2>>31)) / high32(...)
RC(n) = low32 XOR high32
C1 = 0xBF58476D1CE4E5B9, C2 = 0x94D049BB133111EB
```

- 68/68 sabit benzersiz, sıfır yok, `RC(4)≠RC(39)`; Rust birim testi ve
  `key_schedule_probe.py` doğrular.
- Blok 128 bit, anahtar 256 bit, 32 tur, 4-dallı Tip-2 GFN, iki şeritli ARX F,
  `key_mix_pass` ve beyazlatma **değişmedi**. v0.2 için yeni KAT dosyası:
  `lab/vectors/sl128_v0.2.txt` (9 vektör); Rust ve bağımsız Python 9/9 doğrular.
  v0.1 KAT dosyası arşivde kalır; v0.2 referansı eski değerleri doğrulamaz.
- Bu değişiklik tüm tur anahtarlarını ve şifreli metinleri değiştirir; **v0.1'deki tüm
  sayısal analiz sonuçları v0.2'ye taşınmaz**. `ANALYSIS.md` v0.1 tarihsel kaydı olarak
  işaretlendi.

### 2.2 v0.2'de yeniden çalıştırılan ölçümler (özet)

| Deney | v0.2 sonucu |
|---|---|
| `survey` düz metin çığ (32 anahtar/blok) | **64.232/128** (min 63.195, max 65.109, std 0.459) |
| `survey` anahtar çığı (8 anahtar/blok) | **63.834/128** (63.207–64.348) |
| bit etki matrisi (64 blok, 16384 hücre) | ort **0.4999**, std 0.0625, min 0.2656, max 0.7500; <0.40: 864, >0.60: 803 |
| tur ortalaması | 1→8.497, 2→23.981, 3→40.001, 4→55.396, 5→63.313, 32→64.232 |
| F probe (6000 örnek/fark) | `Δx=0x80000000 → 0x80c488c0`, p̂ 0.00617–0.00950; F non-injektif |
| CASCADA 2-tur hedefli arama | aday ağırlık tahmini **7**; `ch_model.error()≈8.3985`; optimal olduğu gösterilmedi |
| `verify_trail.py` | 705/100000≈0.00705 (rastgele anahtarlar 0.00700–0.00765; model 2^-7≈0.00781) |
| doğrusal (F N=200k; tam şifre N=100k, 2–8 tur) | F maks |corr| 0.00834; tam şifre maks 0.01296; hiçbir |corr|>0.02 yok |
| integral (16/20-bit, 1–10 tur) | sabit olmayan dengeli kelimeler yalnız 1–4 turda; 5–10 turda yok |
| RX (1–3 tur, α=0) | bu örneklemde sinyal yok |
| ilgili-anahtar dönme (1–2 tur) | sinyal yok; 6 özel anahtarda 34 blok benzersiz |
| key_mix_pass tersinirlik | 2000/2000 |
| Rust lab testleri | **14/14** (7 birim + 7 entegrasyon) |
| Rust lab clippy/fmt | temiz |

### 2.3 v0.2'de yapılmayanlar / dürüst sınırlar

- v0.2 için 3+ tur CASCADA aramaları, tüm-girdi optimal aramalar, çok-bit doğrusal/linear
  hull/zero-correlation, boomerang, DL, division-property/MP ve CASCADA ilgili-anahtar SMT
  **yeniden yapılmadı**.
- v0.1'de bulunan 3-tur adayı (ağırlık tahmini 26.313) `trail_verify` ile 2^32 örnekte
  0 eşleşme vermiş ve doğrulanamamıştı; bu v0.1 adayıdır, v0.2 sonucu değildir.
- Hiçbir istatistiksel test, sıfır olmayan korelasyon yokluğu veya "iyi çığ" güvenlik
  kanıtı değildir. SL-128 v0.2 de deneyseldir, üretim dışıdır ve bağımsız denetim yoktur.

## 3. Yükseltme ve uyumluluk

- v0.1.0-alpha.1 ile üretilen **v1 konteynerler** v0.2 tarafından okunur; v1 alıcı
  açık anahtarlarıyla şifreleme değişmeden yapılabilir.
- v1 **kimlik dosyaları** açılabilir; imza anahtarı içermedikleri için `--sign` için
  kullanılamaz. `keygen` ile yeni bir v2 kimlik üretin (yeni `.sigpub` dosyasıyla).
- İmzalı konteyner üretmek için `--sign`; göndereni sabitlemek için `--from` kullanın.
  İmzasız dosyanın kabul edildiğini unutmayın; yalnızca `--from` veya güvenilir parmak izi
  doğrulaması gönderen güvencesi sağlar.
- v0.2'nin SL-128 v0.2'si v0.1 KAT değerleriyle uyumlu değildir (bilinçli olarak RC
  üreticisi değiştirildi). Eski KAT dosyası arşivde korunur.

## 4. Hızlı başlangıç

```powershell
# Yeni v2 kimlik: alice.sdrk (gizli), alice.sdrpub (şifreleme), alice.sigpub (imza)
target\release\sable.exe keygen --out alice.sdrk

# Şifreleme (imzasız v1) veya imzalı (v2)
target\release\sable.exe encrypt belge.txt --to bob.sdrpub
target\release\sable.exe encrypt belge.txt --to bob.sdrpub --sign alice.sdrk -o belge.imzali.sdr

# Çözme: imza otomatik doğrulanır; göndereni sabitlemek için --from
target\release\sable.exe decrypt belge.imzali.sdr --key bob.sdrk --from alice.sigpub
target\release\sable.exe inspect belge.imzali.sdr

# Yeni SL-128 v0.2 KAT
cd lab\sl128
cargo test --offline --quiet
cd ..\..
python lab\reference\sl128_ref.py
```

Test ve lint komutları: `.\scripts\build.ps1 test --offline --quiet`,
`.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings`,
`cargo fmt --check`; lab için `cargo test --offline --quiet` ve
`cargo clippy --offline --all-targets -- -D warnings`.

## 5. Kaynaklar ve belgeler

- [README.tr.md](../README.tr.md), [docs/FORMAT.md](../docs/FORMAT.md),
  [docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md), [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md),
  [docs/ROADMAP.md](../docs/ROADMAP.md), [SECURITY.md](../SECURITY.md),
  [Changelog (Türkçe)](../CHANGELOG.md#turkce).
- [lab/docs/ANALYSIS_v0.2.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/ANALYSIS_v0.2.md),
  [lab/docs/DESIGN.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/DESIGN.md), [lab/README.md](https://github.com/Edipcm-hash/sable-lab/blob/main/README.md).
- Bağımsız doğrulama: [lab/docs/research/independent-verification.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification.md)
  (v0.1) ve [independent-verification-v0.2.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.2.md)
  (v0.2).
- ML-DSA: [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final), RustCrypto
  [`ml-dsa`](https://crates.io/crates/ml-dsa) 0.1.3; Ed25519: RFC 8032
  (`ed25519-dalek` 2.2.0). Bu kütüphanelerin bağımsız denetimi yoktur.

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez. Hataları
özel kanaldan bildirmek için [SECURITY.md](../SECURITY.md).**
