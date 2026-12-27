# Sable sürüm süreci — v1.9 (Speedy — Doğrulama ve Prototip Sürümü)

> **Türkçe** | [English](RELEASE_PROCESS.en.md)

Bu belge bir Sable sürümünün nasıl doğrulandığını, paketlendiğini ve yayınlandığını
anlatır. **Format-Frozen, Unaudited: bağımsız dış denetim yok; üretimde kullanmayın.**
Checksum ve manifestler bütünlük kontrolüne yardımcı olur. Güncel sürüm varlıkları kod
imzalı değil; bkz. §4.

## 1. Sürüm kimliği ve kaynak durumu

- Görünen ad: `v1.9 Format-Frozen, Unaudited (Speedy — Doğrulama ve Prototip Sürümü)`. Önceki adlar
  tarihsel notlarda kalır (v1.8 Kid Flash, v1.7 Aqualad, v1.6 Beast Boy, v1.5 Cyborg, v1.4 Starfire,
  v1.3 Raven, v1.2 Buttercup, v1.1 Blossom, v1.0 Robin).
- Git etiketi: `v1.9.0`; sürüm commit'i ve etiket aynı commit'i göstermelidir.
- Cargo sürümü: `1.9.0`; `package_release.py` etiket eşlemesini kontrol eder.
- Sürüm notları: `release-notes/RELEASE_NOTES_v1.9.md` ve `.en.md`; indeks
  `release-notes/README(.en).md`.
- Çalışma ağacı temiz olmalı. Etiketli bir commit'ten veya `Cargo.toml` sürümü
  etiketle eşleşen bir commit'ten derlenmeli.

## 2. Doğrulama

```powershell
.\scripts\build.ps1 fmt
.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings
.\scripts\build.ps1 test --offline --locked --quiet
cargo test --doc --offline --locked
cargo check --all-targets --target x86_64-unknown-linux-gnu --offline
cargo deny check
python scripts/generate_sbom.py --output sbom.cdx.json
git diff --exit-code -- sbom.cdx.json
python scripts/validate_sbom.py --sbom sbom.cdx.json
python scripts/check_docs.py
python scripts/trust_store.py --self-test
python scripts/check_reproducible.py --offline
cargo build --release --locked --offline
python scripts/test_me.py --binary target/release/sable.exe
```

- SBOM: CycloneDX 1.5; `validate_sbom.py` yapısal tutarlılığı denetler. İsteğe bağlı
  `--schema <bom-1.5.schema.json>` resmi JSON Schema'yı uygular (`jsonschema` Python
  paketi gerekir).
- `check_reproducible.py` aynı makine/araç zincirinde iki sürüm derlemesini
  karşılaştırır; ortamlar arası garanti değildir. `--bundle-dir target/release-artifacts`
  ile LF `SHA256SUMS`, manifest binary hash/boyut ve arşivdeki binary, SBOM ve
  manifestin kontrol edilen derlemeyle eşleşmesi de denetlenir.
- `check_docs.py` yerel Markdown bağlantılarını, Cargo/SBOM/Test Me sürüm uyumunu,
  güncel Test Me sayı ifadelerini, SECURITY destek tablolarını ve README'deki
  tekrarlanabilirlik hash iddiasını kontrol eder.
