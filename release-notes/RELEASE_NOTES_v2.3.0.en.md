# Sable v2.3.0 Beta / Experimental (Blue Beetle — Key Management & Interoperability Release) — release notes

> [Türkçe](RELEASE_NOTES_v2.3.0.md) | **English**

**Date:** 28 December 2026  
**Tag:** `v2.3.0`  
**Cargo version:** `2.3.0` (package `sable-cli`, binary `sable`)  
**Status:** **Beta / Experimental — not externally tested or independently audited; do not use in production.**

**Nickname:** **Blue Beetle** (Teen Titans). New features over v2.2.0; Sable v1/v2 container
and identity wire formats are unchanged. All new bridge features are classical unless
explicitly stated; no independent audit or external testing exists.

## 1. What changed

- **`sable passwd`:** changes an identity passphrase in place while keeping the same
  keys and public fingerprints. It re-seals with a fresh salt and Argon2id parameters,
  writes atomically via a private temporary file, leaves the file untouched on a wrong
  old passphrase, and has integration tests. Escrow/recovery runbook added using the
  existing `encrypt`/`decrypt` tools; there is no passphrase recovery service.
- **age v1 bridge expanded:** native **scrypt passphrase** (`--passphrase`,
  `--passphrase-file`, `--work-factor` default 18 / accepted 10–22), **OpenSSH
  `ssh-ed25519`** (`--ssh-key`) recipients, repeatable `--age-identity` (including
  unencrypted OpenSSH Ed25519 private keys), and **strict ASCII armor**
  (`age-encrypt --armor`; `age-decrypt` auto-detects armored/binary input). The header
  parser is generic and strict: case-sensitive stanza types, canonical unpadded Base64
  arguments, exact 64-column body lines, multi-line bodies, scrypt must be the only
  stanza, work factor >22 rejected, low-order X25519 aborts. Verified against age 1.4.0
  in both directions at 0/1/65535/65536/65537/131077 bytes, with mixed recipients and
  armored files. C2SP/CCTV testkit supported scope: **128 passed, 0 failed** (19 hybrid
  PQ vectors skipped). The testkit download uses a pinned tarball with retry/backoff and
  runs in main CI. Still no `age1pq1`, `ssh-rsa`, plugins or RFC 9980 PQ.
- **Native OpenPGP bridge (rpgp 0.23.1):** `sable openpgp-encrypt` / `openpgp-decrypt`
  for classical public-key encryption (SEIPD v1, AES-256; RSA/ECDH/EdDSA), key flags,
  multiple recipients, binary or `--armor` output, passphrase-protected secret keys,
  ZIP/ZLIB/BZIP2 decompression, and repeatable `--recipient`/`--key`. Embedded
  signatures can be required and verified with `--verify-key`; `sable openpgp-verify`
  verifies signed-only messages (optionally writing plaintext), clearsigned messages
  (verification only) and detached signatures (`--signature`). Verification is against
  explicitly supplied certificates only (primary keys and signing subkeys). Verified
  with GnuPG 2.4.9 in both directions: boundary sizes, RSA-2048 and Ed25519+cv25519
  keys, multiple recipients/keys, passphrase-protected keys, compression, armor,
  embedded/detached/signed-only/clearsigned signatures, wrong certificates, tampered
  data and unsigned/encrypted rejection. No OpenPGP signing, web of trust, revocation/
  expiry policy, symmetric-only messages, smartcard/gpg-agent, clearsigned plaintext
  extraction or RFC 9980 PQ support.
- **Optional TPM 2.0-sealed passphrase (Windows/Linux):** `sable tpm-seal` seals an
  identity passphrase to the local TPM through `hardwareseal` 0.1.1; the resulting
  private text file is accepted anywhere `--passphrase-file` is accepted. It uses
  `AccessPolicy::None` (hardware possession only; no PIN/biometric/user-presence or
  PCR policy), limits sealed passphrases to 64 bytes, derives the label from the
  recipient ID, and fails closed on parse/unseal errors. Verified on a Windows TPM 2.0
  machine with `scripts/check_tpm.py` 12/12 (seal/decrypt, tamper, wrong identity,
  `passwd` rotation and re-seal); not in blocking CI because hosted runners generally
  lack a TPM. It is **not** hardware-backed Sable keys, KMS, HSM or ssh-agent.
- **Dependencies and toolchain:** added `scrypt 0.12.0`, `pgp` (rpgp) `0.23.1`,
  `hardwareseal 0.1.1`; raised declared MSRV to **Rust 1.91** (matching already-required
  dependencies); `cargo deny` allow list adds permissive `Zlib` and `bzip2-1.0.6`, and
  records the old RustCrypto versions pinned by `hardwareseal`. SBOM: 255 components /
  256 dependency nodes. v2.2.0's parallel chunk streaming, `rekey`, age v1 X25519
  bridge, Windows ARM64, `field-offset 0.3.8`, binstall metadata and SLSA release-file
  attestation remain included.
