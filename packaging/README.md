# Packaging and distribution status

**v2.1.1 Beta / Experimental (Bumblebee — SSH Classical Recipient Release)**.
Release assets and checksums live at https://github.com/Edipcm-hash/sable/releases/tag/v2.1.1.

## Homebrew — live tap

The tap is published at https://github.com/Edipcm-hash/homebrew-sable
(`Formula/sable.rb`), pinned to the v2.1.1 ZIP SHA-256 values:

```sh
brew tap Edipcm-hash/sable
brew trust Edipcm-hash/sable   # Homebrew requires trusting third-party taps
brew install sable
sable --version                # sable 2.1.1 (Beta / Experimental)
```

Supported: macOS arm64 (Apple Silicon) and Linux x86_64/arm64 (glibc).
`macos-13`/`macos-14` GitHub runners were unavailable or queued out, so macOS Intel is
not covered. The tap repository has a Linux CI workflow that runs
`brew audit --strict --online`, installs from the tap and smoke-tests
  `sable --version` (run `52120932699` passed with macOS Intel/Linux ARM64 in the formula; check the latest at
https://github.com/Edipcm-hash/homebrew-sable/actions.

`homebrew/sable.rb.template` is kept as the in-repo reference copy of the live formula.

## winget — manifests validated, not submitted

`winget/manifests/e/Edipcm/Sable/2.1.1/` contains the three-file manifest for
`Edipcm.Sable` (x64 portable from the Windows MSVC ZIP). It was checked locally with:

```sh
winget validate --manifest packaging/winget/manifests/e/Edipcm/Sable/2.1.1
# Manifest validation succeeded.
```

No PR has been opened to `microsoft/winget-pkgs`. To submit, copy the `manifests/`
tree into a fork and open a PR; install-test first with
`winget install --manifest packaging/winget/manifests/e/Edipcm/Sable/2.1.1`.
No Windows ARM64 binary is published, so only the x64 installer entry exists.

## Linux ARM64 and macOS Intel

v2.1.1 includes `sable-v2.1.1-linux-aarch64-gnu.zip`, cross-built on Ubuntu with
`gcc-aarch64-linux-gnu`; GitHub Actions run `52118810566` passed Test Me v11 under
QEMU. It also includes `sable-v2.1.1-macos-x86_64.zip`, cross-built on `macos-15`
with run `52119437025` (Rosetta smoke + Test Me v11). `install.sh` selects them on
`Linux:aarch64` and `Darwin:x86_64`; both were added to the v2.1.1 release after its
initial assets. Windows ARM64 remains unpublished.

## crates.io

**`sable-cli` 2.1.1 is published on crates.io** (binary `sable`; created 27 December
2026 UTC). `cargo install sable-cli --version 2.1.1` was verified from crates.io and
installed `sable 2.1.1 (Beta / Experimental)`; `cargo binstall sable-cli` was not
separately exercised. The crates.io name `sable` is owned by an unrelated game
engine, so `cargo install sable` is not this project.

The manual, opt-in workflow `.github/workflows/publish-crates.yml` packages and
publishes with the `CARGO_REGISTRY_TOKEN` repository secret. The first real run
failed before upload because the crates.io account e-mail was unverified; after
verification, run `52182405473` published v2.1.1.

## Release checklist

1. Tag `vX.Y.Z`, build local Windows GNU and dispatch `platform-build.yml` with
   `release_tag=vX.Y.Z`; build macOS on `macos-15` and Linux ARM64 with its workflow.
2. Attach ZIPs, manifests, `sbom.cdx.json` and combined `SHA256SUMS`; verify all hashes.
3. Verify `install.sh` and `install.ps1` against the published release; update the tap
   `Formula/sable.rb` checksums and winget manifest hashes; publish the crate with the
   `Publish sable-cli to crates.io` workflow (`dry_run=true`, then `false`).
4. Never describe Beta / Experimental as audited or production-ready. SSH `-R`
   recipients are classical-only (X25519, no ML-KEM).
