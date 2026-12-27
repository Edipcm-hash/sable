# Sable v2.0.1 Beta / Experimental (Terra — ASCII Armor hotfix) — release notes

> [Türkçe](RELEASE_NOTES_v2.0.1.md) | **English**

**Date:** 27 December 2026  
**Tag:** `v2.0.1`  
**Cargo version:** `2.0.1` (package `sable-cli`, binary `sable`)  
**Status:** **Beta / Experimental — not externally tested or independently audited; do not use in production.**

**Nickname:** **Terra** (continued patch). Patch release for the v2.0 ASCII armor feature.

## 1. What changed

ASCII armor readers (`decrypt`, `verify`, `inspect`) decode into a temporary binary
container. v2.0.0 used the process TEMP directory; on systems where TEMP is unavailable
or not writable (observed in a restricted Windows environment), the read failed with
"Access is denied" even though the armor file was valid. v2.0.1 creates the temporary
decoded container in the armor input's directory first and falls back to system TEMP
only if that fails. No wire format, CLI option or JSON field changed.

The v2.0 release still publishes the same four platform packages, plus the v2.0.1
patch set below.

## 2. Verification summary

| Check | Result |
|---|---|
| Rust tests | 69 Windows / 71 Unix (unchanged; includes 2 armor unit tests) |
| Test Me v11 | 86 checks, PASS |
| ACVP / SMT / fuzz | 115 / 7 / 180 s × 7 × 3 OS (unchanged; v1.8-dep fuzz run `52090590125`) |
| SBOM | CycloneDX 1.5, root `sable-cli@2.0.1`, 131 components / 132 nodes |
| Reproducible binary (controlled local) | `15a6646d447a180ff37518dd6e051c6882f0f904b9a28c5eec1bc4c72f09d256` — **1,636,864 B** |

No independent security audit or external testing. Beta / Experimental.

## 3. Assets

- `sable-v2.0.1-windows-x86_64-gnu.zip` (primary Windows GNU package)
- `sable-v2.0.1-linux-x86_64-gnu.zip`
- `sable-v2.0.1-macos-native.zip` (Apple Silicon)
- `sable-v2.0.1-windows-x86_64-msvc.zip`
- `SHA256SUMS`, `RELEASE_MANIFEST.json`, per-platform manifests and `sbom.cdx.json`

Each ZIP contains its binary, SBOM, release manifest, README, SECURITY, licenses and
these release notes. No signature bundle; no code signing or SLSA provenance. macOS
Intel and Linux ARM binaries are not published yet.

## 4. Not changed / still open

Release label remains **Beta / Experimental**; wire v1/v2, CLI, JSON and all limits
from v2.0 are unchanged. Still no independent audit/external testing, OpenPGP/RFC 9980,
direct SSH recipient support, crates.io publication (no registry token; package
prepared as `sable-cli`), Homebrew tap/winget submission, v3 format, KMS/HSM/hardware
keys, parallel chunk streaming, or production-hardened GUI.

See [v2.0 release notes](RELEASE_NOTES_v2.0.en.md), [STATUS](../docs/STATUS.en.md),
[SSH_KEYS](../docs/SSH_KEYS.en.md) and [INSTALL](../docs/INSTALL.en.md).

## 5. Links

- [README](../README.md) · [Test snapshot v2.0.1 (EN)](../docs/assets/test-summary-v2.0.1.en.png)
- [Security policy](../SECURITY.en.md) · [Compatibility](../docs/COMPATIBILITY.en.md)
- [All release notes](README.en.md)
