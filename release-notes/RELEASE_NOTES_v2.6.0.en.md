# Sable v2.6.0 Beta / Experimental (Zatanna — Threshold Recovery Release) — release notes

> [Türkçe](RELEASE_NOTES_v2.6.0.md) | **English**

**Date:** 28 December 2026  
**Tag:** `v2.6.0`  
**Cargo version:** `2.6.0` (package `sable-cli`, binary `sable`)  
**Status:** **Beta / Experimental — not externally tested or independently audited; do not use in production.**

**Nickname:** **Zatanna** (DC). New feature over v2.5.0: offline N-of-K threshold recovery
shares for the identity passphrase. Sable v1/v2 container and identity wire formats and
existing CLI JSON field sets are unchanged. No new dependency was added. No independent
audit or external testing exists.

## 1. What changed

- **Threshold recovery shares (`sable recovery-split` / `sable recovery-combine`):**
  `recovery-split` verifies the identity passphrase by opening the supplied `.sdrk`,
  then divides the passphrase into 2–32 share files with a threshold of 2 or more using
  Shamir secret sharing over GF(256) (AES polynomial). Any threshold number of shares
  reconstruct the passphrase; fewer reveal no information about it. Share files are
  written atomically with owner-only permissions (`0600` on Unix; ACL-restricted
  temporary file on Windows) and are named `share-<index>-of-<n>.sable-recovery`.
  `recovery-combine` reads at least the threshold of shares, reconstructs the
  passphrase, verifies it by opening the same `.sdrk`, and only then writes the
  recovered passphrase to a private output file. Existing outputs require `--force`;
  an output path that is the identity file or a share file is rejected.
- **Share format and validation:** each share carries a format version, a random
  16-byte set identifier, the public recipient identifier, share index, threshold,
  total share count, passphrase byte length and hex share data. Unknown or duplicate
  fields, missing fields, non-canonical hex/decimal encodings, wrong versions,
  out-of-range parameters, inconsistent lengths, mismatched share-index data, trailing
  data and files over 16 KiB are rejected. Shares from different split runs or
  identities, duplicate shares and malformed files are rejected before any output.
- **Security properties and limits:** the shares contain **no passphrase hash,
  checksum or verifier**, so fewer than threshold shares do not enable offline guessing
  and reveal no information about the passphrase. Conversely, any threshold number of
  shares are equivalent to the passphrase. A tampered or malicious share produces a
  wrong passphrase and is detected only when the reconstructed passphrase fails to open
  `.sdrk`; there is no verifiable sharing, cheating detection, share refresh/resharing
  or share revocation. Changing the passphrase with `sable passwd` invalidates existing
  shares; run `recovery-split` again. This is an **offline recovery aid, not a recovery
  or escrow service**: the `.sdrk` file and at least `k` shares are both required and
  the shares are not a backup of `.sdrk`. There is no hardware/TPM/HSM protection for
  shares. GF(256) arithmetic and Shamir sharing are in-repo code added in v2.6.0 with
  no independent audit or side-channel claim.
- **Verification:** five unit tests cover GF(256) multiplication/inverse and
  distributivity, split/combine across thresholds 2–32 with multiple subsets, Unicode
  and 1024-byte passphrases, fewer-than-threshold rejection, mixed sets, duplicate
  indices, tampering and malformed share files. Two CLI tests cover a real
  `keygen` → `encrypt` → `recovery-split` → `recovery-combine` → `decrypt` flow with
  the recovered passphrase, tampered/mixed/duplicate/wrong-identity shares, missing
  shares, bad parameters, unsafe output paths and private permissions. An optional
  independent Python implementation (`scripts/check_recovery.py`) re-implements
  GF(256) and Lagrange interpolation, parses the share files itself and reports
  **21 PASS, 0 failures**; CI runs it with the Linux release binary.
- **Tests and docs:** the new tests bring the suite to **106 Windows / 108 Unix**
  all-targets tests plus one doctest. A new bilingual recovery guide
  ([RECOVERY](../docs/RECOVERY.en.md)) and updates to key management, README, security
  policy, threat model, architecture, compatibility, install, roadmap, status, release
  process and credits were added. The README demo GIF was regenerated for v2.6.0. SBOM
  remains 255 components / 256 nodes. Sable v1/v2 wire formats and existing JSON field
  sets are unchanged.

## 2. Verification summary

