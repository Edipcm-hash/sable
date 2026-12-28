# Sable v0.3.0-alpha.1 (Dexter) — ALPHA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v0.3.0-alpha.1.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `v0.3.0-alpha.1`
**Durum:** **ALPHA — bağımsız denetim yok, üretimde kullanmayın.**

v0.3, önceki sürümlerin şifreleme biçimini veya CLI'sini değiştirmez. Bu sürüm
**doğrulama, sağlamlık, fuzzing altyapısı ve CI** çalışmalarına odaklanır.

## 1. NIST ACVP vektör testleri

`tests/acvp.rs`, Sable'ın kullandığı iki primitifi resmi NIST ACVP vektörleriyle sınar.
Vektörler `usnistgov/ACVP-Server` deposunun `internalProjection.json` dosyalarından,
commit `c719d09ba78c58c8a2083f0967c23fafb2e088bc` ile alınıp yalnız ML-KEM-768 ve
ML-DSA-65 gruplarına filtrelenmiştir.

| Dosya | Kapsam | Vaka |
|---|---|---:|
| `tests/vectors/ml_kem_768_acvp.json` | ML-KEM-768 keyGen (25), encapsulation (25), decapsulation (10; implicit-rejection dahil) | **60** |
| `tests/vectors/ml_dsa_65_acvp.json` | ML-DSA-65 keyGen (25), deterministic pure external sigGen (15), pure external sigVer (15; geçerli + bozuk imza/mesaj) | **55** |

Toplam **115 ACVP vakası** test edilir:

- ML-KEM: `d,z` tohumlarından `dk/ek` üretiminin resmi değerlere eşitliği; `m` ile
  deterministik kapsüllemede `c/k` eşitliği; resmi `dk` ve `c` ile çözümlemede
  (bozuk şifreli metinlerde örtük reddetme dahil) beklenen paylaşılan sırrın elde edilmesi.
- ML-DSA: resmi `seed`'den `pk` üretimi; resmi genişletilmiş `sk` ile deterministik,
  bağlamlı, pure ML-DSA imzasının resmi imzayla eşitliği; `sigVer` vektörlerinde
  geçerli imzaların kabulü ve bozuk imzaların reddi.

Test kodu Sable'ın `ml-kem 0.2.3` ve `ml-dsa 0.1.3` bağımlılıklarını doğrudan sınar;
bu, kütüphanelerin test edilen profil için **uygulama doğrulamasıdır**, bağımsız
denetim, FIPS 140-3 sertifikasyonu veya tüm FIPS 203/204 profillerinin ACVP uyumu
değildir.

- Kaynak, filtreler ve SHA-256 özetleri: [tests/vectors/README.tr.md](../tests/vectors/README.tr.md)
- `ml-kem` için `deterministic` Cargo özelliği KAT API'sini açar; normal rastgele
  anahtar üretimi ve encapsulation yolunu değiştirmez. `serde_json` yalnızca
  dev-dependency'dir.

## 2. Sağlamlık testleri

`tests/robustness.rs` güvenilmeyen girdilerde panik olmaması için deterministik bir
regresyon ağı ekler:

- 1500 kez mutasyona uğratılmış imzalı v2 konteyner (bit değişimi, kesme, ekleme,
  silme, dilim kopyalama, çoklu bozulma, boşaltma),
- 0–599 bayt arasında 600 rastgele girdi,
- 2000 malformed açık anahtar metni ve çeşitli uzunluklarda rastgele ham anahtar.

Her girdi `inspect`, `decrypt_with_info` veya açık anahtar kod çözücülerine verilir;
test panik veya beklenmeyen çökme halinde başarısız olur. Bu testler hızlı bir
regresyon ağıdır, coverage-guided fuzzing yerine geçmez.

## 3. Fuzzing altyapısı

`fuzz/` altında cargo-fuzz/libFuzzer hedefleri eklendi:

- `inspect` — konteyner başlığı ayrıştırma,
- `decrypt` — geçerli alıcı kimliğiyle v1/v2 konteyner çözme,
- `public_keys` — alıcı ve imza açık anahtarı ham/metin kod çözücüleri.

`.github/workflows/fuzz.yml` manuel workflow'u Ubuntu üzerinde nightly + cargo-fuzz
kurar ve her hedef için sınırlı süreli bir smoke çalıştırır. `fuzz/README.md`
kullanımı ve yerel sınırı açıklar.

**Bu sürümde uzun/coverage-guided bir fuzz kampanyası tamamlanmadı.** Geliştirme
ortamı `x86_64-pc-windows-gnu`; cargo-fuzz/libfuzzer-sys bu hedefte bağlanamamaktadır
(ASan/linker sınırı). Hedefler Linux/macOS veya Windows MSVC ortamında çalıştırılmak
üzere eklenmiştir; yerel olarak deterministik sağlamlık testleri koşulmuştur.

## 4. CI ve tedarik zinciri

- `.github/workflows/ci.yml` (Ubuntu): `cargo fmt --check`, `cargo clippy --all-targets
  -- -D warnings`, üretim testleri, doküman testleri, lab fmt/clippy/testleri, release
  build ve RustSec `audit-check` ile bağımlılık güvenlik duyurusu taraması.
- `.github/workflows/fuzz.yml`: manuel fuzz smoke workflow'u.
- Bu, sürekli CI ve audit görünürlüğü sağlar; SBOM, `cargo deny` politika dosyası,
  imzalı sürüm, tekrarlanabilir derleme ve bağımsız denetim hâlâ yoktur.

