# Packaging and distribution status

> **English** | [Türkçe](README.tr.md)

**v2.4.0 Beta / Experimental (Jericho — OpenPGP Signing & Provenance Release)**.
Release assets and checksums live at https://github.com/Edipcm-hash/sable/releases/tag/v2.4.0
(16 files; see [STATUS](../docs/STATUS.en.md) for build and verification run IDs).

## Homebrew — live tap

The tap is published at https://github.com/Edipcm-hash/homebrew-sable
(`Formula/sable.rb`), pinned to the v2.4.0 ZIP SHA-256 values:

```sh
brew tap Edipcm-hash/sable
brew trust Edipcm-hash/sable   # Homebrew requires trusting third-party taps
brew install sable
sable --version                # sable 2.4.0 (Beta / Experimental)
```

Supported: macOS arm64 (Apple Silicon), macOS Intel, and Linux x86_64/arm64 (glibc).
The tap repository runs `brew audit --strict --online` + tap install + smoke on Linux
and macOS 15 Apple Silicon. For v2.4.0 the Linux validation passed in run
`52242200522`; the macOS 15 Apple Silicon validation was dispatched as run
`52242200459` and was still queued for a runner at the time of writing. Check the
latest at https://github.com/Edipcm-hash/homebrew-sable/actions.

`homebrew/sable.rb.template` is kept as the in-repo reference copy of the live formula.

## winget — PRs open, awaiting merge

`winget/manifests/e/Edipcm/Sable/2.4.0/` contains the three-file manifest for
`Edipcm.Sable` (x64 and ARM64 portable ZIPs), matching the published v2.4.0 hashes:

```sh
winget validate --manifest packaging/winget/manifests/e/Edipcm/Sable/2.4.0
# Manifest validation succeeded.
```

The v2.4.0 manifest is open as
**https://github.com/microsoft/winget-pkgs/pull/519512**. At the time of writing,
Pull Request Validation, Manifest Validation, URLs Validation, URL Domain Validation
and Manifest Policy Validation had passed; Installers Scan, Installation Validation,
Installer Metadata Validation, Catalog Content Verification and Validation Completed
were still pending. The earlier 2.3.0 manifest
(`winget/manifests/e/Edipcm/Sable/2.3.0/`) is open as
**https://github.com/microsoft/winget-pkgs/pull/519378** and the 2.1.1 manifest
(`winget/manifests/e/Edipcm/Sable/2.1.1/`) as
**https://github.com/microsoft/winget-pkgs/pull/519258**; none was merged at the time
of writing. Once merged, winget will list `Edipcm.Sable`.

## Linux ARM64, macOS Intel and Windows ARM64

v2.4.0 includes all seven platform ZIPs. ARM64 and Intel artifacts:

| Target | Run | Verification |
|---|---|---|
| Linux ARM64 | `52239658121` | Cross-built on Ubuntu at the `v2.4.0` tag; Test Me v11 under QEMU |
| Windows ARM64 | `52239661735` | Built on `windows-11-arm` at the `v2.4.0` tag; Test Me v11 |
| macOS arm64 + Intel | `52239665115` | Native arm64 and x86_64 builds on `macos-15` at the `v2.4.0` tag; Rosetta smoke + Test Me v11 |

All six CI-built packages carry build-time provenance bound to
`refs/tags/v2.4.0` and commit `53cc788…`; the locally built Windows GNU package and the
combined release files carry release-file attestations (run `52242109579`, 16/16 files
verified). See [PROVENANCE](../docs/PROVENANCE.en.md).

`install.sh` selects Linux ARM64/macOS Intel; `install.ps1` auto-selects Windows
x64/ARM64. For v2.4.0 the installer smoke run `52242113420` had passed `install.sh` on
Linux x86_64/ARM64 and `install.ps1` on Windows x64/ARM64; the two macOS jobs were
still queued for runners at the time of writing. Do not treat the macOS installer
smoke as passed until the run completes.

## crates.io

**`sable-cli` 2.4.0 is published on crates.io** (binary `sable`; publish workflow run
`52242359100`; dry run `52242144273`). `cargo install sable-cli --version 2.4.0
--locked` was verified from crates.io and installed `sable 2.4.0 (Beta / Experimental)`
(local source build, 79.9 s on Windows GNU; it needed the GNU `dlltool` on PATH).
`cargo binstall sable-cli --version 2.4.0` used the release-ZIP metadata and installed
the prebuilt ZIP in 2.9 s without compiling. The crates.io name `sable` is owned by an
unrelated game engine, so `cargo install sable` is not this project.

The manual, opt-in workflow `.github/workflows/publish-crates.yml` packages and
publishes with the `CARGO_REGISTRY_TOKEN` repository secret. Earlier runs:
`52182405473` (v2.1.0), `52184790171` (v2.1.1), `52196655179` (v2.2.0),
`52211940189` (v2.3.0).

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