| Check | Result |
|---|---|
| Rust tests | **106 Windows / 108 Unix** (`cargo test --all-targets`) plus one doctest, all passing |
| Test Me v11 | 86 checks, PASS |
| SBOM | CycloneDX 1.5, root `sable-cli@2.6.0`, 255 components / 256 nodes |
| Reproducible binary (controlled local) | `52c616edd2f6ed4823994344e9227f90d99e5e40e0bcf7b7dca9d52ee144e295` — **8,869,376 B** |
| Recovery share independent cross-check | **21/21** checks passed (`failures=0`) with an independent Python GF(256) implementation and the release binary |
| GnuPG 2.4.9 OpenPGP interop | `failures=0`, 81 PASS checks (same coverage as v2.5.0; OpenPGP code unchanged) |
| age 1.4.0 interop / C2SP-CCTV testkit | unchanged from v2.5.0 (age code unchanged); re-run in tag CI |
| TPM 2.0 hardware check (Windows, local) | **12/12** checks passed with the v2.6.0 release binary; not run in hosted CI |
| Release provenance and CI | tag CI `52277137557` success; builds `52281651035` (platform), `52281655109` (Linux ARM64), `52281659184` (Windows ARM64), `52298522350` (macOS native + Intel); release-file attestation `52301144295` (16/16 verified); crates.io publish `52284253655`; Homebrew Linux `52301749481` passed (macOS validation retry `52301749472` pending); installer smoke `52301148935` (six jobs, attempt 1); winget PR `#519774` |

No independent security audit or external testing. No new v2.6.0 fuzz campaign was run;
the recovery paths are covered by unit/CLI/Python cross-check tests, not fuzz targets.

## 3. Assets

Release assets target seven platform ZIPs (`linux-x86_64-gnu`, `linux-aarch64-gnu`,
`macos-native`, `macos-x86_64`, `windows-x86_64-msvc`, `windows-x86_64-gnu`,
`windows-aarch64-msvc`), six platform manifests plus `RELEASE_MANIFEST.json`,
`sbom.cdx.json` and `SHA256SUMS` (16 files). The six CI-built platform labels carry
build-time provenance bound to `refs/tags/v2.6.0`; the Windows GNU package is built
locally and carries controlled local reproducibility evidence plus the release-file
attestation, as do the combined release files. crates.io `sable-cli` 2.6.0 and the
Homebrew tap are updated for this release. The winget 2.6.0 manifest is open as
**https://github.com/microsoft/winget-pkgs/pull/519774** (checks 01–07 and CLA passed;
08–10 pending at the time of writing); the 2.5.0, 2.4.0, 2.3.0 and 2.1.1 PRs have
completed validation and await external review and merge. See
[STATUS](../docs/STATUS.en.md) and [packaging](../packaging/README.md).

## 4. Limits / not delivered

- **Performance target (80% of age 1.4) is not reliably met**, especially decryption;
  no new benchmark campaign or optimization was part of this release.
- **KMS/HSM integration, hardware-backed Sable keys, ssh-agent, TPM user-presence/
  biometric/PCR policy, a managed key escrow/recovery service and v3** (metadata
  privacy, forward secrecy, anti-replay, key commitment) are not implemented. TPM
  support is limited to sealing the passphrase at rest with hardware possession only.
  Recovery shares are offline files, not a service, and are not protected by hardware.
- **Recovery shares are not a backup and have no recovery guarantee.** They need the
  `.sdrk` file and at least the threshold number of shares; fewer shares, a lost or
  corrupted `.sdrk`, or a forgotten passphrase without a share set cannot be recovered.
  There is no share refresh, revocation, verifiable secret sharing, cheating detection
  or identification of a bad share. Any threshold of shares is equivalent to the
  passphrase. Changing the passphrase invalidates existing shares. The in-repo GF(256)
  implementation is unaudited; no side-channel claim is made.
- **No code signing or macOS notarization.** Build-time provenance covers the six
  CI-built platform labels; the local Windows GNU package and combined release files are
  release-file attested. There is no SLSA level claim, reproducible-build proof,
  Authenticode or Developer ID certificate.
- **OpenPGP bridge:** no web of trust, keyserver/WKD discovery, revocation/expiry
  policy, multiple signers, clearsigned plaintext extraction, smartcard/gpg-agent,
  Argon2 S2K, OpenPGP AEAD/SEIPD v2, mixed symmetric+recipient messages or RFC 9980
  post-quantum support. OpenPGP signatures and encryption use classical cryptography
  and are not Sable hybrid signatures. Only GnuPG 2.4.9 interoperability was tested.
- **age bridge:** no `age1pq1`/PQ, `ssh-rsa`, plugins or tagged hardware recipients; age
  files carry no Sable signature; scrypt and `ssh-ed25519` are classical.
- **TPM path:** `hardwareseal` 0.1.1 is third-party and unaudited; any process able to use
  the same TPM and label can unseal the passphrase; a cleared/replaced TPM or moved file
  cannot be unsealed; the sealed file is not a backup.
- SSH `-R` remains classical-only (X25519, no ML-KEM). No production GUI. No new fuzz
  campaign for the recovery paths.
- No independent audit or external test; **Beta / Experimental**.

## 5. Credits and links

Team Lead: Edipcm. Community support and feedback: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. See [CREDITS](../CREDITS.en.md).

- [README](../README.md) · [Recovery shares](../docs/RECOVERY.en.md) · [Key management](../docs/KEY_MANAGEMENT.en.md) · [Status](../docs/STATUS.en.md)
- [Provenance](../docs/PROVENANCE.en.md) · [Release process](../docs/RELEASE_PROCESS.en.md) · [Benchmark](../docs/BENCHMARK.en.md)
- [v2.5.0 release notes](RELEASE_NOTES_v2.5.0.en.md) · [All release notes](README.en.md)
