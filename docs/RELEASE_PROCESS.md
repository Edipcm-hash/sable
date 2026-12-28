# Sable sürüm süreci — v2.6.0 (Zatanna — Eşikli Kurtarma Sürümü)

> **Türkçe** | [English](RELEASE_PROCESS.en.md)

Bu belge Sable v2.6.0 sürümünün nasıl doğrulandığını, paketlendiğini ve yayınlandığını
anlatır. **Beta / Experimental: bağımsız dış denetim yoktur; üretimde kullanmayın.**
Checksum ve manifestler bütünlük kontrolüne yardımcı olur. Güncel sürüm varlıkları kod
imzalı değildir; bkz. §4.

## 1. Sürüm kimliği ve kaynak durumu

- Görünen ad: `v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü)`.
  Önceki adlar tarihsel notlarda kalır (v2.3.0 Blue Beetle, v2.2.0 Nightwing,
  v2.1.1/v2.1 Bumblebee, v2.0.x Terra, v1.8 Kid Flash, v1.7 Aqualad, v1.6 Beast Boy,
  v1.5 Cyborg, v1.4
  Starfire, v1.3 Raven, v1.2 Buttercup, v1.1 Blossom, v1.0 Robin).
- Git etiketi: `v2.6.0`; sürüm commit'i ve etiket aynı commit'i göstermelidir.
- Cargo sürümü: `2.6.0`; `package_release.py` etiket eşlemesini denetler.
- Sürüm notları: `release-notes/RELEASE_NOTES_v2.6.0.md` ve `.en.md`; dizin
  `release-notes/README(.en).md` tüm sürümlerin sıralı kataloğudur (v2.x, v1.x, ardından
  vB-0.x-beta beta'ları ve v0.x.0-alpha.1 alpha'ları). GitHub Releases sayfası
  sürümleri anlamsal sürüme göre değil tag'in oluşturulma tarihine göre listeler;
  API'de sıralama denetimi yoktur ve release'i yeniden oluşturmak bu sırayı değiştirmez.
- Çalışma ağacı temiz olmalıdır. Etiketli bir checkout'tan veya `Cargo.toml` sürümü
  etiketle eşleşen bir commit'ten derleyin.

## 2. Doğrulama

```powershell
cargo fmt --check
cargo clippy --all-targets --offline -- -D warnings
cargo test --all-targets --offline --locked
cargo test --doc --offline --locked
cargo deny check
cargo deny --manifest-path fuzz/Cargo.toml check
python scripts/generate_sbom.py --output sbom.cdx.json
python scripts/validate_sbom.py --sbom sbom.cdx.json
python scripts/check_docs.py
python scripts/trust_store.py --self-test
python scripts/check_reproducible.py --offline
python scripts/test_me.py --binary target/repro-a/release/sable.exe
python scripts/check_age_testkit.py --binary target/repro-a/release/sable.exe
python scripts/check_openpgp_interop.py --sable target/repro-a/release/sable.exe --gpg <gpg>
python scripts/check_tpm.py --sable target/repro-a/release/sable.exe   # yalnız yerel TPM 2.0
```

- SBOM: CycloneDX 1.5; `validate_sbom.py` yapısal tutarlılığı denetler (kök Cargo
  sürümü, benzersiz `bom-ref`, her bileşen için bağımlılık düğümü, bilinmeyen hedef
  yok, geçerli JSON tipleri, boş olmayan bileşenler ve kökten erişilebilirlik).
  İsteğe bağlı `--schema <bom-1.5.schema.json>` resmi JSON Schema'yı uygular
  (`jsonschema` Python paketi gerekir).
- `check_reproducible.py` aynı makine ve araç zincirinde iki sürüm derlemesini
  karşılaştırır; ortamlar arası garanti değildir. `--bundle-dir <dizin>` ile LF
  `SHA256SUMS`, manifest binary hash/boyutu ve arşivdeki binary/SBOM/manifestin
  denetlenen derlemeyle uyumunu da denetler.
- `check_docs.py` yerel Markdown bağlantılarını, Cargo/SBOM/Test Me sürüm uyumunu,
  güncel Test Me sayılarını, SECURITY destek tablolarını ve STATUS tekrarlanabilir
  hash iddiasını denetler.
- CI işleri: `test` (fmt, docs check, trust-store self-test, Python yardımcı
  kontrolleri, clippy, testler, doc testleri, release derlemesi, Test Me, SBOM
  üretimi/doğrulaması, paketleme smoke, age 1.4 interop, C2SP/CCTV testkit ve
  GnuPG OpenPGP interop), `windows-test` (MSVC host), `audit`, `deny`, `formal`,
  `timing-probes` (gösterge niteliğinde, bloklamaz), `reproducible`,
  `reproducible-windows` (GNU-host Rust 1.100.0 sabitli; bloklayıcı), `osv-scan` ve
  ayrı çoklu-OS `fuzz` iş akışı. TPM donanım testleri yalnız yereldir; barındırılan
  runner'larda genellikle TPM yoktur.
