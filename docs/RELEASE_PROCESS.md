# Sable sürüm süreci — v1.1 Stable Untested (Blossom)

> **Türkçe** | [English](RELEASE_PROCESS.en.md)

Bu belge, bir Sable sürümünü yeniden üretilebilir biçimde doğrulamak, paketlemek ve
yayınlamak için izlenen adımları anlatır. **Stable Untested — bağımsız dış denetim yok; üretimde
kullanmayın.** Artefakt ve checksum'lar bütünlük kontrolüne yardımcı olur; v1.2'den
beri checksum'lar ve arşiv SSH imzası da taşır (bkz. §3 ve §4), ancak bunlar bağımsız
bir güvenlik onayı veya SLSA provenance değildir.

## 1. Sürüm kimliği ve kaynak durumu

- Görünen ad: `v1.1 Stable Untested (Blossom)` (beta adları tarihsel notlarda kalır)
- Git etiketi ve branch: `v1.1.0` (main etiketlenir; istenirse eşleşen release branch'i)
- Cargo sürümü: `1.0.0` · tag eşlemesi `package_release.py` tarafından kontrol edilir.
- Sürüm notları: `release-notes/RELEASE_NOTES_v1.1.md` ve `.en.md`; indeks
  `release-notes/README(.en).md`.
- Çalışma ağacı temiz olmalı; sürüm commit'i ve tag aynı commit'i göstermeli.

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
python scripts/check_reproducible.py --offline
cargo build --release --locked --offline
python scripts/test_me.py --binary target/release/sable.exe
```

- SBOM: CycloneDX 1.5; `validate_sbom.py` yapısal tutarlılığı (kök Cargo sürümü,
  benzersiz `bom-ref`, tüm bileşenler için dependency düğümü, bilinmeyen hedef yok,
  geçerli JSON tipleri, boş olmayan bileşen listesi ve kökten ulaşılabilirlik)
  doğrular. İsteğe bağlı `--schema <bom-1.5.schema.json>` resmi JSON Schema'yı da
  uygular (`jsonschema` Python paketi gerekir); yerel doğrulamada bu adım geçti.
- `check_reproducible.py` aynı makine/araç zincirinde iki release derlemesini
  karşılaştırır; ortamlar arası garanti değildir. `--bundle-dir target/release-artifacts`
  ile LF `SHA256SUMS`, manifest binary hash/boyutunu ve arşiv içindeki binary/SBOM/
  manifestin kontrol edilen build ve dosyalarla bayt-eşitliğini de doğrular.
- CI: Linux'ta test, Test Me smoke, SBOM üretimi/diff, SBOM tutarlılık doğrulaması,
  resmi CycloneDX 1.5 şeması doğrulaması, paketleme smoke'u, `cargo deny`, audit ve
  reproducible işleri. Windows CI işi `windows-latest` üzerinde testleri çalıştırır
  (MSVC host); yayınlanan artefakt ayrı olarak yerel geliştirme ortamında
  `x86_64-pc-windows-gnu` hedefiyle üretilir.

## 3. Paketleme ve checksum

Windows x86_64 GNU artifact'ı bu geliştirme ortamında üretilir:

```powershell
python scripts/package_release.py --tag v1.1.0 `
  --binary target/repro-a/release/sable.exe --target-label windows-x86_64-gnu
```

Çıktılar `target/release-artifacts/` altında:

`package_release.py` varsayılan olarak tag'in var olup HEAD'i gösterdiğini ve çalışma
ağacının temiz olduğunu doğrular; CI paketleme smoke'u bilinçli olarak
`--allow-untagged` kullanır. `--allow-dirty` yalnızca yerel deneme içindir ve manifestte
`working_tree_dirty: true` olarak görünür.

- `sable-v1.1.0-windows-x86_64-gnu.zip` — `sable.exe`, `sbom.cdx.json`,
  `RELEASE_MANIFEST.json`, README (EN/TR), SECURITY (TR/EN), `LICENSE-MIT`,
  `LICENSE-APACHE`, varsa sürüm notları.
- `RELEASE_MANIFEST.json` — tag, Cargo sürümü, commit, hedef, rustc sürümü, binary/
  SBOM SHA-256 değerleri ve uyarı.
- `sbom.cdx.json` — sürümün kopyası.
- `SHA256SUMS` — arşiv, SBOM ve manifest için LF/ASCII, `sha256sum -c` uyumlu satırlar
  (üçü de zorunludur).

ZIP sabit zaman damgası (1980-01-01) ve sıralı girdilerle yazılır; bu, arşivin
tekrar üretilebilirliğini kolaylaştırır, fakat farklı platformlar arası garanti
değildir. v1.2'den beri `SHA256SUMS` ve ZIP SSH ile imzalanır: imzalayıcı
`ssh-keygen -Y sign -f <özel-anahtar> -n file <dosya>` ile `SHA256SUMS.sig` ve
`<zip>.sig` üretir; `.sig` dosyaları GitHub sürümüne yüklenir. Açık anahtar
`release-keys/sable-release.pub` olarak depodadır. Doğrulamak için `allowed_signers`
dosyasına `* <release-keys/sable-release.pub içeriği>` satırını koyun ve
`ssh-keygen -Y verify -f allowed_signers -I <kimlik> -n file -s <dosya>.sig < <dosya>`
çalıştırın (kimlik = anahtar yorumu, örn. `sable-release-signing`). Bu bütünlük
kanıtıdır; kod imzası veya SLSA provenance değildir.

## 4. GitHub sürümüne ekleme

1. Commit'i ve annotated tag'i push et: `v1.1.0` (ve kullanılıyorsa eşleşen branch).
2. CI yeşil olmadan yayınlama.
3. Normal (prerelease olmayan) v1.1 release'ini
   `release-notes/RELEASE_NOTES_v1.1.md` ile oluştur; başlık `Stable Untested` kalır.
4. Artefaktları ekle: zip, `SHA256SUMS`, `RELEASE_MANIFEST.json`, `sbom.cdx.json`.
5. Artefaktları release SSH anahtarıyla imzala ve imzaları ekle: `SHA256SUMS` ve zip
   için `ssh-keygen -Y sign -f <özel-anahtar> -n file <dosya>`
   (`release-keys/sable-release.pub` depodadır), ardından `SHA256SUMS.sig` ve
   `<zip>.sig` dosyalarını sürüme yükle.
6. Yayınlanan varlıkları doğrula:

```powershell
gh release view v1.1.0 --json assets --jq '.assets[].name'
Get-FileHash -Algorithm SHA256 .\target\release-artifacts\sable-v1.1.0-windows-x86_64-gnu.zip
Get-Content .\target\release-artifacts\SHA256SUMS
```

Linux'ta eşdeğer doğrulama: `cd <artifacts> && sha256sum -c SHA256SUMS`. Paketlemeden
sonra `python scripts/check_reproducible.py --offline --bundle-dir target/release-artifacts`
çalıştırılır ve indirilen varlıklar yeniden doğrulanır.

## 5. Kapsam ve sınırlar

- Arşiv yalnızca **Windows x86_64 GNU** binary'sini içerir; başka platformlar için ayrı
  build/artifact gerekir.
- Kod imzalama, SLSA/build provenance, bağımsız yeniden derleme veya dış denetim
  **yoktur**. SSH ile imzalanan checksum/arşivler bütünlük kanıtıdır, kod imzası
  değildir. Bunlar v1.0 yolu haritasında değerlendirilmeye devam eder.
- `RELEASE_MANIFEST.json` çalışma ortamını ve hash'leri kaydeder; artefaktın güvenilir
  kaynaktan geldiğini tek başına kanıtlamaz.
- Checksum doğrulaması yalnızca indirme bütünlüğünü kontrol eder; kötü niyetli bir
  yayıncıya karşı korumaz.

## 6. v1.1 ile ilişki

Bu süreç `v1.1 Stable Untested (Blossom)` ([ROADMAP_v1.0_STABLE_UNTESTED.md](ROADMAP_v1.0_STABLE_UNTESTED.md))
yol haritasındaki v1.1 tedarik zinciri adımlarını uygular. Dış denetim, kapsamlı dış
test ve uzman incelemesi hâlâ yoktur; `Stable Untested` etiketi bunları kapsamaz.
