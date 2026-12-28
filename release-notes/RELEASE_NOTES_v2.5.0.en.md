# Sable v2.5.0 Beta / Experimental (Killer Frost — OpenPGP Symmetric Messages Release) — release notes

> [Türkçe](RELEASE_NOTES_v2.5.0.md) | **English**

**Date:** 28 December 2026  
**Tag:** `v2.5.0`  
**Cargo version:** `2.5.0` (package `sable-cli`, binary `sable`)  
**Status:** **Beta / Experimental — not externally tested or independently audited; do not use in production.**

**Nickname:** **Killer Frost** (DC). New feature over v2.4.0: password-based (symmetric)
OpenPGP messages, optionally signed. Sable v1/v2 container and identity wire formats and
existing CLI JSON field sets are unchanged. Password-based OpenPGP messages are classical
OpenPGP, not Sable hybrid encryption or a Sable sender signature; no independent audit or
external testing exists.

## 1. What changed

- **Password-based OpenPGP encryption (`sable openpgp-encrypt --symmetric`):** writes an
  OpenPGP message with a password-encrypted session key (SKESK v4) and SEIPD v1
  (AES-256), with no recipient certificates. The S2K specifier is iterated-and-salted
  SHA-256 with rpgp's default count; it is **not Argon2 and not memory-hard**, so the
  message password must be strong. The message password comes from
  `--message-passphrase-file` or `--message-passphrase`; when no `--sign-key` is given,
  `--passphrase-file` / `--passphrase` are also accepted as the message password.
  `--symmetric` cannot be combined with `--recipient`. Binary and `--armor` output,
  streaming input, atomic output, `--force` overwrite rules, and rejection of an empty
  message password are implemented.
- **Signed password-based messages (`openpgp-encrypt --symmetric --sign-key`):** adds a
  SHA-256 OpenPGP signature before encryption (sign-then-encrypt) with the same key
  selection as `openpgp-sign`. The signing key's passphrase comes from `--passphrase*`
  while the message password comes from `--message-passphrase*`; a protected signing
  key and a distinct message password can thus be used together. Recipients must pass
  `--verify-key` to require and verify the embedded signature; without it, decryption
  warns that the signature was not verified. An unsigned message or a signature that no
  supplied certificate validates is rejected and leaves no output.
- **Password-based decryption (`sable openpgp-decrypt --symmetric`):** `--passphrase-file`
  or `--passphrase` supplies the message password and `--key` cannot be combined with
  `--symmetric`. Armored and binary messages, ZIP/ZLIB/BZIP2 and uncompressed layers are
  handled by rpgp. A wrong password or tampered ciphertext fails with no output; the
  temporary plaintext is ACL-hardened on Windows where possible and removed on failure.
  `--verify-key` works as above for embedded signatures.
- **GnuPG 2.4.9 interoperability:** the optional interop script now reports **81 PASS,
  0 failures**. New coverage: Sable symmetric → GnuPG (binary and armored), GnuPG
  `--symmetric` → Sable, Sable signed symmetric with a protected signing key → GnuPG
  (`GOODSIG`), GnuPG signed `--symmetric` → Sable (embedded signature verified), wrong
  message passwords rejected in both directions, and rejection of mixed
  symmetric+recipient or password-less symmetric requests. All previous recipient,
  signing, armor, compression, tamper and wrong-key checks still pass.
- **Tests and docs:** two CLI tests were added (six OpenPGP CLI tests total), covering
  symmetric round trips, armor, wrong password, tampered ciphertext, unsigned/empty
  password rejection, signed+symmetric verification with the right/wrong certificate,
  and wrong message passwords. The GnuPG interop script, OpenPGP bridge docs, README,
  status, threat model, compatibility, install, key-management and release-process docs
  were updated. No new dependencies were added (rpgp 0.23.1 already covers SKESK/SEIPD
  and password decryption); SBOM remains 255 components / 256 nodes. The README demo GIF
  was regenerated for v2.5.0. Sable v1/v2 wire formats and existing JSON field sets are
  unchanged.

## 2. Verification summary

| Check | Result |
|---|---|
| Rust tests | **99 Windows / 101 Unix** (`cargo test --all-targets`) plus one doctest, all passing |
| Test Me v11 | 86 checks, PASS |
| SBOM | CycloneDX 1.5, root `sable-cli@2.5.0`, 255 components / 256 nodes |
| Reproducible binary (controlled local) | `45bd23f95dc3e596954d15d841f0bb826880e5942ef068bdd13d9cceb46ea820` — **8,800,256 B** |
| GnuPG 2.4.9 OpenPGP interop | `failures=0`, **81 PASS** checks; includes password-based messages both directions (unsigned and signed, binary and armored) and wrong-password rejection |
| age 1.4.0 interop / C2SP-CCTV testkit | unchanged from v2.4.0 (native age code not modified); testkit 128 passed, 19 hybrid-PQ vectors skipped, re-run in tag CI |
| TPM 2.0 hardware check (Windows, local) | 12/12 checks passed with the v2.5.0 release binary; not run in hosted CI |
| Release provenance and CI | recorded in [STATUS](../docs/STATUS.en.md) once the tag runs complete: tag CI, platform/Linux ARM64/Windows ARM64/macOS builds, release-file attestation, crates.io publish and Homebrew validation |