- age 1.4 binary interop, C2SP/CCTV testkit (sabitlenmiş tarball) ve GnuPG 2.4.9
  OpenPGP interop mühendislik kontrolleridir; dış denetim değildir.
- `platform-build.yml` Linux x86_64 GNU, macOS native ve Windows x86_64 MSVC
  paketlerini derleyip smoke test eder. Sürüm için etikette `release_tag=v2.6.0` ile
  tetikleyin; artifact'ları sürüm varlıklarına terfi eder.
- v2.6.0 paket build workflow'ları artifact'ları için build-time provenance üretir (bkz.
  [PROVENANCE](PROVENANCE.md)); yayınlanmış v2.3.0 varlıkları yalnız sürüm dosyası
  attestation'ı taşır.

## 3. Paketleme ve checksum'lar

**Windows x86_64 GNU (birincil paket, kontrollü yerel derleme):**

```powershell
python scripts/package_release.py --tag v2.6.0 `
  --binary target/repro-a/release/sable.exe --target-label windows-x86_64-gnu
```

Çıktılar `target/release-artifacts-v260/` altındadır:
`sable-v2.6.0-windows-x86_64-gnu.zip`, `RELEASE_MANIFEST.json`, `sbom.cdx.json` ve
`SHA256SUMS`. ZIP içinde `sable.exe`, `sbom.cdx.json`, `RELEASE_MANIFEST.json`,
README (EN/TR), SECURITY (TR/EN), `LICENSE-MIT`, `LICENSE-APACHE` ve sürüm notları
bulunur.

**Diğer platformlar (CI artifact'ları):**

```powershell
gh workflow run platform-build.yml --ref v2.6.0 -f release_tag=v2.6.0
gh workflow run linux-arm64.yml --ref main
gh workflow run windows-arm64.yml --ref main
# macOS native ve Intel: sürüm commit'ini macos-v260 dalına itin (macos-v260.yml)
```

| Hedef etiketi | Kaynak iş akışı | Notlar |
|---|---|---|
| `linux-x86_64-gnu` | `platform-build.yml` | Ubuntu runner |
| `linux-aarch64-gnu` | `linux-arm64.yml` | Cross derleme; QEMU altında Test Me v11 |
| `windows-x86_64-msvc` | `platform-build.yml` | Windows MSVC runner |
| `windows-aarch64-msvc` | `windows-arm64.yml` | `windows-11-arm` runner |
| `macos-native` | `platform-build.yml` veya `macos-v260` | Apple Silicon runner derlemesi |
| `macos-x86_64` | `macos-v260` | `macos-15` üzerinde Intel derleme, Rosetta smoke |
| `windows-x86_64-gnu` | kontrollü yerel derleme | Birincil tekrarlanabilir paket |

Her artifact dizini (`sable-build-<hedef>`) kendi
`sable-v2.6.0-<hedef>.zip`, `RELEASE_MANIFEST.json`, `sbom.cdx.json` ve
`SHA256SUMS` dosyalarını içerir. Her paket Windows GNU ZIP'iyle aynı düzendedir.
macOS artifact'ları yerel mimari derlemeleridir; universal binary değildir.

**Sürüm varlıkları:** yedi ZIP, Windows GNU `RELEASE_MANIFEST.json`, diğer altı
platform için `RELEASE_MANIFEST-<hedef>.json` olarak adlandırılmış manifestler,
`sbom.cdx.json` ve eklenen dosyaları kapsayan tek bir üst düzey `SHA256SUMS`
(16 dosya) eklenir. Platform çıktıları birleştirildikten sonra `SHA256SUMS`
güncellenir. `--allow-untagged` yalnız CI smoke derlemelerinde; `--allow-dirty` yalnız
yerel denemelerde kullanılır ve `working_tree_dirty: true` olarak kaydedilir. ZIP'ler
sabit zaman damgası (1980-01-01) ve sıralı girdiler kullanır.

**İmzalama durumu:** v1.2 sürüm varlıkları `release-keys/sable-release.pub` ile
SSH-imzalıydı; bu o sürüm için bütünlük kanıtıydı, kod imzalama veya SLSA değildi.
v2.6.0 CI-derlenen paketleri build workflow'larından **build-time SLSA provenance**
taşır; birleşik sürüm dosyaları yükleme sonrasında üretilen bir **sürüm dosyası
attestation'ı** taşır; koşu kimlikleri [PROVENANCE](PROVENANCE.md) belgesinde kayıtlıdır.
Yerelde derlenen Windows GNU paketi sürüm dosyası attestation'ı taşır. Hiçbir varlığı kod
imzalı veya notarized olarak adlandırmayın.

**Build-time provenance (v2.6.0):** `platform-build.yml`,
`linux-arm64.yml`, `windows-arm64.yml` ve `macos-v260.yml` workflow'ları artık
paketlemeden sonra `actions/attest-build-provenance` çağırır. Bunları etikette tetikleyin
ve CI'da derlenen her paketi build workflow'unu zorunlu signer yaparak
(`--signer-workflow`) doğrulayın. Yerelde derlenen Windows GNU paketi ve birleşik sürüm
dosyaları sürüm dosyası attestation'ı olarak kalır; test koşuları, kapsam ve sınırlar
için [PROVENANCE](PROVENANCE.md) belgesine bakın.

## 4. GitHub sürümünü yayınlama

1. Sürüm commit'ini ve açıklamalı `v2.6.0` etiketini itin.
2. Gerekli CI işleri yeşile dönene kadar bekleyin; bloklayıcı Windows reproducibility
   dahil.
3. `platform-build.yml` iş akışını `v2.6.0` etiketinde `release_tag=v2.6.0` ile
   tetikleyin; `linux-arm64.yml`, `windows-arm64.yml` ve `macos-v260.yml` iş akışlarını
   `v2.6.0` etiketinde tetikleyin; Windows GNU paketini etiketten yerelde derleyin.
   Build workflow'ları paketleri için build-time provenance üretir.
4. Normal (prerelease değil) v2.6.0 sürümünü
   `release-notes/RELEASE_NOTES_v2.6.0.en.md`den oluşturun; başlık
   `Beta / Experimental (Zatanna — Threshold Recovery Release)`
   içerir. Sürüm gövdesini `python scripts/fix_release_body.py --notes-file
   release-notes/RELEASE_NOTES_v2.6.0.en.md --tag v2.6.0 --output
   target/release-body-v2.6.0.md` ile üretin ve `gh release create/edit --notes-file`
   komutuna bu dosyayı verin. Sürüm gövdesi depo kökünde duruyormuş gibi işlendiği için
   depoda çalışan göreli bağlantılar (`Türkçe`, `../docs/...`) mutlak tag URL'lerine
   çevrilmezse sürüm sayfasında 404 olur.
5. Yedi ZIP, altı platform manifesti, `RELEASE_MANIFEST.json`, `sbom.cdx.json` ve
   birleşik `SHA256SUMS` ekleyin.
6. Doğrulayın:

```powershell
gh release view v2.6.0 --json assets --jq '.assets[].name'
Get-FileHash -Algorithm SHA256 .\target\release-artifacts-v260\sable-v2.6.0-windows-x86_64-gnu.zip
Get-Content .\target\release-artifacts-v260\SHA256SUMS
```

Linux'ta: `cd <artifacts> && sha256sum -c SHA256SUMS`. Yüklemeden önce
`python scripts/check_reproducible.py --offline --bundle-dir <windows-gnu-bundle>`
çalıştırın ve indirilen varlıkları yeniden doğrulayın.

7. `sable-cli` 2.6.0'ı elle tetiklenen `.github/workflows/publish-crates.yml`
   (`dry_run=false`) ile yayınlayın; crates.io'dan `cargo install` ve `cargo binstall`
   doğrulayın.
8. Homebrew tap formülünü/checksum'larını v2.6.0 için güncelleyin ve Linux/macOS
   doğrulamasını koşun. Winget manifestini güncelleyin (2.3.0 PR #519378 hâlâ açık
   olabilir).
9. Birleşik sürüm dosyaları için `attest-release.yml` iş akışını `tag=v2.6.0` ile
   tetikleyin; build workflow'larından gelen paketler için ayrıca
   `gh attestation verify <dosya> --repo Edipcm-hash/sable --signer-workflow <workflow>`
   ile build-time provenance'ı doğrulayın ve koşu kimliklerini
   [PROVENANCE](PROVENANCE.md) belgesine kaydedin.
10. Yayınlanan sürüme karşı `installer-smoke.yml` iş akışını tetikleyin ve altı
    installer işinin tümünü doğrulayın.
11. [STATUS](STATUS.md) belgesini derleme, CI, crates.io, binstall, tap, installer ve
    attestation koşu kimlikleriyle güncelleyin; `[skip ci]` ile commit edin.

## 5. Kapsam ve sınırlar

- v2.6.0 yedi paket yayınlar: Windows x86_64 GNU, Linux x86_64 GNU, macOS native,
  macOS Intel, Linux ARM64, Windows x86_64 MSVC ve Windows ARM64 MSVC. Windows GNU
  paketi kontrollü yerel ortamda; diğer altısı ilgili runner'larda GitHub Actions ile
  derlenir.
- v2.6.0'da kod imzalama, notarization, bağımsız yeniden derleme veya dış denetim yoktur.
  Build-time provenance altı CI-derlenen platform paketini build workflow'larına, kaynak
  commit/ref'ine ve koşuya bağlar; tekrarlanabilir derlemeyi veya hatasızlığı kanıtlamaz.
  Yerelde derlenen Windows GNU paketi ve birleşik sürüm dosyaları sürüm dosyası
  attestation'ı olarak kalır. v1.2'nin SSH imzaları o sürümün varlıklarına özeldi. Bkz.
  [PROVENANCE](PROVENANCE.md).
- Manifestler ortamı ve hash'leri kaydeder; tek başına artifact'ın güvenilir bir
  kaynaktan geldiğini kanıtlamaz. Checksum doğrulaması yalnız indirme bütünlüğünü
  denetler; kötü niyetli bir yayıncıya karşı korumaz.
- Kontrollü yerel Windows GNU yeniden derlemesi bayt-özdeştir (`52c616ed…`, 8.869.376 B).
  Barındırılan Windows GNU işi GNU-host Rust 1.100.0 sabitler ve iki derlemenin
  bayt-özdeş olmasını şart koşar. Barındırılan ve yerel hash'lerin eşitliği iddia
  edilmez; ortamlar arası hash eşitliği iddia edilmez.
- macOS artifact'ları yerel runner derlemeleridir; universal binary değildir. Windows
  MSVC ve ARM64, kontrollü tekrarlanabilir GNU paketi değildir.
- OpenPGP desteği açık sertifikalı doğrulamalı klasik SEIPD v1 köprüsüdür; `openpgp-sign`
  (ayrık, clearsigned ve yalnız imzalı) ve `openpgp-encrypt --sign-key` (imzalı+şifreli
  mesajlar) v2.4.0'da; isteğe bağlı imzalı parola tabanlı (simetrik) mesajlar v2.5.0'da
  yayınlandı. Güven ağı, iptal/son kullanma politikası, Argon2 S2K, OpenPGP AEAD/SEIPD
  v2 veya RFC 9980 PQ yoktur. Simetrik S2K yinelemeli-tuzlu SHA-256'dır ve bellek-sert
  değildir. age
  köprüsü klasiktir (X25519, scrypt, ssh-ed25519); `age1pq1`, `ssh-rsa` veya plugin
  yoktur. TPM desteği yalnız parolayı bekleyişte mühürler (yalnız donanım varlığı);
  donanım destekli Sable anahtarları, KMS, HSM veya ssh-agent değildir. Kimlik parolası
  için çevrimdışı N-of-K eşikli kurtarma paylaşımları v2.6.0'da yayınlandı; kurtarma
  servisi, escrow, donanım koruması veya KMS/HSM entegrasyonu değildir. Bkz.
  [RECOVERY](RECOVERY.md).

## 6. Önceki sürümlerle ilişki

v1.6 v1.2 sonrası planı kapattı: v1/v2 biçimleri uyumlu kalır, v3 ertelenir ve proje
bakım moduna geçer. v1.7 ilk bakım sürümü; v1.8 kripto/RNG bağımlılık geçişi; v1.9
doğrulama/sınırlı bellek kontrolleri; v2.0 dağıtımı açtı (Beta etiketi, ASCII armor,
kurucular); v2.1 classical-only SSH Ed25519 alıcılarını; v2.1.1 Windows ARM64 ve
bağımlılık tazelemesini; v2.2.0 paralel akışı, `rekey`'i, age v1 X25519 köprüsünü ve
  SLSA sürüm dosyası attestation'ını; v2.3.0 `passwd`, genişletilmiş age köprüsü, klasik
  OpenPGP köprüsü ve TPM mühürlü parolaları; v2.4.0 OpenPGP imzalama, imzalı+şifreli
  mesajlar ve build-time provenance ekler; v2.5.0 isteğe bağlı imzalı parola tabanlı
  (simetrik) OpenPGP mesajlarını ekler; v2.6.0 kimlik parolası için çevrimdışı N-of-K
  eşikli kurtarma paylaşımlarını ekler. Hiçbiri Sable v1/v2 tel biçimini değiştirmez.
  v3'ün yeniden açılma koşulları [V3_DECISION.md](V3_DECISION.md) ve
[ROADMAP_NEXT.md](ROADMAP_NEXT.md) içindedir. Dış denetim, kapsamlı dış test ve uzman
incelemesi hâlâ yoktur; `Beta / Experimental` bunları kapsamaz.

Ayrıca bkz.: [README](../README.tr.md), [SECURITY](../SECURITY.md),
[COMPATIBILITY](COMPATIBILITY.md), [PROVENANCE](PROVENANCE.md),
[BENCHMARK](BENCHMARK.md).
