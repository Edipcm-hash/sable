# Sable kurulumu

> **Türkçe** | [English](INSTALL.en.md)

**v2.1 Beta / Experimental.** Binary'ler henüz kod imzalı değil; checksum doğrulayın ve
yalnız değerlendirme için kullanın. Crate adı `sable-cli`; kurulan komut `sable`.

## Tek satırlık sürüm kurucusu

Linux x86_64/ARM64 / macOS Apple Silicon:

```sh
curl -fsSL https://raw.githubusercontent.com/Edipcm-hash/sable/main/install.sh | sh
```

Windows 10/11 (PowerShell):

```powershell
irm https://raw.githubusercontent.com/Edipcm-hash/sable/main/install.ps1 | iex
```

Betikler en son GitHub sürümünü bulur, platform varlığını seçer, `SHA256SUMS` indirir,
ZIP hash'ini doğrular ve `sable`'ı `~/.local/bin` (Linux/macOS) veya
`%LOCALAPPDATA%\Programs\Sable\bin` (Windows; kullanıcı PATH'ine eklenir) altına kurar.
`SABLE_INSTALL_DIR` / `-InstallDir`, `SABLE_VERSION` / `-Version` veya
`SABLE_REPO` / `-Repo` ile değiştirilebilir. Windows'ta varsayılan `msvc` yanında
`-Variant gnu` kabul edilir. macOS binary'si noter onaylı değildir; Gatekeeper açık izin
isteyebilir. Kurucu yalnız indirme hash'ini doğrular, yayıncı imzasını değil.

## GitHub sürüm varlıkları

Her sürüme eklenir:

| Varlık | Platform |
|---|---|
| `sable-vX.Y.Z-linux-x86_64-gnu.zip` | Linux x86_64, GNU libc |
| `sable-vX.Y.Z-linux-aarch64-gnu.zip` | Linux ARM64 (aarch64), GNU libc (v2.1.0+) |
| `sable-vX.Y.Z-macos-x86_64.zip` | macOS Intel (x86_64), v2.1.0+ |
| `sable-vX.Y.Z-macos-native.zip` | macOS Apple Silicon native runner derlemesi (universal değil; Intel binary henüz yok) |
| `sable-vX.Y.Z-windows-x86_64-msvc.zip` | Windows x86_64 MSVC |
| `sable-vX.Y.Z-windows-x86_64-gnu.zip` | Windows x86_64 GNU (kontrollü tekrarlanabilir paket) |
| `SHA256SUMS`, manifestler, `sbom.cdx.json` | Bütünlük üst verisi |

Gözat: [GitHub Releases](https://github.com/Edipcm-hash/sable/releases).

## Cargo (git clone yok)

```sh
cargo install --git https://github.com/Edipcm-hash/sable --locked --bin sable
```

Depodan derler ve `sable` binary'sini kurar. Crate'in `rust-version` değeriyle uyumlu
bir Rust araç zinciri gerekir (şu an 1.87 veya yenisi).

**crates.io:** paket `sable-cli` olarak hazırlanmıştır. crates.io'daki `sable` adı
ilgisiz bir oyun motoruna aittir; bu proje `cargo install sable` yayınlayamaz. Bakımcı
crates.io token'ıyla yayınladıktan sonra:

```sh
cargo install sable-cli
cargo binstall sable-cli   # cargo-binstall kuruluysa
```

Yayın durumu [STATUS](STATUS.md) belgesinde izlenir. Homebrew ve winget manifestleri
`packaging/` altında şablon olarak hazırdır; henüz bir tap veya `microsoft/winget-pkgs`
deposuna gönderilmedi.

## Kaynaktan / diğer platformlar

```sh
git clone https://github.com/Edipcm-hash/sable
cd sable
cargo build --release --locked
./target/release/sable --version
```

Windows GNU derlemeleri uyumlu bir `dlltool` ister; bkz.
[RELEASE_PROCESS](RELEASE_PROCESS.md) ve `scripts/build.ps1`.

## Doğrula ve kaldır

```sh
sable --version        # sable 2.1.0 (Beta / Experimental)
sable doctor
sha256sum sable-v2.1.0-linux-x86_64-gnu.zip   # sürüm SHA256SUMS ile karşılaştırın
```

Kaldırma: kurulan `sable`/`sable.exe` dosyasını silin ve kurulum dizinini PATH'ten
çıkarın. Kimlik dosyaları (`.sdrk`, `.sdrpub`, `.sigpub`) kullanıcı tarafından
oluşturulur; kurucu bunları silmez.
