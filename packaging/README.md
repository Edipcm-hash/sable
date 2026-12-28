# Packaging and distribution status

> **English** | [Türkçe](README.tr.md)

**v2.3.0 Beta / Experimental (Blue Beetle — Key Management & Interoperability Release)**.
Release assets and checksums live at https://github.com/Edipcm-hash/sable/releases/tag/v2.3.0
(16 files; see [STATUS](../docs/STATUS.en.md) for build and verification run IDs).

## Homebrew — live tap

The tap is published at https://github.com/Edipcm-hash/homebrew-sable
(`Formula/sable.rb`), pinned to the v2.3.0 ZIP SHA-256 values:

```sh
brew tap Edipcm-hash/sable
brew trust Edipcm-hash/sable   # Homebrew requires trusting third-party taps
brew install sable
sable --version                # sable 2.3.0 (Beta / Experimental)
```

Supported: macOS arm64 (Apple Silicon), macOS Intel, and Linux x86_64/arm64 (glibc).
The tap repository runs `brew audit --strict --online` + tap install + smoke on Linux
and macOS 15 Apple Silicon. v2.3.0 tap CI passed on Linux (run `52212988332`) and
macOS 15 Apple Silicon (run `52212988319`); v2.2.0 passed in `52196682359` /
`52196682406`. Check the latest at https://github.com/Edipcm-hash/homebrew-sable/actions.

`homebrew/sable.rb.template` is kept as the in-repo reference copy of the live formula.

## winget — PRs open, awaiting merge

`winget/manifests/e/Edipcm/Sable/2.3.0/` contains the three-file manifest for
`Edipcm.Sable` (x64 and ARM64 portable ZIPs), matching the published v2.3.0 hashes:

```sh
winget validate --manifest packaging/winget/manifests/e/Edipcm/Sable/2.3.0
# Manifest validation succeeded.
```

The v2.3.0 manifest is open as
**https://github.com/microsoft/winget-pkgs/pull/519378**. The earlier 2.1.1 manifest
(`winget/manifests/e/Edipcm/Sable/2.1.1/`) is open as
**https://github.com/microsoft/winget-pkgs/pull/519258**; its CLA was accepted and
validation completed. Neither PR was merged at the time of writing. Once merged,
winget will list `Edipcm.Sable`.

## Linux ARM64, macOS Intel and Windows ARM64

v2.3.0 includes all seven platform ZIPs. ARM64 and Intel artifacts:

| Target | Run | Verification |
|---|---|---|
| Linux ARM64 | `52211375568` | Cross-built on Ubuntu; Test Me v11 under QEMU |
| Windows ARM64 | `52211375627` | Built on `windows-11-arm`; Test Me v11 |
| macOS arm64 + Intel | `52211496221` | Native arm64 and x86_64 builds on `macos-15`; Rosetta smoke + Test Me v11 |

`install.sh` selects Linux ARM64/macOS Intel; `install.ps1` auto-selects Windows
x64/ARM64. Installer smoke run `52213016460` passed all six jobs (`install.sh` on
Linux x86_64/ARM64 and macOS arm64/Intel; `install.ps1` on Windows x64/ARM64).
The v2.2.0 values were `52192744504` (Linux ARM64), `52193078207` (Windows ARM64),
`52192774805` (macOS) and installer smoke `52196872621`.

## crates.io

**`sable-cli` 2.3.0 is published on crates.io** (binary `sable`; publish workflow run
`52211940189`; dry run `52211589921`). `cargo install sable-cli --version 2.3.0` was
verified from crates.io and installed `sable 2.3.0 (Beta / Experimental)` (local source
build, 1m 21s). `cargo binstall sable-cli --version 2.3.0` used the release-ZIP
metadata and installed the prebuilt ZIP in 3.1 s without compiling. The crates.io name
`sable` is owned by an unrelated game engine, so `cargo install sable` is not this
project.

The manual, opt-in workflow `.github/workflows/publish-crates.yml` packages and
publishes with the `CARGO_REGISTRY_TOKEN` repository secret. Earlier runs:
`52182405473` (v2.1.0), `52184790171` (v2.1.1), `52196655179` (v2.2.0).

## Release checklist

1. Tag `vX.Y.Z`, build local Windows GNU and dispatch `platform-build.yml` with
   `release_tag=vX.Y.Z`; run Linux ARM64 and Windows ARM64 workflows and push the
   `macos-vX.Y.Z` branch for macOS native/Intel.
2. Repackage each binary at the tag using a clean tag worktree, assemble seven ZIPs,
   six per-platform manifests, `RELEASE_MANIFEST.json`, `sbom.cdx.json` and combined
   `SHA256SUMS`, and verify all hashes.
3. Verify `install.sh` and `install.ps1` against the published release; update the tap
   `Formula/sable.rb` checksums and winget manifest hashes; publish the crate with the
   `Publish sable-cli to crates.io` workflow (`dry_run=true`, then `false`).
4. Dispatch the release-file attestation at the release tag and the installer smoke
   workflow; record the run IDs in [STATUS](../docs/STATUS.en.md) and
   [PROVENANCE](../docs/PROVENANCE.en.md).
5. Never describe Beta / Experimental as audited or production-ready. SSH `-R`
   recipients are classical-only (X25519, no ML-KEM); age/OpenPGP bridges are classical
   with explicit scope; TPM seals a passphrase only.
