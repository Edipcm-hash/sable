# Sürüm provenance'ı ve imzalama durumu

> **Türkçe** | [English](PROVENANCE.en.md)

**Durum:** Beta / Experimental; 28 Aralık 2026.

## Mevcut olan (v2.1.1–v2.6.0)

v2.1.1 sürüm dosyaları için
[`.github/workflows/attest-release.yml`](../.github/workflows/attest-release.yml)
workflow'u tarafından `actions/attest-build-provenance` v3.2.0 (pinli SHA) ve Sigstore
keyless imzayla **GitHub artifact attestation**'ları üretildi. Workflow run:
**`52189017031`** — success.

v2.2.0 sürüm dosyaları aynı yolla **`52196658239`** workflow run'ında attest edildi
— success (16 dosya). `gh attestation verify` v2.2.0 Linux x86_64 ZIP'inde de
çalıştırıldı ve 0 döndü.

v2.3.0 sürüm dosyaları aynı workflow ile **`52212942501`** run'ında attest edildi —
success (16 dosya). Workflow `v2.3.0` etiketinde tetiklendi; `gh attestation verify`
16 v2.3.0 sürüm dosyasının tümünde başarılı oldu.

Attestation, **SLSA build provenance v1** predicate'i içeren bir in-toto ifadesidir ve
yayınlanan 16 dosyanın (yedi ZIP, altı manifest, `RELEASE_MANIFEST.json`,
`SHA256SUMS`, `sbom.cdx.json`) SHA-256 özetlerini workflow run'ına bağlar. İndirilen
bir dosyayı şöyle doğrulayın:

```sh
gh attestation verify sable-v2.1.1-linux-x86_64-gnu.zip --repo Edipcm-hash/sable
gh attestation verify sable-v2.1.1-linux-x86_64-gnu.zip \
  --repo Edipcm-hash/sable --format json
gh attestation verify sable-v2.2.0-linux-x86_64-gnu.zip --repo Edipcm-hash/sable
gh attestation verify sable-v2.3.0-linux-x86_64-gnu.zip --repo Edipcm-hash/sable
```

