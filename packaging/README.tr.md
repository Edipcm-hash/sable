# Paketleme ve dağıtım durumu

> [English](README.md) | **Türkçe**

**v2.4.0 Beta / Experimental (Jericho — OpenPGP İmzalama ve Provenance Sürümü)**.
Sürüm varlıkları ve checksum'lar
https://github.com/Edipcm-hash/sable/releases/tag/v2.4.0 adresindedir (16 dosya;
derleme ve doğrulama koşu kimlikleri için [STATUS](../docs/STATUS.md) belgesine bakın).

## Homebrew — canlı tap

Tap https://github.com/Edipcm-hash/homebrew-sable adresinde yayındadır
(`Formula/sable.rb`); v2.4.0 ZIP SHA-256 değerlerine sabitlenmiştir:

```sh
brew tap Edipcm-hash/sable
brew trust Edipcm-hash/sable   # Homebrew üçüncü taraf tap'lerine güvenmeyi gerektirir
brew install sable
sable --version                # sable 2.4.0 (Beta / Experimental)
```

Desteklenenler: macOS arm64 (Apple Silicon), macOS Intel ve Linux x86_64/arm64
(glibc). Tap deposu Linux ve macOS 15 Apple Silicon üzerinde `brew audit --strict
--online` + tap kurulumu + smoke çalıştırır. v2.4.0 için Linux doğrulaması
`52242200522` koşusunda geçti; macOS 15 Apple Silicon doğrulaması `52242200459`
koşusuyla tetiklendi ve yazım sırasında hâlâ runner kuyruğundaydı. Son durum:
https://github.com/Edipcm-hash/homebrew-sable/actions.

`homebrew/sable.rb.template`, canlı formülün depo içindeki referans kopyasıdır.

## winget — PR'lar açık, birleştirme bekliyor

`winget/manifests/e/Edipcm/Sable/2.4.0/`, `Edipcm.Sable` için üç dosyalı manifesti
(x64 ve ARM64 portable ZIP'leri) içerir ve yayınlanan v2.4.0 hash'leriyle eşleşir:

```sh
winget validate --manifest packaging/winget/manifests/e/Edipcm/Sable/2.4.0
# Manifest validation succeeded.
```

v2.4.0 manifesti **https://github.com/microsoft/winget-pkgs/pull/519512** olarak
açıktır. Yazım sırasında Pull Request Validation, Manifest Validation, URLs Validation,
URL Domain Validation ve Manifest Policy Validation geçmişti; Installers Scan,
Installation Validation, Installer Metadata Validation, Catalog Content Verification ve
Validation Completed hâlâ bekliyordu. Önceki 2.3.0 manifesti
(`winget/manifests/e/Edipcm/Sable/2.3.0/`)
**https://github.com/microsoft/winget-pkgs/pull/519378** ve 2.1.1 manifesti
(`winget/manifests/e/Edipcm/Sable/2.1.1/`)
**https://github.com/microsoft/winget-pkgs/pull/519258** olarak açıktır; yazım sırasında
hiçbiri birleştirilmedi. Birleştirildikten sonra winget `Edipcm.Sable` paketini
listeleyecek.

## Linux ARM64, macOS Intel ve Windows ARM64

v2.4.0 yedi platform ZIP'inin tümünü içerir. ARM64 ve Intel artefaktları:

| Hedef | Koşu | Doğrulama |
|---|---|---|
| Linux ARM64 | `52239658121` | `v2.4.0` etiketinde Ubuntu üzerinde cross derleme; QEMU altında Test Me v11 |
| Windows ARM64 | `52239661735` | `v2.4.0` etiketinde `windows-11-arm` üzerinde derleme; Test Me v11 |
| macOS arm64 + Intel | `52239665115` | `v2.4.0` etiketinde `macos-15` üzerinde yerel arm64 ve x86_64 derlemeleri; Rosetta smoke + Test Me v11 |

Altı CI-derlenen paketin tümü `refs/tags/v2.4.0` ve `53cc788…` commit'ine bağlı
build-time provenance taşır; yerelde derlenen Windows GNU paketi ve birleşik sürüm
dosyaları sürüm dosyası attestation'ı taşır (koşu `52242109579`, 16/16 dosya
doğrulandı). Bkz. [PROVENANCE](../docs/PROVENANCE.md).

`install.sh` Linux ARM64/macOS Intel'i; `install.ps1` Windows x64/ARM64'ü otomatik
seçer. v2.4.0 için installer smoke koşusu `52242113420`, `install.sh` betiğini Linux
x86_64/ARM64 ve `install.ps1` betiğini Windows x64/ARM64 üzerinde geçmişti; iki macOS
işi yazım sırasında hâlâ runner kuyruğundaydı. Koşu tamamlanana kadar macOS installer
smoke'unu geçmiş saymayın.

## crates.io

**`sable-cli` 2.4.0 crates.io'da yayında** (binary `sable`; yayın workflow run
`52242359100`; dry run `52242144273`). `cargo install sable-cli --version 2.4.0
--locked` crates.io'dan doğrulandı ve `sable 2.4.0 (Beta / Experimental)` kurdu
(yerel kaynak derlemesi, Windows GNU üzerinde 79,9 sn; GNU `dlltool` PATH'te
gerekti). `cargo binstall sable-cli --version 2.4.0`, release-ZIP metadata'sını
kullanarak hazır ZIP'i 2,9 sn'de derlemeden kurdu. crates.io'daki `sable` adı ilgisiz
bir oyun motoruna aittir; bu nedenle `cargo install sable` bu proje değildir.

Elle tetiklenen, opt-in workflow `.github/workflows/publish-crates.yml` paketler ve
`CARGO_REGISTRY_TOKEN` deposu sırrıyla yayınlar. Önceki koşular: `52182405473`
(v2.1.0), `52184790171` (v2.1.1), `52196655179` (v2.2.0), `52211940189` (v2.3.0).

## Sürüm kontrol listesi

1. `vX.Y.Z` etiketini atın, Windows GNU paketini yerelde derleyin ve
   `platform-build.yml` iş akışını `release_tag=vX.Y.Z` ile tetikleyin; Linux ARM64 ve
   Windows ARM64 iş akışlarını koşun, macOS native/Intel için `macos-vX.Y.Z` dalını
   itin.
2. Her binary'yi etiketteki temiz bir worktree ile yeniden paketleyin; yedi ZIP, altı
   platform manifesti, `RELEASE_MANIFEST.json`, `sbom.cdx.json` ve birleşik
   `SHA256SUMS` dosyalarını monte edin ve tüm hash'leri doğrulayın.
3. `install.sh` ve `install.ps1` betiklerini yayınlanan sürüme karşı doğrulayın; tap
   `Formula/sable.rb` checksum'larını ve winget manifest hash'lerini güncelleyin; crate'i
   `Publish sable-cli to crates.io` iş akışıyla (`dry_run=true`, sonra `false`) yayınlayın.
4. Sürüm dosyası attestation'ını sürüm etiketinde ve installer smoke iş akışını tetikleyin;
   koşu kimliklerini [STATUS](../docs/STATUS.md) ve [PROVENANCE](../docs/PROVENANCE.md)
   belgelerine kaydedin.
5. Beta / Experimental sürümünü asla denetlenmiş veya üretime hazır diye tanımlamayın.
   SSH `-R` alıcıları yalnız klasik (X25519, ML-KEM yok); age/OpenPGP köprüleri açık
   kapsamlı klasik yollardır; TPM yalnız bir parolayı mühürler.