No independent security audit or external testing. No new v2.5.0 fuzz campaign was run;
the symmetric OpenPGP paths are covered by CLI/GnuPG tests, not by the fuzz targets. The
S2K is iterated-and-salted SHA-256, not a memory-hard KDF; the message password is the
limiting factor.

## 3. Assets

Release assets target seven platform ZIPs (`linux-x86_64-gnu`, `linux-aarch64-gnu`,
`macos-native`, `macos-x86_64`, `windows-x86_64-msvc`, `windows-x86_64-gnu`,
`windows-aarch64-msvc`), six platform manifests plus `RELEASE_MANIFEST.json`,
`sbom.cdx.json` and `SHA256SUMS` (16 files). The six CI-built platform labels carry
build-time provenance bound to `refs/tags/v2.5.0`; the Windows GNU package is built
locally and carries controlled local reproducibility evidence plus the release-file
attestation, as do the combined release files. crates.io `sable-cli` 2.5.0 and the
Homebrew tap are updated for this release; the tap passed on Linux (`52267213102`) and
macOS 15 Apple Silicon (`52267213053`). Installer smoke run `52271630169` passed all six
jobs on attempt 2 (`install.sh` on Linux x86_64/ARM64 and macOS arm64/Intel,
`install.ps1` on Windows x64/ARM64); the earlier run lost both macOS jobs to runner
unavailability. The winget 2.5.0 manifest is open as
[microsoft/winget-pkgs#519604](https://github.com/microsoft/winget-pkgs/pull/519604)
with validation in progress; the 2.4.0 (#519512), 2.3.0 (#519378) and 2.1.1 (#519258)
PRs have completed validation and await external review and merge.

## 4. Limits / not delivered

- **Performance target (80% of age 1.4) is not reliably met**, especially decryption;
  no new benchmark campaign or optimization was part of this release.
- **KMS/HSM integration, hardware-backed Sable keys, ssh-agent, TPM user-presence/
  biometric/PCR policy, a key escrow/recovery service and v3** (metadata privacy,
  forward secrecy, anti-replay, key commitment) are not implemented. TPM support is
  limited to sealing the passphrase at rest with hardware possession only.
- **No code signing or macOS notarization.** Build-time provenance covers the six
  CI-built platform labels; the local Windows GNU package and combined release files are
  release-file attested. There is no SLSA level claim, reproducible-build proof,
  Authenticode or Developer ID certificate.
- **OpenPGP bridge:** password-based messages are now supported, but only as SKESK v4 +
  SEIPD v1 (AES-256) with iterated-and-salted SHA-256 S2K. There is no Argon2 S2K, no
  OpenPGP AEAD/SEIPD v2, no mixing of `--symmetric` with `--recipient`, no web of trust,
  keyserver/WKD discovery, revocation/expiry policy, multiple signers, clearsigned
  plaintext extraction, smartcard/gpg-agent or RFC 9980 post-quantum support. OpenPGP
  signatures and encryption use classical cryptography and are not Sable hybrid
  signatures. Only GnuPG 2.4.9 interoperability was tested.
- **age bridge:** no `age1pq1`/PQ, `ssh-rsa`, plugins or tagged hardware recipients; age
  files carry no Sable signature; scrypt and `ssh-ed25519` are classical.
- **TPM path:** `hardwareseal` 0.1.1 is third-party and unaudited; any process able to use
  the same TPM and label can unseal the passphrase; a cleared/replaced TPM or moved file
  cannot be unsealed; the sealed file is not a backup.
- SSH `-R` remains classical-only (X25519, no ML-KEM). No production GUI. No new fuzz
  campaign for the symmetric OpenPGP paths.
- No independent audit or external test; **Beta / Experimental**.

## 5. Credits and links

Team Lead: Edipcm. Community support and feedback: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. See [CREDITS](../CREDITS.en.md).

- [README](../README.md) · [OpenPGP bridge](../docs/OPENPGP_INTEROP.en.md) · [Status](../docs/STATUS.en.md) · [Provenance](../docs/PROVENANCE.en.md)
- [Key management](../docs/KEY_MANAGEMENT.en.md) · [Release process](../docs/RELEASE_PROCESS.en.md) · [Benchmark](../docs/BENCHMARK.en.md)
- [v2.4.0 release notes](RELEASE_NOTES_v2.4.0.en.md) · [All release notes](README.en.md)