- **CI hardening:** age testkit conformance and GnuPG OpenPGP interop now run in the
  main test job; passphrase fixtures are created with private permissions on Unix.

## 2. Verification summary

| Check | Result |
|---|---|
| Rust tests | **93 Windows / 96 Unix** (`cargo test --all-targets`) |
| Test Me v11 | 86 checks, PASS |
| SBOM | CycloneDX 1.5, root `sable-cli@2.3.0`, 255 components / 256 nodes |
| Reproducible binary (controlled local) | `78049f5e36c7b4552e7c7fd0456a1f587321635ca89b96ebec89209290f396e3` — **8,363,008 B** |
| age 1.4.0 interop | both directions, six boundary sizes, mixed recipients and armor, verified locally |
| C2SP/CCTV age testkit | 128 passed, 0 failed (19 hybrid-PQ vectors skipped) |
| GnuPG 2.4.9 OpenPGP interop | all scripted checks passed (encryption/decryption, keys, compression, armor, signature verification, tamper/wrong-key rejection) |
| TPM 2.0 hardware check (Windows, local) | 12/12 checks passed; not run in hosted CI |
| CI | main CI, `cargo deny`, SBOM check, platform builds and installer smoke are run for the tag; see [STATUS](../docs/STATUS.en.md) for run IDs |

No independent security audit or external testing. No new v2.3.0 fuzz campaign was run;
the existing fuzz targets cover the Sable container/identity code and do not exercise
the new rpgp or TPM code paths.

## 3. Assets

Release assets target seven platform ZIPs (`linux-x86_64-gnu`, `linux-aarch64-gnu`,
`macos-native`, `macos-x86_64`, `windows-x86_64-msvc`, `windows-x86_64-gnu`,
`windows-aarch64-msvc`), six platform manifests plus `RELEASE_MANIFEST.json`,
`sbom.cdx.json` and `SHA256SUMS`. crates.io `sable-cli` 2.3.0, the Homebrew tap and the
installer smoke tests are updated for this release. The winget 2.1.1 manifest PR
(microsoft/winget-pkgs#519258) remained open at release preparation time; a 2.3.0
manifest follows it.

## 4. Limits / not delivered

- **Performance target (80% of age 1.4) is not reliably met**, especially decryption;
  the v2.2.0 measurements (roughly 80–82% encrypt, 52–63% decrypt) were not improved by
  the new bridge features and remain noisy single-machine observations.
- **KMS/HSM integration, hardware-backed Sable keys, ssh-agent, TPM user-presence/
  biometric/PCR policy, key escrow/recovery service and v3** (metadata privacy, forward
  secrecy, anti-replay, key commitment) are not implemented. TPM support is limited to
  sealing the passphrase at rest.
- **No code signing or macOS notarization.** The SLSA release-file attestation is
  provenance for release files, not code signing, notarization, or build-time proof.
  There are no signing certificates in this release.
- OpenPGP bridge: no OpenPGP signing, web of trust, revocation/expiry policy, symmetric
  messages, smartcard/gpg-agent, clearsigned plaintext extraction or RFC 9980 PQ. Only
  GnuPG 2.4.9 interoperability was tested.
- age bridge: no `age1pq1`/PQ, `ssh-rsa`, plugins or tagged hardware recipients; age
  files carry no Sable signature; scrypt and `ssh-ed25519` are classical. `ssh-ed25519`
  embeds a 32-bit public-key fingerprint in the header.
- TPM path: `hardwareseal` 0.1.1 is third-party and unaudited; any process able to use
  the same TPM and label can unseal the passphrase; a cleared/replaced TPM or moved file
  cannot be unsealed; the sealed file is not a backup. Linux `/dev/tpmrm0` was not
  tested in this environment.
- SSH `-R` remains classical-only (X25519, no ML-KEM). No production GUI.
- No independent audit or external test; **Beta / Experimental**.

## 5. Credits and links

Team Lead: Edipcm. Community support and feedback: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. See [CREDITS](../CREDITS.en.md).

- [README](../README.md) · [age interop](../docs/AGE_INTEROP.en.md) · [OpenPGP bridge](../docs/OPENPGP_INTEROP.en.md) · [TPM-sealed passphrase](../docs/TPM.en.md)
- [Key management](../docs/KEY_MANAGEMENT.en.md) · [Provenance](../docs/PROVENANCE.en.md) · [Benchmark](../docs/BENCHMARK.en.md) · [Status](../docs/STATUS.en.md)
- [v2.2.0 release notes](RELEASE_NOTES_v2.2.0.en.md) · [All release notes](README.en.md)
