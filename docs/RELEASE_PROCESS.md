# Sable sürüm süreci — v1.6 (Beast Boy — Karar Sürümü)

> **Türkçe** | [English](RELEASE_PROCESS.en.md)

Bu belge bir Sable sürümünün nasıl doğrulandığını, paketlendiğini ve yayınlandığını
anlatır. **Format-Frozen, Unaudited: bağımsız dış denetim yok; üretimde kullanmayın.**
Checksum ve manifest bütünlük kontrolüne yardımcı olur. Güncel sürüm varlıkları kod
imzalı değil; bkz. §4.

## 1. Sürüm kimliği ve kaynak durumu

- Görünen ad: `v1.6 Format-Frozen, Unaudited (Beast Boy — Karar Sürümü)` (önceki adlar
  tarihsel notlarda kalır: v1.5 Cyborg, v1.4 Starfire, v1.3 Raven, v1.2 Buttercup,
  v1.1 Blossom, v1.0 Robin).
- Git etiketi: `v1.6.0`; sürüm commit'i ve etiket aynı commit'i göstermelidir.
- Cargo sürümü: `1.6.0`; `package_release.py` etiket eşlemesini kontrol eder.
- Sürüm notları: `release-notes/RELEASE_NOTES_v1.6.md` ve `.en.md`; indeks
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
python scripts/check_reproducible.py --offline
cargo build --release --locked --offline
python scripts/test_me.py --binary target/release/sable.exe
```

- SBOM: CycloneDX 1.5; `validate_sbom.py` yapısal tutarlılığı denetler (kök Cargo
  sürümü, benzersiz `bom-ref`, her bileşen için bağımlılık düğümü, bilinmeyen hedef
  yok, geçerli JSON tipleri, boş olmayan bileşenler ve kök erişilebilirliği). İsteğe
  bağlı `--schema <bom-1.5.schema.json>` resmi JSON Schema'yı uygular (`jsonschema`
  Python paketi gerekir).
- `check_reproducible.py` aynı makine/araç zincirinde iki sürüm derlemesini
  karşılaştırır; ortamlar arası garanti değildir. `--bundle-dir target/release-artifacts`
  ile LF `SHA256SUMS`, manifest binary hash/boyut ve arşivdeki binary, SBOM ve
  manifestin kontrol edilen derlemeyle eşleşmesi de denetlenir.
- `check_docs.py` yerel Markdown bağlantılarını, Cargo/SBOM/Test Me sürüm uyumunu,
  güncel Test Me sayı ifadelerini, SECURITY destek tablolarını ve README'deki
  tekrarlanabilirlik hash iddiasını kontrol eder.
- CI işleri: `test` (fmt, docs check, clippy, testler, doküman testleri, release
  derlemesi, Test Me, SBOM üretimi/doğrulaması, paketleme smoke), `windows-test`
  (MSVC), `audit`, `deny`, `formal`, `timing-probes` (gösterge, bağlayıcı değil),
  `reproducible`, `reproducible-windows` (hosted runner farklı hash ürettiği için
  bağlayıcı değil/tanılama), `osv-scan` ve ayrı çoklu-OS `fuzz` workflow'u.
- `platform-build.yml` Linux x86_64, macOS native ve Windows MSVC ikililerini derleyip
  duman testinden geçirir ve CI artefaktı olarak yükler. Bunlar, ayrı manifest ve
  checksum ile açıkça terfi ettirilmedikçe sürüm varlığı değildir.

## 3. Paketleme ve checksum'lar

Yayınlanan v1.6 varlığı, sürüm commit'inde üretilen Windows x86_64 GNU paketidir:

```powershell
python scripts/package_release.py --tag v1.6.0 `
  --binary target/repro-a/release/sable.exe --target-label windows-x86_64-gnu
```

`target/release-artifacts/` altındaki çıktılar:

- `sable-v1.6.0-windows-x86_64-gnu.zip`: `sable.exe`, `sbom.cdx.json`,
  `RELEASE_MANIFEST.json`, README (EN/TR), SECURITY (TR/EN), `LICENSE-MIT`,
  `LICENSE-APACHE` ve varsa sürüm notları.
- `RELEASE_MANIFEST.json`: etiket, Cargo sürümü, commit, hedef, rustc sürümü,
  binary/SBOM SHA-256 değerleri ve uyarı.
- `sbom.cdx.json`: sürüm için kopya.
- `SHA256SUMS`: LF, ASCII, `sha256sum -c` uyumlu satırlar (arşiv, SBOM ve manifest).

