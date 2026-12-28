# Sable v2.0 Beta / Experimental (Terra — Distribution & ASCII Armor Release) — release notes

> [Türkçe](RELEASE_NOTES_v2.0.md) | **English**

**Date:** 27 December 2026  
**Tag:** `v2.0.0`  
**Cargo version:** `2.0.0` (package `sable-cli`, binary `sable`)  
**Status:** **Beta / Experimental — not externally tested or independently audited; do not use in production.**

**Nickname:** **Terra** (Teen Titans) — **Distribution & ASCII Armor Release**. Fan-chosen
name; no affiliation with or endorsement by DC Comics or Warner Bros. Discovery is implied.

## 1. Summary

v2.0 opens Sable up: a user-focused README, ASCII armor, one-line release installers
and a prepared crates.io package. It also retires the **Format-Frozen, Unaudited**
label in favour of **Beta / Experimental**, so the container can still learn from
external feedback before an audit. Wire v1/v2 containers produced by v1.9 remain
readable; no wire or JSON field change was made in this release. The binary is
`Beta / Experimental`.

## 2. What changed since v1.9

- **Label policy.** Current docs and the binary now say **Beta / Experimental** instead
  of Format-Frozen, Unaudited. v1.0–v1.9 release notes keep their historical label.
  Formats may change in v2.x; v1/v2 containers remain readable here.
- **User-focused README.** The top now answers "what is Sable, what problem does it
  solve, how do I install/use it in 30 seconds?" and shows a 15-second terminal demo.
  Test/ACVP/release-history material moved to [STATUS](../docs/STATUS.en.md),
  [TEST_ME](../docs/TEST_ME.en.md) and [BENCHMARK](../docs/BENCHMARK.en.md).
- **ASCII armor.** `sable encrypt --armor` writes a PEM-like
  `-----BEGIN SABLE MESSAGE-----` / `-----END SABLE MESSAGE-----` block (base64, 64
  columns). `decrypt`, `verify` and `inspect` auto-detect armor. This is an envelope,
  not a new cipher; the armored payload is the same authenticated container.
- **Distribution.**
  - Added `install.sh` and `install.ps1` (one-line installers that resolve the latest
    GitHub release, verify `SHA256SUMS`, and install `sable`).
  - Removed `publish = false`; renamed the package to **`sable-cli`** because the
    crates.io name `sable` is owned by an unrelated game engine. `[[bin]] name =
    "sable"` is unchanged. crates.io publication is prepared but **not completed**:
    no registry token is available in this environment. `cargo install --git ... --bin
    sable` works now; `cargo install sable-cli` / `cargo binstall sable-cli` become
    available after the maintainer publishes.
  - Homebrew and winget manifests are templates under `packaging/`; no tap or
    `microsoft/winget-pkgs` submission has been made.
- **Focus.** Sable Lab (SL-128) is not in this repository and is not linked into Sable.
  The README and test summary no longer show Lab tests; only standard X25519,
  ML-KEM-768, AES-256-GCM, Argon2id, Ed25519 and ML-DSA-65 primitives are used.
- **Differentiation and community.** Added [WHY_SABLE](../docs/WHY_SABLE.en.md),
  [STORY](../docs/STORY.en.md), [INSTALL](../docs/INSTALL.en.md),
  [SSH_KEYS](../docs/SSH_KEYS.en.md), the demo GIF/cast and a visible contributors
  thank-you list on the README.
- **SSH keys — not delivered.** `-R ~/.ssh/id_ed25519.pub` is deliberately not
  implemented: an Ed25519 SSH public key can be converted to X25519 (classical only)
  but has no ML-KEM secret half. The honest options are documented; we do not call
  such a path post-quantum.

## 3. Verification summary

| Check | Result |
|---|---|
| Rust tests | **69 Windows / 71 Unix** (adds 2 armor unit tests) |
| Test Me v11 | **86 checks**, PASS |
| ACVP vectors | 115 |
| SMT framing checks | 7 |
| Fuzz | 180 s/target × 7 targets × 3 OS run `52090590125` passed (v1.8 deps) |
| SBOM | CycloneDX 1.5, root `sable-cli@2.0.0`, 131 components / 132 nodes |
| Reproducible binary (controlled local) | `55af2ed309585aa5c864cfed02d0a9911115224dd43726c46ae8e1e786127e27` — **1,636,352 B** |

The release has **no** independent security audit, external testing or certification.
Tests, KATs, armor unit tests, ACVP vectors, SMT checks and fuzz runs are engineering
checks, not a security proof.

## 4. Assets

- `sable-v2.0.0-windows-x86_64-gnu.zip` (primary Windows GNU package)
- `sable-v2.0.0-linux-x86_64-gnu.zip`
- `sable-v2.0.0-macos-native.zip` (Apple Silicon)
- `sable-v2.0.0-windows-x86_64-msvc.zip`
- `SHA256SUMS`, `RELEASE_MANIFEST.json`, per-platform manifests and `sbom.cdx.json`

Each ZIP contains its binary, SBOM, release manifest, README, SECURITY, licenses and
these release notes. Linux/macOS builds are CI artifacts; the Windows GNU package is
produced in the controlled local environment and is the binary covered by the
reproducible hash above.

Signing status: v1.2 release artifacts were SSH-signed; v2.0 assets do **not** include
a signature bundle. There is no code signing or SLSA provenance.

## 5. Not delivered / limits

- No independent security audit or external testing.
- No crates.io publication yet (name collision resolved via `sable-cli`; token is
  required from the maintainer). No Homebrew tap or winget PR yet.
- No SSH recipient support (`-R`); see [SSH_KEYS](../docs/SSH_KEYS.en.md).
- No OpenPGP/RFC 9980 support; age 1.4 has only the assisted conversion helper.
- No v3 format, metadata privacy, key commitment, forward secrecy or anti-replay.
- No KMS/HSM/TPM, hardware key, smart card, Windows Hello/passkey or keychain
  integration. The GUI remains an unaudited Tkinter prototype.
- No parallel chunk streaming; Windows cold-cache and 10 GiB cold-cache were not run.
- No official full ACVP/FIPS validation, SLSA provenance, code signing or independent
  rebuild. jfcrypt was not measured; pqfe was measured only as a passphrase container.

## 6. Credits

Team Lead: Edipcm. Community support and feedback: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. Acknowledgements are in [CREDITS.en.md](../CREDITS.en.md).

## 7. Links

- [README](../README.md)
- [Why Sable?](../docs/WHY_SABLE.en.md) · [Story](../docs/STORY.en.md) · [Install](../docs/INSTALL.en.md)
- [Test snapshot v2.0 (EN)](../docs/assets/test-summary-v2.0.en.png) /
  [TR](../docs/assets/test-summary-v2.0.tr.png)
- [Benchmark](../docs/BENCHMARK.en.md) · [Status](../docs/STATUS.en.md)
- [Security policy](../SECURITY.en.md) · [Compatibility](../docs/COMPATIBILITY.en.md)
- [SSH keys](../docs/SSH_KEYS.en.md) · [v3 decision](../docs/V3_DECISION.en.md)
- [v1.9 release notes](RELEASE_NOTES_v1.9.en.md)
