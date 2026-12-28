# Paketleme ve dağıtım durumu

> [English](README.md) | **Türkçe**

**v2.3.0 Beta / Experimental (Blue Beetle — Anahtar Yönetimi ve Birlikte Çalışabilirlik Sürümü)**.
Sürüm varlıkları ve checksum'lar
https://github.com/Edipcm-hash/sable/releases/tag/v2.3.0 adresindedir (16 dosya;
derleme ve doğrulama koşu kimlikleri için [STATUS](../docs/STATUS.md) belgesine bakın).

## Homebrew — canlı tap

Tap https://github.com/Edipcm-hash/homebrew-sable adresinde yayındadır
(`Formula/sable.rb`); v2.3.0 ZIP SHA-256 değerlerine sabitlenmiştir:

```sh
brew tap Edipcm-hash/sable
brew trust Edipcm-hash/sable   # Homebrew üçüncü taraf tap'lerine güvenmeyi gerektirir
brew install sable
sable --version                # sable 2.3.0 (Beta / Experimental)
```

Desteklenenler: macOS arm64 (Apple Silicon), macOS Intel ve Linux x86_64/arm64
(glibc). Tap deposu Linux ve macOS 15 Apple Silicon üzerinde `brew audit --strict
--online` + tap kurulumu + smoke çalıştırır. v2.3.0 tap CI'ı Linux (`52212988332`) ve
macOS 15 Apple Silicon (`52212988319`) üzerinde geçti; v2.2.0 `52196682359` /
`52196682406` koşularında geçmişti. Son durum:
https://github.com/Edipcm-hash/homebrew-sable/actions.

`homebrew/sable.rb.template`, canlı formülün depo içindeki referans kopyasıdır.

## winget — PR'lar açık, birleştirme bekliyor

`winget/manifests/e/Edipcm/Sable/2.3.0/`, `Edipcm.Sable` için üç dosyalı manifesti
(x64 ve ARM64 portable ZIP'leri) içerir ve yayınlanan v2.3.0 hash'leriyle eşleşir:

```sh
winget validate --manifest packaging/winget/manifests/e/Edipcm/Sable/2.3.0
# Manifest validation succeeded.
```

v2.3.0 manifesti **https://github.com/microsoft/winget-pkgs/pull/519378** olarak
açıktır. Önceki 2.1.1 manifesti (`winget/manifests/e/Edipcm/Sable/2.1.1/`)
**https://github.com/microsoft/winget-pkgs/pull/519258** olarak açıktır; CLA kabul
edildi ve doğrulama tamamlandı. Yazım sırasında iki PR da birleştirilmedi.
Birleştirildikten sonra winget `Edipcm.Sable` paketini listeleyecek.

## Linux ARM64, macOS Intel ve Windows ARM64

v2.3.0 yedi platform ZIP'inin tümünü içerir. ARM64 ve Intel artefaktları:

| Hedef | Koşu | Doğrulama |
|---|---|---|
| Linux ARM64 | `52211375568` | Ubuntu üzerinde cross derleme; QEMU altında Test Me v11 |
| Windows ARM64 | `52211375627` | `windows-11-arm` üzerinde derleme; Test Me v11 |
| macOS arm64 + Intel | `52211496221` | `macos-15` üzerinde yerel arm64 ve x86_64 derlemeleri; Rosetta smoke + Test Me v11 |

`install.sh` Linux ARM64/macOS Intel'i; `install.ps1` Windows x64/ARM64'ü otomatik
seçer. Installer smoke run `52213016460` altı işin tümünü geçti (`install.sh` Linux
x86_64/ARM64 ve macOS arm64/Intel; `install.ps1` Windows x64/ARM64). v2.2.0 değerleri
`52192744504` (Linux ARM64), `52193078207` (Windows ARM64), `52192774805` (macOS) ve
installer smoke `52196872621` idi.

## crates.io

**`sable-cli` 2.3.0 crates.io'da yayında** (binary `sable`; yayın workflow run
`52211940189`; dry run `52211589921`). `cargo install sable-cli --version 2.3.0`
crates.io'dan doğrulandı ve `sable 2.3.0 (Beta / Experimental)` kurdu (yerel kaynak
derlemesi, 1 dk 21 sn). `cargo binstall sable-cli --version 2.3.0`, release-ZIP
metadata'sını kullanarak hazır ZIP'i 3,1 sn'de derlemeden kurdu. crates.io'daki
`sable` adı ilgisiz bir oyun motoruna aittir; bu nedenle `cargo install sable` bu proje
değildir.

Elle tetiklenen, opt-in workflow `.github/workflows/publish-crates.yml` paketler ve
`CARGO_REGISTRY_TOKEN` deposu sırrıyla yayınlar. Önceki koşular: `52182405473`
(v2.1.0), `52184790171` (v2.1.1), `52196655179` (v2.2.0).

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
