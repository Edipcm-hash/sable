# Installing Sable

> [Türkçe](INSTALL.md) | **English**

**v2.6.0 Beta / Experimental.** Binaries are not code-signed yet; verify checksums and
use only for evaluation. The crate name is `sable-cli`; the installed command is
`sable`.

## One-line release installer

Linux x86_64/ARM64 / macOS Apple Silicon/Intel:

```sh
curl -fsSL https://raw.githubusercontent.com/Edipcm-hash/sable/main/install.sh | sh
```

Windows 10/11 (PowerShell):

```powershell
irm https://raw.githubusercontent.com/Edipcm-hash/sable/main/install.ps1 | iex
```

The scripts resolve the latest GitHub release, choose the platform asset, download
`SHA256SUMS`, verify the ZIP hash, and install `sable` to `~/.local/bin` (Linux/macOS)
or `%LOCALAPPDATA%\Programs\Sable\bin` (Windows; added to user PATH). Override with
`SABLE_INSTALL_DIR` / `-InstallDir`, `SABLE_VERSION` / `-Version`, or
`SABLE_REPO` / `-Repo`. Windows accepts `-Variant gnu` as well as the default `msvc`;
ARM64 is MSVC-only and `install.ps1` auto-detects it (`-Architecture auto|x64|arm64`).
The macOS binary is not notarised; Gatekeeper may require an explicit allow. The
installer verifies the download hash only, not a publisher signature.

## GitHub release assets

Every release attaches:

| Asset | Platform |
|---|---|
| `sable-vX.Y.Z-linux-x86_64-gnu.zip` | Linux x86_64, GNU libc |
| `sable-vX.Y.Z-linux-aarch64-gnu.zip` | Linux ARM64 (aarch64), GNU libc (v2.1.0+) |
| `sable-vX.Y.Z-macos-x86_64.zip` | macOS Intel (x86_64), v2.1.0+ |
| `sable-vX.Y.Z-macos-native.zip` | macOS Apple Silicon native runner build (separate Intel ZIP exists) |
| `sable-vX.Y.Z-windows-x86_64-msvc.zip` | Windows x86_64 MSVC |
| `sable-vX.Y.Z-windows-x86_64-gnu.zip` | Windows x86_64 GNU (controlled reproducible package) |
| `sable-vX.Y.Z-windows-aarch64-msvc.zip` | Windows ARM64 MSVC (v2.1.1+) |
| `SHA256SUMS`, manifests, `sbom.cdx.json` | Integrity metadata |

Browse: [GitHub Releases](https://github.com/Edipcm-hash/sable/releases).

## Cargo (no git clone)

```sh
cargo install --git https://github.com/Edipcm-hash/sable --locked --bin sable
```

This builds from the repository and installs the `sable` binary. Requires a Rust
toolchain compatible with the crate's `rust-version` (currently 1.91 or newer).

**crates.io:** **`sable-cli` 2.6.0 is published** and installs the `sable` binary.
The crates.io name `sable` is owned by an unrelated game engine, so `cargo install
sable` is not this project. Verified from crates.io:

```sh
cargo install sable-cli --version 2.6.0
cargo install sable-cli            # latest published
cargo binstall sable-cli           # if cargo-binstall is installed
```

The Homebrew tap is live at https://github.com/Edipcm-hash/homebrew-sable. Winget
manifests are open as
[microsoft/winget-pkgs#519258](https://github.com/microsoft/winget-pkgs/pull/519258)
(2.1.1; validation complete) and
[microsoft/winget-pkgs#519378](https://github.com/microsoft/winget-pkgs/pull/519378)
(2.3.0) and
[microsoft/winget-pkgs#519512](https://github.com/microsoft/winget-pkgs/pull/519512)
(2.4.0; validation complete) and
[microsoft/winget-pkgs#519604](https://github.com/microsoft/winget-pkgs/pull/519604)
(2.5.0; validation complete) and 2.6.0 is open as
[microsoft/winget-pkgs#519774](https://github.com/microsoft/winget-pkgs/pull/519774)
(checks 01–07 pass, 08–10 pending); none is merged yet. Status: [STATUS](STATUS.en.md).

## From source / other platforms

```sh
git clone https://github.com/Edipcm-hash/sable
cd sable
cargo build --release --locked
./target/release/sable --version
```

Windows GNU builds need a compatible `dlltool`; see the build notes in
[RELEASE_PROCESS](RELEASE_PROCESS.en.md) and `scripts/build.ps1`.

## Verify and uninstall

```sh
sable --version        # sable 2.6.0 (Beta / Experimental)
sable doctor
sha256sum sable-v2.6.0-linux-x86_64-gnu.zip   # compare with release SHA256SUMS
```

Uninstall: delete the installed `sable`/`sable.exe` and remove the install directory
from PATH. Identity files (`.sdrk`, `.sdrpub`, `.sigpub`) are user-created and are not
removed by the installer.