- CI işleri: `test` (fmt, docs check, trust-store self-test, Python helper checks,
  clippy, testler, doküman testleri, release derlemesi, Test Me, SBOM
  üretimi/doğrulaması, paketleme smoke), `windows-test` (MSVC), `audit`, `deny`,
  `formal`, `timing-probes` (gösterge, bağlayıcı değil), `reproducible`,
  `reproducible-windows` (GNU-host Rust 1.100.0 sabitli; bloklayıcı; iki hosted
  derleme run `52094140380`'da bayt-özdeş), `osv-scan` ve ayrı çoklu-OS `fuzz`
  workflow'u.
- `platform-build.yml` Linux x86_64 GNU, macOS native ve Windows x86_64 MSVC
  paketlerini üretir. Sürüm için etiket üzerinde `release_tag=<etiket>` ile tetiklenir;
  artefaktları sürüm varlıklarına terfi ettirilir.

## 3. Paketleme ve checksum'lar

**Windows x86_64 GNU (birincil paket, kontrollü yerel derleme):**

```powershell
python scripts/package_release.py --tag v1.9.0 `
  --binary target/repro-a/release/sable.exe --target-label windows-x86_64-gnu
```

`target/release-artifacts/` çıktıları: `sable-v1.9.0-windows-x86_64-gnu.zip`,
`RELEASE_MANIFEST.json`, `sbom.cdx.json`, `SHA256SUMS`. ZIP şunları içerir:
`sable.exe`, `sbom.cdx.json`, `RELEASE_MANIFEST.json`, README (EN/TR), SECURITY
(TR/EN), `LICENSE-MIT`, `LICENSE-APACHE` ve sürüm notları.

**Diğer platformlar (CI artefaktları):**

```powershell
gh workflow run platform-build.yml --ref v1.9.0 -f release_tag=v1.9.0
```

Her artefakt dizini (`sable-build-linux-x86_64-gnu`, `sable-build-macos-native`,
`sable-build-windows-x86_64-msvc`) kendi `sable-v1.9.0-<hedef>.zip`,
`RELEASE_MANIFEST.json`, `sbom.cdx.json` ve `SHA256SUMS` dosyasını içerir. Her paket
Windows GNU ZIP'iyle aynı düzendedir.

**Sürüm varlıkları:** dört ZIP'i, Windows GNU `RELEASE_MANIFEST.json` dosyasını,
platform manifestlerini `RELEASE_MANIFEST-<hedef>.json` adıyla, `sbom.cdx.json` ve
tüm eklenen dosyaları kapsayan tek bir üst düzey `SHA256SUMS` dosyasını ekleyin.
`SHA256SUMS` platform çıktıları birleştirildikten sonra güncellenmelidir.
`--allow-untagged` yalnızca CI smoke derlemelerinde kullanılır; `--allow-dirty` sadece
yerel denemeler içindir ve manifestte `working_tree_dirty: true` olarak kaydedilir.
ZIP'ler 1980-01-01 sabit zaman damgaları ve sıralı girdiler kullanır.

**İmza durumu:** v1.2 sürüm artefaktları `release-keys/sable-release.pub` ile SSH
imzalıydı; bu, o sürüm için bütünlük kanıtıydı, kod imzası veya SLSA değildi. v1.9
varlıkları imza paketi içermez. Bunları SSH imzalı, kod imzalı veya SLSA onaylı olarak
tanımlamayın.

## 4. GitHub sürümünü yayınlama

1. Sürüm commit'ini ve `v1.9.0` annotated etiketini push et.
2. Zorunlu CI işleri yeşil olana kadar bekle.
3. `platform-build.yml` işini `v1.9.0` üzerinde `release_tag=v1.9.0` ile tetikle; üç
   platform artefaktını indir ve Windows GNU paketini etikette yerelde derle.
4. Normal (prerelease olmayan) v1.9 sürümünü `release-notes/RELEASE_NOTES_v1.9.md`
   ile oluştur; başlık `Format-Frozen, Unaudited (Speedy — Doğrulama ve Prototip Sürümü)` içerir.
5. Dört ZIP'i, manifestleri, `sbom.cdx.json` ve birleşik `SHA256SUMS` dosyasını ekle.
6. Doğrula:

```powershell
gh release view v1.9.0 --json assets --jq '.assets[].name'
Get-FileHash -Algorithm SHA256 .\target\release-artifacts\sable-v1.9.0-windows-x86_64-gnu.zip
Get-Content .\target\release-artifacts\SHA256SUMS
```

Linux'ta: `cd <artifacts> && sha256sum -c SHA256SUMS`. Yüklemeden önce
`python scripts/check_reproducible.py --offline --bundle-dir target/release-artifacts`
çalıştır ve indirilen varlıkları yeniden doğrula.

## 5. Kapsam ve sınırlar

- v1.9 dört paket yayınlar: Windows x86_64 GNU, Linux x86_64 GNU, macOS native ve
  Windows x86_64 MSVC. Windows GNU paketi kontrollü yerel ortamda; diğer üçü GitHub
  Actions'ta ilgili runner'larda derlenir.
- Kod imzalama, SLSA/build provenance, bağımsız yeniden derleme veya dış denetim yoktur.
  v1.2'nin SSH imzaları o sürümün varlıklarına özeldi.
- Manifestler ortamı ve hash'leri kaydeder; artefaktın güvenilir kaynaktan geldiğini tek
  başına kanıtlamaz. Checksum doğrulaması yalnızca indirme bütünlüğünü kontrol eder;
  kötü niyetli bir yayıncıya karşı korumaz.
- Kontrollü yerel Windows GNU derleme bayt-özdeştir. Hosted Windows GNU işi GNU-host
  Rust 1.100.0 sabitler; iki derlemesi bayt-özdeştir. Önceki farklı hash'ler (24 bayt:
  PE TimeDateStamp, tekrarlanan zaman damgaları ve RSDS PDB GUID) varsayılan MSVC-host
  toolchain'in windows-gnu hedeflemesinden kaynaklanıyordu. Hosted hash (`6d62866a…`)
  yerel kontrollü hash (`f648236a…`) ile eşit iddia edilmez; ortamlar arası eşitlik
  iddia edilmez.
- macOS artefaktları native (`macos-native`) runner derlemeleridir; universal binary
  değildir. Windows MSVC, kontrollü reproducible GNU paketi değildir.

## 6. v1.6 / v1.9 ile ilişkisi

v1.6, 24 haftalık planı kapattı: v1/v2 biçimleri dondurulmuş kalır, v3 ertelenir ve
proje bakım moduna geçer. v1.7 ilk bakım sürümüydü; v1.8 kripto ve RNG bağımlılıklarını
geçirdi (rand 0.10, aes 0.9, aes-gcm 0.11, argon2 0.6, ghash 0.6, polyval 0.7); v1.9
sınırlı bellek/soğuk önbellek kontrolleri, pqfe benchmark'ı, Tkinter GUI prototipi, bir
fuzz koşusu ve Windows reproducibility düzeltmesini ekler. Hiçbiri tel, kimlik, CLI
veya JSON değişikliği getirmez. v3'ün yeniden açılma koşulları [V3_DECISION.md](V3_DECISION.md) ve
[ROADMAP_NEXT.md](ROADMAP_NEXT.md) içindedir. Bağımsız denetim, kapsamlı dış test ve
uzman incelemesi yoktur; `Format-Frozen, Unaudited` bunları kapsamaz.

Ayrıca bakınız: [README](../README.tr.md), [SECURITY](../SECURITY.md),
[COMPATIBILITY](COMPATIBILITY.md), [BENCHMARK](BENCHMARK.md).
