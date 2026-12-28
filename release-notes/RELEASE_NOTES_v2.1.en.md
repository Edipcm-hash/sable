# Sable v2.1.0 Beta / Experimental (Bumblebee — SSH Classical Recipient Release) — release notes

> [Türkçe](RELEASE_NOTES_v2.1.md) | **English**

**Date:** 27 December 2026  
**Tag:** `v2.1.0`  
**Cargo version:** `2.1.0` (package `sable-cli`, binary `sable`)  
**Status:** **Beta / Experimental — not externally tested or independently audited; do not use in production.**

**Nickname:** **Bumblebee** (Teen Titans) — **SSH Classical Recipient Release**.

## 1. Summary

v2.1 makes existing SSH Ed25519 keys usable as Sable recipients:

```sh
sable encrypt report.pdf -R ~/.ssh/id_ed25519.pub --sign alice.sdrk --armor -o report.pdf.sdr.asc
sable decrypt report.pdf.sdr.asc --ssh-key ~/.ssh/id_ed25519 --from alice.sigpub -o report.pdf
```

**This recipient path is explicitly classical-only (suite 2): X25519, no ML-KEM.**
An Ed25519 SSH public key has no ML-KEM secret half; the CLI and all docs say so. The
sender signature (`--sign`) remains the normal hybrid Ed25519 + ML-DSA-65 v2 footer.
Sable `.sdrpub` recipients remain hybrid X25519 + ML-KEM-768 (suite 1).

## 2. What changed since v2.0.1

- **SSH Ed25519 recipients:** new `-R`/`--ssh-recipient <ssh_pubkey>` on `encrypt` and
  `--ssh-key <openssh_private_key>` on `decrypt`. OpenSSH public/private keys are parsed
  with `ssh-key 0.7.1`; Ed25519→X25519 conversion uses `ed25519-dalek`'s documented
  X25519 methods. Passphrase-encrypted OpenSSH private keys work with
  `--passphrase-file` or a prompt. RSA/ECDSA keys and SSH certificates are rejected.
- **New suite 2 (`X25519-SSH`):** v1/v2 header and recipient-entry sizes are unchanged;
  `mlkem_ct` is 1088 zero bytes, `mlkem_ek` 1184 zero bytes, and KDF uses a separate
  HKDF info label (`sable/v{1,2}/hkdf-x25519-ssh-to-kek`). Sable and SSH recipients
  cannot be mixed in one container.
- **Explicit security label:** suite 2 is classical X25519 only, has no forward secrecy
  and no post-quantum protection. `inspect` shows
  `Suite: 2 (X25519 (SSH Ed25519, classical-only; no ML-KEM))`. Reusing a long-term SSH
  signing key for ECDH is discouraged; see [SSH_KEYS](../docs/SSH_KEYS.en.md).
- **Docs:** README SSH section now documents real commands and limits;
  [SSH_KEYS](../docs/SSH_KEYS.en.md) and [FORMAT](../docs/FORMAT.en.md) §3.2 give the
  construction and threat limits.
- **Dependencies:** added `ssh-key 0.7.1` (with `ed25519` + `encryption` features);
  SBOM grows from 131/132 to 142 components / 143 nodes.

## 3. Verification summary

| Check | Result |
|---|---|
| Rust tests | **71 Windows / 73 Unix** (adds 2 SSH unit tests) |
| Test Me v11 | **86 checks**, PASS |
| ACVP / SMT | 115 / 7 (unchanged) |
| Fuzz | v2.1.0: 120 s/target × 7 targets on Ubuntu + Windows (run `52119427857`) and macOS-15 (run `52123744570`) — all passed; older 180 s × 3 OS run `52090590125` (v1.8 deps) |
| SSH flow | Ed25519 pub→X25519, encrypted SSH key with passphrase, signed+armored encrypt → verify → decrypt; negative RSA/ECDSA rejected by parser tests |
| Linux ARM64 package | cross-built `aarch64-unknown-linux-gnu`; Test Me v11 under QEMU; run `52118810566` passed |
| macOS Intel package | cross-built `x86_64-apple-darwin` on `macos-15`; Rosetta smoke + Test Me v11; run `52119437025` passed |
| SBOM | CycloneDX 1.5, root `sable-cli@2.1.0`, 142 components / 143 nodes |
| Reproducible binary (controlled local) | `f505ad5057fc8805a4e03fa25eb27ea39a8d9ee72bb394e49c666c094f0edaf0` — **1,922,560 B** |

The release has no independent security audit, external testing or certification.
SSH suite 2 is explicitly **not post-quantum**.

## 4. Assets

- `sable-v2.1.0-windows-x86_64-gnu.zip` (primary Windows GNU package)
- `sable-v2.1.0-linux-x86_64-gnu.zip`
- `sable-v2.1.0-linux-aarch64-gnu.zip` (added later on the same v2.1.0 release; cross-built, QEMU smoke-tested)
- `sable-v2.1.0-macos-native.zip` (Apple Silicon)
- `sable-v2.1.0-macos-x86_64.zip` (Intel; added later on the same v2.1.0 release, Rosetta-tested)
- `sable-v2.1.0-windows-x86_64-msvc.zip`
- `SHA256SUMS`, `RELEASE_MANIFEST.json`, per-platform manifests and `sbom.cdx.json`
- **crates.io:** `sable-cli` 2.1.0 (binary `sable`), published 27 December 2026 UTC
  after e-mail verification; `cargo install sable-cli --version 2.1.0` verified from
  crates.io. `cargo install sable` remains a different crate (name owned elsewhere).
- **Homebrew:** live tap at https://github.com/Edipcm-hash/homebrew-sable
  (`brew tap Edipcm-hash/sable`, `brew trust Edipcm-hash/sable`, `brew install sable`).

No signature bundle; no code signing or SLSA provenance.

## 5. Limits / not delivered

- SSH Ed25519 recipients are **classical-only**, no ML-KEM, no forward secrecy; no
  RSA/ECDSA or SSH certificates; no ssh-agent/hardware token.
- Still no independent audit/external testing, OpenPGP/RFC 9980, winget catalogue
  submission (manifests are validated but no PR was opened), v3 format, KMS/HSM
  integration, parallel chunk streaming, or production-hardened GUI.
- v2.0.1 remains the previous release; v2.0.0/v2.0.1 release notes keep their history.

## 6. Credits and links

Team Lead: Edipcm. Community support and feedback: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. See [CREDITS](../CREDITS.en.md).

- [README](../README.md) · [SSH keys](../docs/SSH_KEYS.en.md) · [Format §3.2](../docs/FORMAT.en.md)
- [Test snapshot v2.1 (EN)](../docs/assets/test-summary-v2.1.en.png)
- [Status](../docs/STATUS.en.md) · [Security](../SECURITY.en.md)
- [v2.0.1 release notes](RELEASE_NOTES_v2.0.1.en.md) · [All release notes](README.en.md)