### Bağımlılık güvenlik düzeltmesi

İlk CI koşusundaki RustSec taraması `curve25519-dalek 4.1.3` için
`RUSTSEC-2026-0620` (AVX-512 backend skaler çarpma hatası) uyarısı verdi. Bağımlılıklar
yamalı sürümlere yükseltildi:

- `ed25519-dalek 2.2.0 → 3.0.0`
- `x25519-dalek 2.0.1 → 3.0.0`
- `curve25519-dalek 4.1.3 → 5.1.0` (RustSec `patched >=5.1.0`)

X25519 x-only çarpımı bu hatadan etkilenmese de tüm bağımlılık ağacı yamalı sürüme
alındı. RNG kullanımı yeni dalek API'sine uyarlandı; tel biçimi ve üretilen kriptografik
çıktılar değişmedi, testler ve ACVP vektörleri aynı sonuçları verdi.

## 5. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri | **31/31**: 7 birim, 5 ACVP, 4 CLI, 2 sağlamlık, 9 uçtan uca, 3 imzalı konteyner, 1 doküman |
| ACVP vektörleri | **115 vaka** (ML-KEM-768 60, ML-DSA-65 55) — resmi NIST ACVP-Server filtresi |
| Sable Lab testleri | **14/14** |
| Clippy (`-D warnings`) / fmt | üretim + lab temiz |
| Bağımsız doğrulama | [independent-verification-v0.3.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.3.md) |
| Fuzz hedefleri | 3 hedef eklendi; yerel Windows-GNU'da libFuzzer campaign çalıştırılmadı |
| CI | workflow'lar eklendi; GitHub üzerindeki ilk koşu sonuçları workflow sayfasında |

Bağımsız doğrulama raporu yayından önce eklenmiştir; bulguları ve kalan riskleri
içerir. Testlerin veya ACVP vektörlerinin geçmesi güvenlik kanıtı değildir.

## 6. Uyumluluk ve yükseltme

- v0.3.0-alpha.1'de tel biçimi, kriptografik yapı, kimlik biçimi, KAT değerleri ve CLI
  değişmedi. v0.2.0-alpha.1 ile üretilen v1/v2 konteynerler ve kimlik dosyaları
  uyumludur.
- Yeni `tests/acvp.rs`, `tests/robustness.rs`, `tests/vectors/`, `fuzz/` ve
  `.github/workflows/` test/CI varlıklarıdır; uygulama davranışını değiştirmez.
- `ml-kem` `deterministic` özelliği yalnızca test API'si ekler; üretim RNG yolu aynıdır.

## 7. Bilinen sınırlar / yapılmayanlar

- Bağımsız kriptografik/kod incelemesi ve sızma testi yoktur.
- FIPS 140-3, Common Criteria veya tam ACVP sertifikasyonu yoktur; yalnızca kısmi
  ACVP vektör doğrulaması vardır.
- Coverage-guided fuzz kampanyası, `cargo deny`, SBOM, imzalı sürüm, tekrarlanabilir
  derleme ve tedarik zinciri sertleştirmesi tamamlanmadı.
- Yan kanal/zamanlama ölçümü (`dudect`), sabit zamanlılık kanıtı, `mlock`/`VirtualLock`,
  Windows ACL/DPAPI/TPM/HSM entegrasyonu ve güvenli bellek kilitleme yoktur.
- Gönderen imzası hâlâ isteğe bağlıdır; `--from` veya bant dışı doğrulanmış `.sigpub`
  olmadan imza anahtarının sahibi kanıtlanmaz. v1 imzasız konteynerler kabul edilir.
- SL-128 laboratuvar hattı üretim dışıdır ve v0.3'te değiştirilmedi.
- Bu bir **ALPHA** sürümüdür; üretim verileri veya gerçek sırlar için kullanılamaz.

## 8. Hızlı komutlar

```powershell
# Üretim testleri (31) ve lint
.\scripts\build.ps1 test --offline --quiet
.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings
.\scripts\build.ps1 fmt --check

# Sadece ACVP ve sağlamlık testleri
cargo test --test acvp --offline --quiet
cargo test --test robustness --offline --quiet

# Lab
cd lab\sl128
cargo test --offline --quiet

# Fuzz (Linux/macOS veya Windows MSVC; nightly + cargo-fuzz)
cd ..\..
cargo install cargo-fuzz --locked
cargo +nightly fuzz run inspect
```

## 9. Kaynaklar ve belgeler

- [README.md](../README.md) (İngilizce), [README.tr.md](../README.tr.md) (Türkçe)
- [docs/ROADMAP.md](../docs/ROADMAP.md), [docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md),
  [docs/FORMAT.md](../docs/FORMAT.md), [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md)
- [tests/vectors/README.tr.md](../tests/vectors/README.tr.md) — ACVP kaynağı ve filtreleri
- [fuzz/README.tr.md](../fuzz/README.tr.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce), [SECURITY.md](../SECURITY.md)
- NIST ACVP-Server: <https://github.com/usnistgov/ACVP-Server>
- FIPS 203: <https://csrc.nist.gov/pubs/fips/203/final>; FIPS 204:
  <https://csrc.nist.gov/pubs/fips/204/final>; RFC 8032: <https://www.rfc-editor.org/rfc/rfc8032>

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez. Hataları
özel kanaldan bildirmek için [SECURITY.md](../SECURITY.md).**
