# Sable vB-0.6 Beta (Bloo) — BETA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.6-beta.en.md)

**Tarih:** 21 Aralık 2026
**Etiket:** `vB-0.6-beta`
**Cargo sürümü:** `0.6.0-beta.1`
**Durum:** **BETA — bağımsız denetim yok, üretimde kullanmayın.**

Beta hattının altıncı sürümü. Tel biçimi, kimlik biçimi, kriptografik yapı ve CLI
davranışı değişmez. v1.0 yol haritasının **tedarik zinciri ve sürüm** adımı:
SBOM tutarlılık doğrulaması, paketleme/checksum araçları ve yayınlanan artefaktlar.

## 1. Tedarik zinciri ve sürüm gelişmeleri

- Yeni [`scripts/validate_sbom.py`](../scripts/validate_sbom.py):
  - CycloneDX 1.5 yapısal tutarlılığını doğrular: kök Cargo sürümü, benzersiz
    `bom-ref`'ler, her bileşen için dependency düğümü, kök ve bilinmeyen hedef yok.
  - İsteğe bağlı `--schema <bom-1.5.schema.json>` resmi JSON Schema doğrulaması
    yapar (`jsonschema` Python paketi gerekir).
- Yeni [`scripts/package_release.py`](../scripts/package_release.py):
  - Sabit zaman damgalı (1980-01-01), sıralı girdili ZIP üretir.
  - `RELEASE_MANIFEST.json` (tag, Cargo sürümü, commit, hedef, rustc, binary/SBOM
    SHA-256, uyarı) ve `sha256sum -c` uyumlu `SHA256SUMS` yazar.
  - Paket: `sable.exe`, `sbom.cdx.json`, `RELEASE_MANIFEST.json`, README,
    SECURITY ve sürüm notları.
- Yeni [`docs/RELEASE_PROCESS.md`](../docs/RELEASE_PROCESS.md) /
  [`English`](../docs/RELEASE_PROCESS.en.md): sürüm öncesi kontroller, paketleme,
  GitHub sürümüne artefakt ekleme, doğrulama komutları, kapsam ve sınırlar.
- CI'ya SBOM yapısal doğrulaması, paketleme smoke'u ve `sha256sum -c` adımı eklendi.
- vB-0.6 GitHub yayınıyla yüklenecek varlıklar:
  - `sable-vB-0.6-beta-windows-x86_64-gnu.zip`
  - `SHA256SUMS`
  - `RELEASE_MANIFEST.json`
  - `sbom.cdx.json`
- **Kapsam:** yalnız Windows x86_64 GNU binary'si. **Kod imzası, imzalı checksum
  veya SLSA/build provenance yoktur**; checksum güvenilir bir kanaldan alınmalıdır.

## 2. Proje denetimi

- vB-0.6 öncesi tüm proje için yapılan sağlık denetimi:
  [docs/research/project-audit-pre-vB-0.6.md](../docs/research/project-audit-pre-vB-0.6.md)
  ve [English](../docs/research/project-audit-pre-vB-0.6.en.md).
- Denetim raporundaki bulgular ve kapatma durumu bu sürümün doğrulama raporunda
  listelenir: [docs/research/independent-verification-vB-0.6.md](../docs/research/independent-verification-vB-0.6.md).

## 3. Sable Lab vB-0.6

- `sl128`: `reduced_decrypt_rejects_more_than_rounds` regresyon testi eklendi;
  `decrypt_block_reduced_with_schedule` için `rounds <= ROUNDS` ön koşulu
  `#[should_panic]` ile belgelenir.
- Lab test sayısı **17** (7 kütüphane + 10 entegrasyon); Python referansı 9/9.
  `sl128` crate sürümü 0.2.2 ve SL-128 v0.2 tasarımı değişmez.
- Lab sürümü aynı gün ve aynı `vB-0.6-beta` etiketiyle eşzamanlı yayınlanır:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.6-beta>

## 4. Sürüm adı

- vB-0.6 Beta karakteri: **Bloo** (Foster's Home for Imaginary Friends).
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby),
  vB-0.3 (Darwin Watterson), vB-0.4 (Benson), vB-0.5 (Courage) ve vB-0.6 (Bloo)
  adları korunur.
- Takma adlar hayran seçimidir; Cartoon Network/Warner Bros. Discovery ile ortaklık
  veya onay ima edilmez.

