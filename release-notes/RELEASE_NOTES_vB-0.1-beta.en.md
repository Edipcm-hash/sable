# Sable vB-0.1 Beta (Mordecai) — BETA release notes

> [Türkçe](RELEASE_NOTES_vB-0.1-beta.md) | **English**

**Date:** 20 December 2026
**Tag:** `vB-0.1-beta`
**Cargo version:** `0.1.0-beta.1`
**Status:** **BETA — not independently audited, do not use in production.**

The first release of the beta train after the alpha series. The wire format, identity
format and cryptographic construction are unchanged; this release brings a performance
path, the independent Sable Lab repository and the beta release-name convention.

## 1. Beta version train and naming

- Visible version: `vB-0.1 Beta`; git tag: `vB-0.1-beta`; Cargo: `0.1.0-beta.1`.
- Next train: `vB-0.2 Beta` … `vB-0.9 Beta` (same visible-name/tag/Cargo mapping).
- vB-0.1 Beta character: **Mordecai** (Regular Show).
- Previous alpha releases and names (v0.1 Finn the Human … v0.9 Bubbles) are preserved.
- Nicknames are fan-chosen; no affiliation with or endorsement by Cartoon Network or
  Warner Bros. Discovery is implied.

## 2. Performance: in-place AEAD and buffer reuse

- `encrypt_with_rng`: instead of allocating a new ciphertext `Vec` per chunk, uses
  `encrypt_in_place_detached` with a buffer reused across chunks.
- `decrypt_with_info`: reads ciphertext into a reused buffer, decrypts in place with
  `decrypt_in_place_detached`, copies plaintext into the locked output buffer and
  `zeroize`s the temporary plaintext.
- `verify_signature`: reuses its ciphertext buffer across chunks.
- New `examples/transform_bench.rs`: in-memory encrypt/decrypt throughput probe
  (`cargo run --release --example transform_bench -- 4 32`). It excludes filesystem and
  CLI overhead and is not a formal benchmark suite.

### Measurement

Same Windows x64 GNU machine, release profile, median of 4 iterations after warm-up.
Values are approximate MiB/s from a single noisy smoke run.

| Size | v0.9 alpha encrypt | vB-0.1 encrypt | v0.9 alpha decrypt | vB-0.1 decrypt |
|---|---:|---:|---:|---:|
| 32 MiB | ~1,630 | ~1,720 | ~797 | ~1,084 |
| 4 MiB | ~1,336 | ~1,760 | ~436 | ~794–1,285 (high variance) |

Interpretation: at 32 MiB, encrypt improved about 6% and decrypt about 36%; the 4 MiB
measurements are noisier. Numbers vary across machines/compilers. Correctness is
protected by the existing round-trip/signature/ACVP tests; no new behavior is added.

## 3. Sable Lab is now a separate repository

- New independent repository: <https://github.com/Edipcm-hash/sable-lab>
- The `lab/` subtree was moved with git history to the separate repository and removed
  completely from this main repository.
- The Lab repository has its own README, CI (fmt, clippy, tests, Python reference,
  link check) and release notes.
- SL-128 and other research documents remain experimental; they make no security claim.
  The Sable library/CLI does not depend on Lab code, and the main repository CI no longer
  runs Lab tests.
- Lab is released in sync with this version as **`sable-lab vB-0.1-beta` (Mordecai)**:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.1-beta>
- The Sable Lab `sl128` crate version (0.2.0) and SL-128 v0.2 design are unchanged; this
  is a repository/CI/release boundary.
- All Lab document links in the main repository now point to the new repository.

## 4. Tests and verification status

| Check | Result |
|---|---|
| Production tests (Sable) | **35 on Windows, 36 on Unix** (11 unit; unchanged) |
| ACVP vectors | **115 cases** |
| Sable Lab tests | **14/14** (in the independent sable-lab CI) |
| Clippy (`-D warnings`) / fmt | Sable and Lab clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| `scripts/check_reproducible.py` | two release builds byte-identical (controlled environment) |
| GitHub CI (Sable) | test, audit, deny, reproducible (Lab steps removed) |
| GitHub CI (sable-lab) | fmt, clippy, tests, Python reference, link check |
| Independent verification | [docs/research/independent-verification-vB-0.1.en.md](../docs/research/independent-verification-vB-0.1.en.md) |

## 5. Compatibility and dependencies

- Wire format, identity format and cryptographic construction are the same as
  v0.9.0-alpha.1.
- Apart from the version label/Cargo version, user commands and output contracts are
  unchanged; the CLI warning now says `BETA`.
- No new normal or dev dependencies; the `sbom.cdx.json` root is `0.1.0-beta.1`
  (CycloneDX 1.5, 139 components, 140 dependency nodes).
- Sable Lab is no longer part of this repository; it lives in the separate `sable-lab`
  repository.

## 6. Known limitations

- **BETA; no independent audit.** The beta label is a release-train name, not a security
  certification.
- Performance numbers are approximate, noisy and single-machine; not a formal benchmark
  or cross-platform guarantee.
- `sable verify` verifies only the signature transcript; it does not prove AEAD
  validity, content decryptability, key ownership or freshness.
- `inspect --json` and human-readable `inspect` do not verify signatures;
  `signature_verified` is always `false`.
- Reproducibility was verified only in a controlled same environment; there is no signed
  release or cross-environment guarantee.
- No comprehensive side-channel measurement, masking review or independent evaluation.
- Memory locking is limited to short-lived buffers and best-effort; no Windows
  ACL/DPAPI/TPM/HSM or long-lived key locking.
- No comprehensive libFuzzer campaign; five targets and a smoke job exist.
- Character names are release nicknames only; they make no technical or security claim.

## 7. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md) / [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [examples/transform_bench.rs](../examples/transform_bench.rs)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab](https://github.com/Edipcm-hash/sable-lab) / [Lab vB-0.1-beta release notes](https://github.com/Edipcm-hash/sable-lab/blob/main/RELEASE_NOTES_vB-0.1-beta.en.md)
- [Core independent verification report](../docs/research/independent-verification-vB-0.1.en.md)

**This software is provided as-is; no express or implied warranty is given.**