`gh attestation verify` 16 v2.3.0 sürüm dosyasının tümünde ve v2.1.1/v2.2.0 Linux
x86_64 ZIP'lerinde çalıştırıldı; 0 döndü. v2.1.1/v2.2.0 sonucu `buildSignerURI` =
`.../.github/workflows/attest-release.yml@refs/heads/main` gösterdi; v2.3.0 sonucu
`...@refs/tags/v2.3.0`, `buildSignerDigest` =
`a74f362be7a00d0ca8b8060a2047c2184eeaab37` (tag commit'i) ve beklenen SHA-256'yı
attestation konu listesinde gösterdi.

v2.4.0 sürüm dosyaları aynı workflow ile **`52242109579`** koşusunda onaylandı — success
(16 dosya). Workflow `v2.4.0` etiketinde tetiklendi; `gh attestation verify`, 16 v2.4.0
sürüm dosyasının tümü için `attest-release.yml` imzalayanı ile geçti ve sonuç
`...@refs/tags/v2.4.0` ile `buildSignerDigest` =
`53cc788d0d235cbb62c02c25e4b09b11a02999c9` (tag commit'i) gösterdi.

v2.5.0 sürüm dosyaları aynı workflow ile **`52267171807`** koşusunda onaylandı — success
(16 dosya). Workflow `v2.5.0` etiketinde tetiklendi; `gh attestation verify`, 16 v2.5.0
sürüm dosyasının tümü için `attest-release.yml` imzalayanı ile geçti ve sonuç
`...@refs/tags/v2.5.0` ile `buildSignerDigest` =
`564ed758850f1fbb378ca1568b5a915b4f81ca5e` (tag commit'i) gösterdi.

v2.6.0 sürüm dosyaları aynı workflow ile **`52301144295`** koşusunda onaylandı — success
(16 dosya, 1. deneme). Workflow `v2.6.0` etiketinde tetiklendi; `gh attestation verify`,
16 v2.6.0 sürüm dosyasının tümü için `attest-release.yml` imzalayanı ile geçti ve sonuç
`...@refs/tags/v2.6.0` ile `buildSignerDigest` =
`03e8a2971e33d540598ac94e79be2feabc9cfacc` (tag commit'i) gösterdi.

v2.4.0, v2.5.0 ve v2.6.0'da altı CI-derlenen platform paketi build-time provenance taşır
(sonraki bölüm); yerelde derlenen Windows GNU paketi ve birleşik sürüm dosyaları sürüm
dosyası attestation'ı taşır. Sürüm koşu kimlikleri [STATUS](STATUS.md) belgesinde
kayıtlıdır.

## v2.4.0, v2.5.0 ve v2.6.0 build-time provenance

v2.4.0, v2.5.0 ve v2.6.0'da dört sürüm paketi workflow'u build-time provenance'ı
kendisi üretir; paketlemeden hemen sonra ve artifact yüklemesinden önce:

- `.github/workflows/platform-build.yml` — Linux x86_64 GNU, macOS native, Windows
  x86_64 MSVC.
- `.github/workflows/linux-arm64.yml` — Linux ARM64.
- `.github/workflows/windows-arm64.yml` — Windows ARM64.
- `.github/workflows/macos-v240.yml` — v2.4.0 için macOS native ve Intel (aşağıdaki
  yayın öncesi tatbikat `macos-v230.yml` kullandı); v2.5.0 için
  `.github/workflows/macos-v250.yml` ve v2.6.0 için
  `.github/workflows/macos-v260.yml` aynı işi yapar.

Her biri paketlenen dosyaları subject olarak `actions/attest-build-provenance` v3.2.0
(pinli SHA) çağırır. Bu, `attest-release.yml` ile aynı action'dır; ancak burada dosyaları
üreten build workflow'unun içinde çalışır. SLSA provenance v1 predicate'li in-toto
ifadesi ZIP, platform manifesti, `sbom.cdx.json` ve `SHA256SUMS` özetlerini build
workflow'una, kaynak commit/ref'ine ve workflow run'ına bağlar.

`0f4a82a` commit'inde yayın öncesi test koşuları (yayınlanmış sürüm değil; artifact'lar
`--allow-untagged` ile üretildi ve ARM64 workflow'ları test artifact'larında `v2.3.0`
etiketini kullanır):

| Workflow / run | Paketler | Sonuç |
|---|---|---|
| `platform-build.yml` `52231390878` | Linux x86_64 GNU, macOS native, Windows x86_64 MSVC | success; üç ZIP'in tümü doğrulandı |
| `linux-arm64.yml` `52231391169` | Linux ARM64 | success; ZIP doğrulandı |
| `windows-arm64.yml` `52231390977` | Windows ARM64 | success; ZIP doğrulandı |
| `macos-v230.yml` `52233700013` | macOS native + Intel | success; iki ZIP de doğrulandı. Önceki deneme (`52231421815`) macOS arm64 runner bulunamadığı için 15 dakika sonra iptal edilmişti; yeniden deneme başarılı oldu. |

`gh attestation verify <zip> --repo Edipcm-hash/sable` altı hedef etiketini kapsayan
yedi CI-derlenen ZIP'in tümü için başarılı oldu (macOS native iki workflow tarafından
da derlendi). JSON sonucu `buildSignerURI` olarak `refs/heads/main` üzerindeki build workflow'unu,
`buildSignerDigest` olarak `0f4a82af...` değerini ve `runInvocationURI` olarak ilgili
build run'ını gösterdi (örneğin `platform-build` için
`.../actions/runs/52231390878`). macOS native hem `platform-build.yml` hem
`macos-v230.yml` üzerinden, Intel paketi ise `macos-v230.yml` üzerinden doğrulandı. Bu
bir yayın öncesi tatbikattı; sürümün kendisi etikette derlendi:

| Workflow / run | Paketler | Sonuç |
|---|---|---|
| `platform-build.yml` `52239654997` | Linux x86_64 GNU, macOS native, Windows x86_64 MSVC | success; üç ZIP'in tümü doğrulandı |
| `linux-arm64.yml` `52239658121` | Linux ARM64 | success; ZIP doğrulandı |
| `windows-arm64.yml` `52239661735` | Windows ARM64 | success; ZIP doğrulandı |
| `macos-v240.yml` `52239665115` | macOS native + Intel | success; iki ZIP de doğrulandı |

Altı CI-derlenen v2.4.0 sürüm paketi (yedi ZIP; macOS native hem `platform-build.yml`
hem `macos-v240.yml` tarafından derlendi) için `gh attestation verify`,
`--signer-workflow`, `--source-ref refs/tags/v2.4.0` ve
`--source-digest 53cc788d0d235cbb62c02c25e4b09b11a02999c9` ile koşuldu ve geçti. JSON
sonucu `buildSignerURI` olarak `@refs/tags/v2.4.0`, `buildSignerDigest` olarak
`53cc788d...` ve `sourceRepositoryRef` olarak `refs/tags/v2.4.0` gösterdi. Sürüm koşu
kimlikleri [STATUS](STATUS.md) belgesinde kayıtlıdır.

v2.5.0 sürümü de etikette derlendi:

| Workflow / run | Paketler | Sonuç |
|---|---|---|
| `platform-build.yml` `52253382023` | Linux x86_64 GNU, macOS native, Windows x86_64 MSVC | success; üç ZIP'in tümü doğrulandı |
| `linux-arm64.yml` `52253385595` | Linux ARM64 | success; ZIP doğrulandı |
| `windows-arm64.yml` `52253389643` | Windows ARM64 | success; ZIP doğrulandı |
| `macos-v250.yml` `52265372070` | macOS native + Intel | success; iki ZIP de doğrulandı. Daha önceki macOS denemeleri (`52253393381`, `52257841314`, `52260252444`, `52262755502`) GitHub `macos-15` runner ayıramadığı için 15 dakika sonra iptal edilmişti; yeniden deneme başarılı oldu. |

Altı CI-derlenen v2.5.0 sürüm paketi (yedi ZIP; yayınlanan macOS native ZIP'i
`platform-build.yml` `52253382023` koşusundan, Intel ZIP'i `macos-v250.yml`
`52265372070` koşusundan geldi) için `gh attestation verify`, `--signer-workflow`,
`--source-ref refs/tags/v2.5.0` ve `--source-digest
564ed758850f1fbb378ca1568b5a915b4f81ca5e` ile koşuldu ve geçti (yedi ZIP'i kapsayan altı
signer kontrolü). JSON sonucu `buildSignerURI` olarak `@refs/tags/v2.5.0`,
`buildSignerDigest` olarak `564ed758...` ve `sourceRepositoryRef` olarak
`refs/tags/v2.5.0` gösterdi.

v2.6.0 sürümü de etikette derlendi:

| Workflow / run | Paketler | Sonuç |
|---|---|---|
| `platform-build.yml` `52281651035` | Linux x86_64 GNU, macOS native, Windows x86_64 MSVC | success; üç ZIP'in tümü doğrulandı |
| `linux-arm64.yml` `52281655109` | Linux ARM64 | success; ZIP doğrulandı |
| `windows-arm64.yml` `52281659184` | Windows ARM64 | success; ZIP doğrulandı |
| `macos-v260.yml` `52298522350` | macOS native + Intel | success; iki ZIP de doğrulandı. Daha önceki denemeler (`52281663350`, `52283277228`, `52285843761`, `52295996356`) GitHub `macos-15` runner ayıramadığı için 15 dakika sonra iptal edilmişti; beşinci deneme başarılı oldu. |

Altı CI-derlenen v2.6.0 sürüm paketi (yedi ZIP; yayınlanan macOS native ZIP'i
`platform-build.yml` `52281651035` koşusundan, Intel ZIP'i `macos-v260.yml`
`52298522350` koşusundan geldi) için `gh attestation verify`, `--signer-workflow`,
`--source-ref refs/tags/v2.6.0` ve `--source-digest
03e8a2971e33d540598ac94e79be2feabc9cfacc` ile koşuldu ve geçti (yedi ZIP'i kapsayan altı
signer kontrolü). JSON sonucu `buildSignerURI` olarak `@refs/tags/v2.6.0`,
`buildSignerDigest` olarak `03e8a297...` ve `sourceRepositoryRef` olarak
`refs/tags/v2.6.0` gösterdi.

Build workflow'unu zorunlu signer olarak doğrulayın, örnek:

```sh
gh attestation verify sable-vX.Y.Z-linux-x86_64-gnu.zip \
  --repo Edipcm-hash/sable \
  --signer-workflow Edipcm-hash/sable/.github/workflows/platform-build.yml
```

Windows x86_64 GNU paketi yerelde derlenir ve bu workflow'lar kapsamında değildir;
kontrollü yerel tekrarlanabilir derleme ve `attest-release.yml` içindeki sürüm dosyası
attestation'ı ile kapsanmaya devam eder. Üst düzey birleşik `SHA256SUMS` ve yeniden
adlandırılan platform sürüm manifestleri sürüm birleştirme sırasında üretilir; bu nedenle
onlar da sürüm dosyası attestation'ı olarak kalır.

## Sınırlar — bunu okuyun

- **v2.1.1–v2.3.0 yayınlanmış varlıkları yalnız sürüm dosyası attestation'ı taşır.**
  v2.4.0, v2.5.0 ve v2.6.0, altı CI-derlenen platform paketi için build-time provenance ekler. Tarihsel
  sürüm dosyası workflow'u yayınlanmış varlıkları indirip özetlerini onaylar. Binary'lerin etiketli
  kaynaktan derlendiğini, build'in izole veya tekrarlanabilir olduğunu ya da
  hatalardan arınmış olduğunu **kanıtlamaz**. Derleme ayrı platform workflow'larında
  yapılmıştır.
- **Build-time provenance tekrarlanabilir derleme kanıtı değildir.** Artifact'ları build
  workflow'una, kaynak commit/ref'ine ve run'a bağlar; izolasyonu, bit-bazında
  tekrarlanabilirliği veya hatasızlığı kanıtlamaz ve kaynak ile workflow bütünlüğüne
  bağlıdır.
- **Kapsam kısmi.** Yerelde derlenen Windows x86_64 GNU paketi ve birleşik sürüm
  dosyaları build-time attested değildir. Yukarıdaki kapsam notlarına bakın.
- **Sable'ı “SLSA sertifikalı” veya belirli bir SLSA seviyesinde yapmaz.** Predicate
  türü SLSA provenance v1'dir; seviye iddiası yoktur.
- **Bu kod imzalama veya notarization değildir.** Windows Authenticode sertifikası,
  Apple Developer ID imzası veya notarization bileti yoktur. macOS Gatekeeper ve
  Windows SmartScreen uyarı gösterebilir.
- v2.1.1 ve v2.2.0 için attestation'ın kaydettiği kaynak repo commit'i `main` üzerindeki
  workflow commit'idir (v2.1.1 için `2a47421`), tag commit'i değildir; o tag'ler
  değişmedi. v2.3.0 workflow'u etikette koştuğu için kaydedilen kaynak commit v2.3.0 tag
  commit'idir (`a74f362`); v2.4.0 sürüm dosyası attestation'ı etikette koştu ve
  `53cc788` kaydetti; v2.5.0 `564ed75` ve v2.6.0 `03e8a29` kaydetti. Bu yine de sürüm
  dosyası attestation'ını build-time provenance kaydı yapmaz.
- Attestation, v2.1.1 varlıkları yayınlandıktan sonra eklendi; dosya hash'leri
  release'e eklenen `SHA256SUMS` ile aynıdır.
- Bağımsız denetim veya dış test yoktur; bkz. [SECURITY](../SECURITY.md). Provenance
  bir güvenlik kanıtı değildir.

## Mevcut olmayan

- Windows Authenticode / macOS Developer ID imzalama / notarization.
- Yerelde derlenen Windows GNU paketi veya birleşik sürüm dosyaları (birleşik
  `SHA256SUMS` ve sürüm manifestleri) için build-time provenance.
- Reproducible-build attestation'ı.
- Attested `sbom.cdx.json` dosya özeti ötesinde imzalı SBOM.
- npm/PyPI tarzı paket imzalama veya GitHub/Sigstore ötesinde şeffaflık günlüğü.

## Yol haritası

Gelecek sürümlerde bu build workflow'ları etikette tetiklenmeye devam etmeli ki
build-time provenance tag ref'ini/commit'ini kaydetsin; build-time attestation yerelde
derlenen Windows GNU paketi ile birleşik sürüm dosyalarına da genişletilmelidir.
İmzalama adımları bakımcının sağlayacağı sertifikalara bağlı kalır. Mevcut
attestation'ları build bütünlüğü, tekrarlanabilir derleme veya üretim hazırlığı kanıtı
değil, bütünlük ve provenance kaydı olarak değerlendirin.
