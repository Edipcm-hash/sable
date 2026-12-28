# Packaging and distribution status

**v2.3.0 Beta / Experimental (Blue Beetle — Key Management & Interoperability Release)**.
Release assets and checksums live at https://github.com/Edipcm-hash/sable/releases/tag/v2.3.0.
This page is updated with the final build, tap, crates.io, installer and attestation
run IDs after the release is published.

## Homebrew — live tap

The tap is published at https://github.com/Edipcm-hash/homebrew-sable
(`Formula/sable.rb`). At release preparation time it pins the v2.2.0 ZIP SHA-256
values; the v2.3.0 formula and tap validation follow the release:

```sh
brew tap Edipcm-hash/sable
brew trust Edipcm-hash/sable   # Homebrew requires trusting third-party taps
brew install sable
sable --version                # sable 2.3.0 (Beta / Experimental) after the update
```

Supported: macOS arm64 (Apple Silicon), macOS Intel, and Linux x86_64/arm64 (glibc).
The tap repository runs `brew audit --strict --online` + tap install + smoke on Linux
and macOS 15 Apple Silicon. v2.2.0's tap runs passed (`52196682359`, `52196682406`);
the v2.3.0 runs are recorded in [STATUS](../docs/STATUS.en.md).

`homebrew/sable.rb.template` is kept as the in-repo reference copy of the live formula.

## winget — PR open, waiting for merge

`winget/manifests/e/Edipcm/Sable/2.1.1/` contains the three-file manifest for
`Edipcm.Sable` (x64 and ARM64 portable ZIPs). It was checked locally with:

```sh
winget validate --manifest packaging/winget/manifests/e/Edipcm/Sable/2.1.1
# Manifest validation succeeded.
```

The manifest is open as **https://github.com/microsoft/winget-pkgs/pull/519258**.
Validation is complete and the CLA is accepted; the PR is open and awaiting merge.
After merge, winget will list `Edipcm.Sable`. A 2.3.0 manifest
(`winget/manifests/e/Edipcm/Sable/2.3.0/`) is prepared after the v2.3.0 ZIPs and
hashes are final and follows once the earlier PR is merged (or as a separate PR if
the queue allows).

## Linux ARM64, macOS Intel and Windows ARM64

v2.2.0 included `sable-v2.2.0-linux-aarch64-gnu.zip` (cross-built on Ubuntu with
`gcc-aarch64-linux-gnu`, Test Me v11 under QEMU, run `52192744504`),
`sable-v2.2.0-macos-x86_64.zip` (built on `macos-15`, Rosetta smoke + Test Me v11)
and `sable-v2.2.0-windows-aarch64-msvc.zip` (built on `windows-11-arm`, run
`52193078207`). v2.3.0 repeats the same matrix; the v2.3.0 runs are recorded in
[STATUS](../docs/STATUS.en.md). `install.sh` selects Linux ARM64/macOS Intel;
`install.ps1` auto-selects Windows x64/ARM64. Installer smoke for v2.2.0
(`52196872621`) passed all six jobs; v2.3.0 smoke runs after publication.

## crates.io

**`sable-cli` 2.2.0 is the latest published crate at release preparation time**
(binary `sable`; created 27 December 2026 UTC). `cargo install sable-cli --version
2.2.0` was verified from crates.io and installed `sable 2.2.0 (Beta / Experimental)`.
`cargo binstall sable-cli --version 2.2.0` used the release-ZIP metadata and installed
the binary in 3.1 s without compiling. v2.3.0 is published with the same manual
workflow after the GitHub release; `cargo install` and `cargo binstall` are verified
from crates.io and recorded in [STATUS](../docs/STATUS.en.md). The crates.io name
`sable` is owned by an unrelated game engine, so `cargo install sable` is not this
project.

The manual, opt-in workflow `.github/workflows/publish-crates.yml` packages and
publishes with the `CARGO_REGISTRY_TOKEN` repository secret. The first real run
failed before upload because the crates.io account e-mail was unverified; after
verification, run `52182405473` published v2.1.0, run `52184790171` published
v2.1.1, and run `52196655179` published v2.2.0.

## Release checklist

1. Tag `vX.Y.Z`, build local Windows GNU and dispatch `platform-build.yml` with
   `release_tag=vX.Y.Z`; run Linux ARM64 and Windows ARM64 workflows and push the
   `macos-vX.Y.Z` branch for macOS native/Intel.
2. Attach seven ZIPs, six per-platform manifests, `RELEASE_MANIFEST.json`,
   `sbom.cdx.json` and combined `SHA256SUMS`; verify all hashes.
3. Verify `install.sh` and `install.ps1` against the published release; update the tap
   `Formula/sable.rb` checksums and winget manifest hashes; publish the crate with the
   `Publish sable-cli to crates.io` workflow (`dry_run=true`, then `false`).
4. Dispatch the release-file attestation and installer smoke workflows; record the run
   IDs in [STATUS](../docs/STATUS.en.md) and [PROVENANCE](../docs/PROVENANCE.en.md).
5. Never describe Beta / Experimental as audited or production-ready. SSH `-R`
   recipients are classical-only (X25519, no ML-KEM); age/OpenPGP bridges are classical
   with explicit scope; TPM seals a passphrase only.