## 5. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri (Sable Rust) | **Windows'ta 37, Unix'te 38** (12 birim + 1 deterministik KAT testi; Unix'e özel izin testi dahil); değişmedi |
| Test Me smoke | **43 kontrol** (`scripts/test_me.py`) |
| ACVP vektörleri | **115 vaka** |
| Sable Lab testleri | **17/17** (7 kütüphane + 10 entegrasyon); Python referansı 9/9 |
| SBOM | CycloneDX 1.5; 139 bileşen / 140 düğüm; yapısal doğrulama ve yerel şema doğrulaması geçti; kök `0.6.0-beta.1` |
| Paketleme | ZIP + `RELEASE_MANIFEST.json` + `SHA256SUMS`; `sha256sum -c` ile doğrulandı |
| Fuzz hedefleri | Altı hedef: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations` |
| Clippy (`-D warnings`) / fmt | Sable ve Lab temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| `scripts/check_reproducible.py` | iki release derlemesi bayt-özdeş (kontrollü ortam) |
| GitHub CI (Sable) | test, audit, deny, reproducible; SBOM doğrulama ve paketleme smoke'u dahil |
| GitHub CI (sable-lab) | fmt, clippy, test, Python referansı, bağlantı kontrolü |
| Bağımsız doğrulama | [docs/research/independent-verification-vB-0.6.md](../docs/research/independent-verification-vB-0.6.md) |

## 6. Uyumluluk ve bağımlılıklar

- Tel biçimi, kimlik biçimi ve kriptografik yapı vB-0.5 Beta ile aynıdır.
- Yeni normal veya dev bağımlılığı yoktur; `sbom.cdx.json` kökü `0.6.0-beta.1`
  (CycloneDX 1.5, 139 bileşen, 140 bağımlılık düğümü).
- Yeni Python araçları yalnız standart kütüphane kullanır; isteğe bağlı `--schema`
  doğrulaması `jsonschema` gerektirir.
- Test sayıları: Sable Rust 37/38 ve Test Me 43 değişmedi; Lab 16 → **17**.
- `verify_signature`, JSON çıktıları, deterministik KAT'ler, fuzz hedefleri,
  `cargo deny`, SBOM drift ve `reproducible` CI işi korunur.

## 7. Bilinen sınırlar

- **BETA; bağımsız denetim yok.** Beta adı olgunluk hedefi değil, sürüm hattı adıdır.
- Yayınlanan artefakt yalnız Windows x86_64 GNU içindir; başka platformlar için ayrı
  derleme gerekir.
- Kod imzası, imzalı checksum, SLSA/build provenance, bağımsız yeniden derleme veya
  dış denetim yoktur. Checksum yalnızca indirme bütünlüğünü doğrular.
- Tekrarlanabilirlik yalnızca kontrollü aynı ortamda doğrulandı; ortamlar arası
  garanti değildir.
- Yeni fuzz hedefi kapsamı derinleştirir; kapsamlı/uzun fuzz kampanyası yoktur.
- Test Me betiği dar bir black-box duman testidir; güvenlik denetimi değildir.
- v1.0 Stable Untested yalnızca yol haritasıdır; "Untested" dışarıdan bağımsız test
  yapılmadığını açıkça belirtir.
- KAT'ler deterministik regresyon vektörleridir; güvenlik kanıtı veya resmi ACVP
  sertifikasyonu değildir.
- Performans sayıları tek makinede, gürültülü ve yaklaşık ölçümdür; resmi benchmark
  veya platformlar arası garanti değildir.
- Kapsamlı yan kanal ölçümü, maskeleme incelemesi ve bağımsız değerlendirme yoktur;
  DudeCT probları keşifseldir.
- `LockedKey` yalnızca geçici CEK/KEK kapsar; uzun ömürlü anahtarlar, Argon2id belleği,
  paylaşılan sır/IKM tamponları kilitli değildir. Kilit en iyi çaba düzeyindedir.

## 8. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.md](README.md) / [release-notes/README.en.md](README.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/RELEASE_PROCESS.md](../docs/RELEASE_PROCESS.md) / [English](../docs/RELEASE_PROCESS.en.md)
- [docs/TEST_ME.md](../docs/TEST_ME.md) / [docs/TEST_ME.en.md](../docs/TEST_ME.en.md)
- [docs/ROADMAP_v1.0_STABLE_UNTESTED.md](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md) /
  [English](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md)
- [scripts/validate_sbom.py](../scripts/validate_sbom.py) /
  [scripts/package_release.py](../scripts/package_release.py)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.6-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.6-beta)
- [Bağımsız doğrulama raporu](../docs/research/independent-verification-vB-0.6.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
