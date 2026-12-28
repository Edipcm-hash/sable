# Sürüm provenance'ı ve imzalama durumu

> **Türkçe** | [English](PROVENANCE.en.md)

**Durum:** Beta / Experimental; 28 Aralık 2026.

## Mevcut olan (v2.1.1, v2.2.0 ve v2.3.0)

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

## Sınırlar — bunu okuyun

- **Bu bir sürüm dosyası attestation'ıdır, build-time build attestation'ı değildir.**
  Workflow yayınlanmış varlıkları indirip özetlerini onaylar. Binary'lerin etiketli
  kaynaktan derlendiğini, build'in izole veya tekrarlanabilir olduğunu ya da
  hatalardan arınmış olduğunu **kanıtlamaz**. Derleme ayrı platform workflow'larında
  yapılmıştır.
- **Sable'ı “SLSA sertifikalı” veya belirli bir SLSA seviyesinde yapmaz.** Predicate
  türü SLSA provenance v1'dir; seviye iddiası yoktur.
- **Bu kod imzalama veya notarization değildir.** Windows Authenticode sertifikası,
  Apple Developer ID imzası veya notarization bileti yoktur. macOS Gatekeeper ve
  Windows SmartScreen uyarı gösterebilir.
- v2.1.1 ve v2.2.0 için attestation'ın kaydettiği kaynak repo commit'i `main` üzerindeki
  workflow commit'idir (v2.1.1 için `2a47421`), tag commit'i değildir; o tag'ler
  değişmedi. v2.3.0 workflow'u etikette koştuğu için kaydedilen kaynak commit v2.3.0 tag
  commit'idir (`a74f362`). Bu yine de attestation'ı build-time provenance kaydı yapmaz.
- Attestation, v2.1.1 varlıkları yayınlandıktan sonra eklendi; dosya hash'leri
  release'e eklenen `SHA256SUMS` ile aynıdır.
- Bağımsız denetim veya dış test yoktur; bkz. [SECURITY](../SECURITY.md). Provenance
  bir güvenlik kanıtı değildir.

## Mevcut olmayan

- Windows Authenticode / macOS Developer ID imzalama / notarization.
- Gerçek build workflow'larından SLSA build-time provenance veya
  reproducible-build attestation'ı.
- Attested `sbom.cdx.json` dosya özeti ötesinde imzalı SBOM.
- npm/PyPI tarzı paket imzalama veya GitHub/Sigstore ötesinde şeffaflık günlüğü.

## Yol haritası

Sonraki sürümlerde attestation, yüklemeden önce build workflow'larının içine
eklenmelidir; imzalama adımları bakımcının sağlayacağı sertifikalara bağlı olmalıdır.
O zamana kadar mevcut attestation'ı, build bütünlüğünün veya üretim hazırlığının kanıtı
değil, yayınlanan sürüm dosyaları için bir bütünlük kaydı olarak değerlendirin.
