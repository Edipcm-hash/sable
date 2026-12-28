# Sable vB-0.2 Beta (Rigby) — BETA release notes

> [Türkçe](RELEASE_NOTES_vB-0.2-beta.md) | **English**

**Date:** 20 December 2026
**Tag:** `vB-0.2-beta`
**Cargo version:** `0.2.0-beta.1`
**Status:** **BETA — not independently audited, do not use in production.**

The second beta release. The wire format, identity format, cryptographic construction
and CLI behavior are unchanged. This release adds **deterministic container/AEAD
known-answer tests** and a new **SL-128 throughput** example in Sable Lab.

## 1. Deterministic container known-answer (KAT) tests

- New [`tests/known_answer.rs`](../tests/known_answer.rs): a fixed SplitMix64 stream
  defined in the test makes identity, file key, nonce and KEM randomness
  byte-for-byte reproducible; no new dependency is added.
- Three golden SHA-256 digests are verified:

| Case | Container size | SHA-256 |
|---|---|---|
| unsigned, small (41 bytes) | 1,297 B | `1a2354eb35b1bf0ed586a4906ebfcd8d76da8e993fb7cb4f6b73d8cb4c9b3159` |
| unsigned, 64 KiB+1 boundary | 66,814 B | `55a86069390223fa1382e76450eeb32981882e87fe0b97e1c118c6b2c2ce64b6` |
| signed, small (41 bytes) | 6,662 B | `efbe30716b4ec224906d716a96836210c8ab91baa128b7fbdb918e3933be80b9` |

- Each case is also checked with `inspect` header version/recipient ID, `decrypt`
  round-trip, and `verify_signature` for the signed case.
- These are Sable container/framing/AEAD regression vectors; they do not replace the
  ML-KEM/ML-DSA ACVP tests (`tests/acvp.rs`, 115 cases).

## 2. Sable Lab vB-0.2

- The independent `sable-lab` repository gains `sl128/examples/throughput.rs`: a
  128-bit block encrypt/decrypt throughput smoke example (includes key-schedule
  expansion).
- Lab READMEs and `RELEASE_NOTES_vB-0.2-beta` notes were updated with the example and
  version.
- The Lab release is published in sync with the same `vB-0.2-beta` tag:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.2-beta>
- The SL-128 v0.2 design, KAT files and `sl128` crate version (0.2.0) are unchanged;
  Lab remains an experimental research track with no security claim and is independent
  of Sable.

## 3. Release name

- vB-0.2 Beta character: **Rigby** (Regular Show).
- All beta/alpha names are preserved: v0.1 (Finn the Human) … v0.9 (Bubbles),
  vB-0.1 (Mordecai), vB-0.2 (Rigby).
- Nicknames are fan-chosen; no affiliation with or endorsement by Cartoon Network or
  Warner Bros. Discovery is implied.

## 4. Tests and verification status

| Check | Result |
|---|---|
| Production tests (Sable) | **36 on Windows, 37 on Unix** (11 unit + 1 deterministic KAT test; Unix-only permission test included) |
| ACVP vectors | **115 cases** |
| Sable Lab tests | **14/14** (in independent sable-lab CI); Python reference 9/9 |
| Clippy (`-D warnings`) / fmt | Sable and Lab clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| `scripts/check_reproducible.py` | two release builds byte-identical (controlled environment) |
| GitHub CI (Sable) | test, audit, deny, reproducible |
| GitHub CI (sable-lab) | fmt, clippy, tests, Python reference, link check |
| Independent verification | [docs/research/independent-verification-vB-0.2.en.md](../docs/research/independent-verification-vB-0.2.en.md) |

## 5. Compatibility and dependencies

- Wire format, identity format and cryptographic construction are the same as
  vB-0.1 Beta.
- No new normal or dev dependencies; the `sbom.cdx.json` root is `0.2.0-beta.1`
  (CycloneDX 1.5, 139 components, 140 dependency nodes).
- `verify_signature`, JSON outputs, fuzz targets, `cargo deny`, SBOM drift and the
  `reproducible` CI job remain.

## 6. Known limitations

- **BETA; no independent audit.** The beta label is a release-train name, not a
  security certification.
- KATs are deterministic regression vectors; not a security proof or official ACVP
  certification.
- Comprehensive KATs are deterministic across platforms, but there is still no
  comprehensive fuzzing campaign or independent audit.
- `sable verify` verifies only the signature transcript; it does not prove AEAD
  validity, content decryptability, key ownership or freshness.
- Performance numbers are approximate, noisy and single-machine; not a formal benchmark
  or cross-platform guarantee.
- Reproducibility was verified only in a controlled same environment; there is no signed
  release or cross-environment guarantee.
- No comprehensive side-channel measurement, masking review or independent evaluation.
- Memory locking is limited to short-lived buffers and best-effort; no Windows
  ACL/DPAPI/TPM/HSM or long-lived key locking.

## 7. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md) / [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [tests/known_answer.rs](../tests/known_answer.rs)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.2-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.2-beta)
- [Independent verification report](../docs/research/independent-verification-vB-0.2.en.md)

**This software is provided as-is; no express or implied warranty is given.**
