# Sable v2.1.1 Beta / Experimental (Bumblebee — Windows ARM64 & dependency refresh) — release notes

> [Türkçe](RELEASE_NOTES_v2.1.1.md) | **English**

**Date:** 28 December 2026  
**Tag:** `v2.1.1`  
**Cargo version:** `2.1.1` (package `sable-cli`, binary `sable`)  
**Status:** **Beta / Experimental — not externally tested or independently audited; do not use in production.**

**Nickname:** **Bumblebee** (patch release).

## 1. Summary

v2.1.1 is a patch release over v2.1.0 with no wire-format or CLI-option change:

- **Windows ARM64:** native `aarch64-pc-windows-msvc` package (`windows-11-arm` build, Test Me v11) and automatic
  architecture selection in `install.ps1`.
- **Dependency refresh:** `field-offset 0.3.7` became yanked on crates.io; locked dependency
  is now `field-offset 0.3.8` (via `windows-acl`). `cargo-deny` passes again.
- **cargo-binstall:** package metadata now points at the GitHub release ZIPs per target;
  `cargo binstall sable-cli` can install the prebuilt binary instead of falling back to source.
- **Verification:** Homebrew tap install on macOS 15 Apple Silicon passed; `install.sh` smoke
  covers Linux x86_64 + ARM64 and macOS Apple Silicon; `install.ps1` covers Windows x64 + ARM64.

## 2. Verification summary

| Check | Result |
|---|---|
| Rust tests | 71 Windows / 73 Unix (unchanged) |
| Test Me v11 | 86 checks, PASS |
| SBOM | CycloneDX 1.5, root `sable-cli@2.1.1`, 142 components / 143 nodes |
| Reproducible binary (controlled local) | `9e36cce368d304cc96b91d48d399385b75841e01b72e64037e815727732951de` — **1,922,560 B** |
| Windows ARM64 build | run `52184331351` — success (`windows-11-arm`, Test Me v11) |
| Platform builds (Linux x86_64, Windows MSVC, macOS) | run `52184264537` — success; Linux ARM64 `52184299153`; macOS arm64 + Intel `52184345322` |
| Homebrew v2.1.1 tap | Linux run `52185375955` + macOS 15 Apple Silicon run `52185375921` — success (`brew audit`/install/smoke) |
| Installer smoke | run `52184264942` — all six jobs passed: Linux x86_64/ARM64, macOS arm64/Intel, Windows x64/ARM64 |
| cargo-binstall | `cargo binstall sable-cli --version 2.1.1` fetched the GitHub release ZIP using the new metadata and installed `sable 2.1.1` in 3.1 s (no source compile) |

No independent security audit or external testing; SSH `-R` recipients remain
classical-only (X25519, no ML-KEM, no forward secrecy).

## 3. Assets

- `sable-v2.1.1-windows-x86_64-gnu.zip`
- `sable-v2.1.1-linux-x86_64-gnu.zip`
- `sable-v2.1.1-linux-aarch64-gnu.zip`
- `sable-v2.1.1-macos-native.zip` (Apple Silicon)
- `sable-v2.1.1-macos-x86_64.zip` (Intel)
- `sable-v2.1.1-windows-x86_64-msvc.zip`
- `sable-v2.1.1-windows-aarch64-msvc.zip` (new)
- `SHA256SUMS`, `RELEASE_MANIFEST.json`, per-platform manifests and `sbom.cdx.json`

crates.io: `sable-cli` 2.1.1. Homebrew tap is updated to 2.1.1; winget manifests for
2.1.1 are open as microsoft/winget-pkgs#519258 and await the contributor CLA.

**Provenance:** GitHub/Sigstore SLSA v1 artifact attestation for all 16 v2.1.1 release
files (run `52189017031`); `gh attestation verify <file> --repo Edipcm-hash/sable`
passed. This is a release-file attestation, not code signing/notarization or a
build-time/reproducibility proof — see [PROVENANCE](../docs/PROVENANCE.en.md).

## 4. Limits / not delivered

Independent audit/external testing, OpenPGP/RFC 9980, v3 format (metadata privacy,
forward secrecy, anti-replay, key commitment), KMS/HSM/TPM integration, key
rotation/escrow, parallel chunk streaming, production GUI and code signing/SLSA remain
out of this patch. The release stays Beta / Experimental.

## 5. Credits and links

Team Lead: Edipcm. Community support and feedback: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. See [CREDITS](../CREDITS.en.md).

- [README](../README.md) · [Test snapshot v2.1.0 (EN)](../docs/assets/test-summary-v2.1.1.en.png)
- [Status](../docs/STATUS.en.md) · [Security](../SECURITY.en.md)
- [v2.1.0 release notes](RELEASE_NOTES_v2.1.en.md) · [All release notes](README.en.md)
