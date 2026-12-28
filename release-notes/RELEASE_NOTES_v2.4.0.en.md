# Sable v2.4.0 Beta / Experimental (Jericho — OpenPGP Signing & Provenance Release) — release notes

> [Türkçe](RELEASE_NOTES_v2.4.0.md) | **English**

**Date:** 28 December 2026  
**Tag:** `v2.4.0`  
**Cargo version:** `2.4.0` (package `sable-cli`, binary `sable`)  
**Status:** **Beta / Experimental — not externally tested or independently audited; do not use in production.**

**Nickname:** **Jericho** (Teen Titans). New features over v2.3.0; Sable v1/v2 container
and identity wire formats and existing CLI JSON field sets are unchanged. OpenPGP
signing is classical OpenPGP and not a Sable sender signature; no independent audit or
external testing exists.

## 1. What changed

- **OpenPGP signing (`sable openpgp-sign`):** produces detached (binary or `--armor`),
  clearsigned and signed-only OpenPGP signatures with an explicitly supplied secret key
  using SHA-256. Signing-capable subkeys are preferred by OpenPGP key flags, with
  primary-key fallback; keys without key-flag subpackets use algorithm capability.
  Passphrase-protected keys work with `--passphrase-file` / `--passphrase`. Output is
  atomic, existing output needs `--force`, and a failed signature leaves no output.
  GnuPG 2.4.9 verified Sable detached (binary and armored), clearsigned and signed-only
  signatures, including an RSA key and a passphrase-protected key; tampered data and
  missing/wrong passphrases were rejected.
- **Signed+encrypted OpenPGP messages (`sable openpgp-encrypt --sign-key`):** adds an
  OpenPGP signature before encryption. A recipient who passes `--verify-key` to
  `openpgp-decrypt` requires and verifies the embedded signature; without it, decryption
  warns that the signature was not verified. GnuPG decrypted and verified Sable
  signed+encrypted messages (binary, armored and passphrase-protected signer), including
  when signer and recipient are different keys.
- **Build-time SLSA provenance:** `platform-build.yml`, `linux-arm64.yml`,
  `windows-arm64.yml` and `macos-v230.yml` now call `actions/attest-build-provenance`
  v3.2.0 after packaging. The SLSA provenance v1 attestations bind package files to the
  build workflow, source commit/ref and run. On commit `0f4a82a`, all seven CI-built
  ZIPs covering six platform labels were verified with `gh attestation verify` and the
  build workflow as required signer. macOS Intel, first blocked by runner capacity,
  passed on retry. No SLSA level claim, reproducible-build proof, code signing or
  notarization is made.
- **Tests and docs:** two Rust unit tests and two CLI tests were added for signing and
  signed+encrypted messages; the GnuPG interop script now covers both directions,
  including protected keys. No new dependencies were added (SBOM remains 255 components
  / 256 nodes). The README demo GIF was regenerated for v2.4.0. Sable v1/v2 wire formats
  and existing JSON field sets are unchanged.

## 2. Verification summary

| Check | Result |
|---|---|
| Rust tests | **97 Windows / 99 Unix** (`cargo test --all-targets`) plus one doctest, all passing |
| Test Me v11 | 86 checks, PASS |
| SBOM | CycloneDX 1.5, root `sable-cli@2.4.0`, 255 components / 256 nodes |
| Reproducible binary (controlled local) | `a9d45cf341f9d28304dbdc84ed16734fddf083fdcbcb017e32677f62347e7549` — **8,765,440 B** |
| GnuPG 2.4.9 OpenPGP interop | `failures=0`; encryption/decryption, signing (detached, clearsigned, signed-only), signed+encrypted messages, RSA and protected keys |
| age 1.4.0 interop / C2SP-CCTV testkit | both directions as in v2.3.0; testkit 128 passed, 19 hybrid-PQ vectors skipped |
| TPM 2.0 hardware check (Windows, local) | 12/12 checks passed with the v2.4.0 release binary; not run in hosted CI |
| Build-time provenance | At the `v2.4.0` tag (`53cc788`): 7 CI-built ZIPs / 6 platform labels verified with `--source-ref refs/tags/v2.4.0`; local Windows GNU and combined release files remain release-file attested. Release-file attestation `52242109579` verified all 16 assets |
| CI / builds | v2.4.0 tag CI `52236092574` success; tag builds `52239654997` (platform), `52239658121` (Linux ARM64), `52239661735` (Windows ARM64), `52239665115` (macOS native + Intel); crates.io publish `52242359100`; details in [STATUS](../docs/STATUS.en.md) |

