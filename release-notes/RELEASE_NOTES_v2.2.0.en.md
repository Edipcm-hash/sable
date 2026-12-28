# Sable v2.2.0 Beta / Experimental (Nightwing — Parallel & age Interop Release) — release notes

> [Türkçe](RELEASE_NOTES_v2.2.0.md) | **English**

**Date:** 28 December 2026  
**Tag:** `v2.2.0`  
**Cargo version:** `2.2.0` (package `sable-cli`, binary `sable`)  
**Status:** **Beta / Experimental — not externally tested or independently audited; do not use in production.**

**Nickname:** **Nightwing** (Teen Titans). New features over v2.1.1; Sable v1/v2 wire formats are unchanged.

## 1. What changed

- **Parallel bounded chunk streaming.** Chunks are processed with a bounded `rayon`
  pool (max 8 workers, one 64 KiB chunk per worker per batch, 256 KiB stacks).
  The Sable v1/v2 wire format, chunk nonce/AAD and output order are unchanged.
  `SABLE_THREADS` (1 disables the pool) and `SABLE_BATCH_CHUNKS` tune it. Output
  writes are batched. All tests/KATs pass; 32 MiB Job Object check passes with
  peaks 7.4 MiB encrypt / 24.2 MiB decrypt.
- **`sable rekey`** re-encrypts a container for new Sable or SSH recipients with a
  fresh CEK, file ID and nonce prefix. Signed (v2) input requires `--sign` for the
  new container; `--allow-unsigned` explicitly converts to v1; `--from`/`--trusted`
  pin the old sender. Temporary plaintext is removed on success and failure.
- **Native age v1 classical X25519 interop:** `sable age-encrypt` and
  `sable age-decrypt` read/write ordinary age v1 files for classical `age1…` /
  `AGE-SECRET-KEY-1…` recipients. Cross-checked both directions against real
  `age 1.4.0` for 0/1/65535/65536/65537/131077-byte inputs and multiple recipients.
  **`age1pq1` PQ recipients, scrypt/passphrase, SSH age recipients, plugins, ASCII
  armor and OpenPGP/RFC 9980 are not supported.** age files carry no Sable signature.
  `age-keygen -pq=false` is needed for classical keys (age 1.4 defaults to PQ).
- **SLSA release provenance:** `.github/workflows/attest-release.yml` creates
  GitHub/Sigstore SLSA v1 artifact attestations for release files; v2.1.1's 16 files
  were attested in run `52189017031` and verified with `gh attestation verify`.
  This is a release-file attestation, **not code signing/notarization or build-time
  provenance**; see [PROVENANCE](../docs/PROVENANCE.en.md).
- **Dependencies:** `rayon 1.12.0`, `chacha20poly1305 0.11.0`, `bech32 0.12.0`;
  SBOM 150 components / 151 nodes. v2.1.1's `field-offset 0.3.8` and Windows ARM64
  package remain included.

## 2. Verification summary

| Check | Result |
|---|---|
| Rust tests | **78 Windows / 80 Unix** (adds rekey + age tests) |
| Test Me v11 | 86 checks, PASS |
| SBOM | CycloneDX 1.5, root `sable-cli@2.2.0`, 150 components / 151 nodes |
| Reproducible binary (controlled local) | `bce3226cb719ca6e4a0e7b2ccb24f5af3e3e23b4413e3cfb408a171ccf0f1b02` — **2,162,688 B** |
| age 1.4 interop | both directions, six boundary sizes + two recipients, verified locally |
| Memory (32 MiB Job Object, 256 MiB) | encrypt peak 7.4 MiB / decrypt 24.2 MiB, round-trip match |
| Benchmark (best observed, one machine) | encrypt 900.8 / 941.9 / 1003.4 MiB/s at 64/128/1024 MiB (~82 / 80.5 / 79.9% of age); decrypt 572.7 / 705.2 / 846.0 MiB/s (~52 / 58 / 63% of age); noisy, target not reliably met |
| Builds | Linux x86_64/ARM64, macOS arm64/Intel, Windows x64 MSVC/GNU, Windows ARM64 |

No independent security audit or external testing.

## 3. Assets

Seven platform ZIPs (`linux-x86_64-gnu`, `linux-aarch64-gnu`, `macos-native`,
`macos-x86_64`, `windows-x86_64-msvc`, `windows-x86_64-gnu`, `windows-aarch64-msvc`),
six manifests + `RELEASE_MANIFEST.json`, `sbom.cdx.json`, `SHA256SUMS`.
crates.io: `sable-cli` 2.2.0. Homebrew tap updated to 2.2.0.
Winget: the 2.1.1 manifest PR (microsoft/winget-pkgs#519258) was in validation;
a 2.2.0 manifest update follows after it.

## 4. Limits / not delivered

- Performance target (80% of age 1.4) is **not reliably met**, especially decrypt;
  thread scaling on the reference Windows VM is modest and measurements are noisy.
- age bridge is classical X25519 only; **no age1pq1/PQ, scrypt, SSH age recipients,
  plugins, armor or OpenPGP**; no Sable sender signature in age files.
- SSH `-R` remains classical-only (X25519, no ML-KEM).
- Still no KMS/HSM/TPM, ssh-agent hardware integration, key escrow/recovery service,
  v3 format (metadata privacy, forward secrecy, anti-replay, key commitment),
  code signing/notarization, or production GUI.
- `SLSA` attestation is a release-file attestation, not a reproducible-build or
  code-signing claim. No independent audit or external test.
- The build-time attestation and signing steps remain follow-up work.

## 5. Credits and links

Team Lead: Edipcm. Community support and feedback: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. See [CREDITS](../CREDITS.en.md).

- [README](../README.md) · [age interop](../docs/AGE_INTEROP.en.md) · [Key management](../docs/KEY_MANAGEMENT.en.md)
- [Provenance](../docs/PROVENANCE.en.md) · [Benchmark](../docs/BENCHMARK.en.md) · [Status](../docs/STATUS.en.md)
- [v2.1.1 release notes](RELEASE_NOTES_v2.1.1.en.md) · [All release notes](README.en.md)