Varsayılan olarak `package_release.py` etiketin var olmasını, HEAD'e işaret etmesini ve
çalışma ağacının temiz olmasını ister; CI paketleme smoke'u `--allow-untagged` kullanır.
`--allow-dirty` yalnızca yerel denemeler içindir ve manifestte `working_tree_dirty: true`
olarak kaydedilir. ZIP 1980-01-01 sabit zaman damgaları ve sıralı girdiler kullanır.

**İmza durumu:** v1.2 sürüm artefaktları `release-keys/sable-release.pub` ile SSH
imzalıydı; bu, o sürüm için bütünlük kanıtıydı, kod imzası veya SLSA değildi. Güncel
v1.6 sürüm varlıkları ZIP, `SHA256SUMS`, `RELEASE_MANIFEST.json` ve `sbom.cdx.json`
dosyalarıdır; imza paketi içermez. Bunları SSH imzalı, kod imzalı veya SLSA onaylı
olarak tanımlamayın.

## 4. GitHub sürümüne ekleme

1. Sürüm commit'ini ve `v1.6.0` annotated etiketini push et.
2. Zorunlu CI işleri yeşil olmadan yayınlama. Bağlayıcı olmayan `reproducible-windows`
   yalnızca tanılama amaçlıdır.
3. Normal (prerelease olmayan) v1.6 sürümünü `release-notes/RELEASE_NOTES_v1.6.md`
   ile oluştur; başlık `Format-Frozen, Unaudited (Beast Boy — Karar Sürümü)` içerir.
4. ZIP, `SHA256SUMS`, `RELEASE_MANIFEST.json` ve `sbom.cdx.json` dosyalarını ekle.
5. Yayınlanan varlıkları doğrula:

```powershell
gh release view v1.6.0 --json assets --jq '.assets[].name'
Get-FileHash -Algorithm SHA256 .\target\release-artifacts\sable-v1.6.0-windows-x86_64-gnu.zip
Get-Content .\target\release-artifacts\SHA256SUMS
```

Linux'ta: `cd <artifacts> && sha256sum -c SHA256SUMS`. Paketlemeden sonra
`python scripts/check_reproducible.py --offline --bundle-dir target/release-artifacts`
çalıştırılır ve indirilen varlıklar yeniden doğrulanır.

## 5. Kapsam ve sınırlar

- Yayınlanan sürüm arşivi yalnızca **Windows x86_64 GNU** binary'sini içerir. Linux
  x86_64, macOS native ve Windows MSVC derlemeleri `platform-build.yml` CI artefaktı
  olarak vardır; henüz sürümlere eklenmemektedir.
- Kod imzalama, SLSA/build provenance, bağımsız yeniden derleme veya dış denetim yoktur.
  v1.2'nin SSH imzaları o sürümün varlıklarına özeldi.
- `RELEASE_MANIFEST.json` çalışma ortamını ve hash'leri kaydeder; artefaktın güvenilir
  kaynaktan geldiğini tek başına kanıtlamaz.
- Checksum doğrulaması yalnızca indirme bütünlüğünü kontrol eder; kötü niyetli bir
  yayıncıya karşı korumaz.
- Kontrollü yerel derleme bayt-özdeştir. Hosted Windows GNU reproducibility işi GitHub
  runner'ında farklı hash üretti ve bağlayıcı olmayan tanılama olarak tutuluyor;
  yerel derleme LLVM dlltool, runner ise MSYS2 GNU dlltool kullanıyor; bu farkın kök
  neden olduğu izole edilmedi. Windows'ta ortamlar arası tekrarlanabilirlik iddia
  edilmemeli.

## 6. v1.6 ile ilişkisi

v1.6, 24 haftalık planı kapatır: v1/v2 biçimleri dondurulmuş kalır, v3 ertelenir ve
proje bakım moduna geçer. v1.6 kararı ve v3'ün yeniden açılma koşulları
[V3_DECISION.md](V3_DECISION.md) ve [ROADMAP_NEXT.md](ROADMAP_NEXT.md) içindedir.
Bağımsız denetim, kapsamlı dış test ve uzman incelemesi yoktur; `Format-Frozen,
Unaudited` bunları kapsamaz.

Ayrıca bakınız: [README](../README.tr.md), [SECURITY](../SECURITY.md),
[COMPATIBILITY](COMPATIBILITY.md), [BENCHMARK](BENCHMARK.md).