No independent security audit or external testing. No new v2.4.0 fuzz campaign was run;
the OpenPGP signing and signed+encryption paths are covered by unit/CLI/GnuPG tests, not
by the fuzz targets.

## 3. Assets

Release assets target seven platform ZIPs (`linux-x86_64-gnu`, `linux-aarch64-gnu`,
`macos-native`, `macos-x86_64`, `windows-x86_64-msvc`, `windows-x86_64-gnu`,
`windows-aarch64-msvc`), six platform manifests plus `RELEASE_MANIFEST.json`,
`sbom.cdx.json` and `SHA256SUMS`. The six CI-built platform labels carry build-time
provenance; the Windows GNU package is built locally and carries the controlled local
reproducibility evidence plus the release-file attestation, as do the combined release
files. crates.io `sable-cli` 2.4.0 and the Homebrew tap are updated for this release;
the tap passed on Linux (`52242200522`) and macOS 15 Apple Silicon (`52242200459`).
Installer smoke run `52242113420` passed all six jobs on attempt 3 (`install.sh` on
Linux x86_64/ARM64 and macOS arm64/Intel, `install.ps1` on Windows x64/ARM64);
attempts 1 and 2 lost the macOS ARM64 job to runner unavailability. The winget 2.4.0
manifest is open as
[microsoft/winget-pkgs#519512](https://github.com/microsoft/winget-pkgs/pull/519512)
with validation in progress; the 2.3.0 (#519378) and 2.1.1 (#519258) PRs remain open.

## 4. Limits / not delivered

- **Performance target (80% of age 1.4) is not reliably met**, especially decryption;
  the v2.2.0 measurements remain noisy single-machine observations and were not improved
  by this release.
- **KMS/HSM integration, hardware-backed Sable keys, ssh-agent, TPM user-presence/
  biometric/PCR policy, key escrow/recovery service and v3** (metadata privacy, forward
  secrecy, anti-replay, key commitment) are not implemented. TPM support is limited to
  sealing the passphrase at rest.
- **No code signing or macOS notarization.** Build-time provenance covers the six
  CI-built platform labels; the local Windows GNU package and combined release files are
  release-file attested. There is no SLSA level claim, reproducible-build proof,
  Authenticode or Developer ID certificate.
- **OpenPGP bridge:** no web of trust, revocation/expiry policy, multiple signers,
  symmetric-only messages, smartcard/gpg-agent, clearsigned plaintext extraction or RFC
  9980 post-quantum support. OpenPGP signatures use classical cryptography and are not
  Sable hybrid signatures. Only GnuPG 2.4.9 interoperability was tested.
- **age bridge:** no `age1pq1`/PQ, `ssh-rsa`, plugins or tagged hardware recipients; age
  files carry no Sable signature; scrypt and `ssh-ed25519` are classical.
- **TPM path:** `hardwareseal` 0.1.1 is third-party and unaudited; any process able to use
  the same TPM and label can unseal the passphrase; a cleared/replaced TPM or moved file
  cannot be unsealed; the sealed file is not a backup.
- SSH `-R` remains classical-only (X25519, no ML-KEM). No production GUI. No new fuzz
  campaign for the new signing paths.
- No independent audit or external test; **Beta / Experimental**.

## 5. Credits and links

Team Lead: Edipcm. Community support and feedback: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. See [CREDITS](../CREDITS.en.md).

- [README](../README.md) · [OpenPGP bridge](../docs/OPENPGP_INTEROP.en.md) · [Provenance](../docs/PROVENANCE.en.md) · [Status](../docs/STATUS.en.md)
- [Key management](../docs/KEY_MANAGEMENT.en.md) · [Release process](../docs/RELEASE_PROCESS.en.md) · [Benchmark](../docs/BENCHMARK.en.md)
- [v2.3.0 release notes](RELEASE_NOTES_v2.3.0.en.md) · [All release notes](README.en.md)
