# Sable v1.5 Format-Frozen, Unaudited (Cyborg) — release notes

> [Türkçe](RELEASE_NOTES_v1.5.md) | **English**

**Date:** 27 December 2026
**Tag:** `v1.5.0`
**Cargo version:** `1.5.0`
**Status:** **Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**

The third release of the roadmap without independent testing: **Interop & Decision
Groundwork**. There is no new cryptographic feature or wire-format change in this
release; the interoperability decision and measurement baseline are documented. The
v1.4 `doctor`, `quickstart`, trust store and `--trusted` flows are preserved.

## 0. Release name

- Nickname: **Cyborg** (Teen Titans).
- Fan-chosen; no affiliation with or endorsement by DC Comics or Warner Bros. Discovery
  is implied.
- Previous names: v1.4 **Starfire**, v1.3 **Raven**, v1.2 **Buttercup**, v1.1 **Blossom**.

## 1. New document: interoperability decision

[docs/INTEROP.en.md](../docs/INTEROP.en.md) / [Türkçe](../docs/INTEROP.md):

- **RFC 9980 mapping:** Sable's KEM (X25519 + ML-KEM-768), signature (Ed25519 + ML-DSA-65)
  and AES-256-GCM choices use the same components as RFC 9980's mandatory profile, but
  Sable's custom envelope is **not compatible** with OpenPGP clients.
- **age 1.4 mapping:** shared hybrid PQ KEM; differences are AEAD (AES-GCM vs
  ChaCha20-Poly1305), KDF (Argon2id vs scrypt), embedded signature (absent in age) and
  format/specification.
- **Decision:** no direct file interoperability with age or OpenPGP/RFC 9980 in v1.5;
  a full bridge requires a new format/application surface and is **deferred**. We do not
  say "age-compatible" or "OpenPGP-compatible" without official test-vector verification.
- **SAFE:** similar-design IETF draft; no mature implementation, not built in this period.

## 2. New document: indicative benchmark

[docs/BENCHMARK.en.md](../docs/BENCHMARK.en.md) / [Türkçe](../docs/BENCHMARK.md):

- `examples/transform_bench.rs` on this development machine: 4 MiB **876.9 MiB/s**
  encrypt / **873.2 MiB/s** decrypt; 32 MiB **895.0 / 886.4 MiB/s**.
- This is **not end-to-end** (KEM, signature, Argon2id, file I/O and CLI are excluded)
  and **not a competitor comparison** (age/jfcrypt/fcrypt/pqfe/pqcrypt were not measured).
- The roadmap target "80% of age at 1 GiB" is not verified by this measurement; the
  comparative measurement remains a separate open task.

## 3. Status and scope

There is **no new CLI command** in this release; `trust`, `doctor`, `quickstart` and
`--trusted` continue from v1.4. Test Me **v6** (86 checks) only updates the version
expectation. KMS/HSM, hardware keys, a GUI prototype and the full benchmark comparison
were **not implemented** in this period; they are inputs/deferred items for the v1.6
decision release.

- **Completed:** INTEROP decision note, BENCHMARK baseline, v1.5 release.
- **Deferred:** age/OpenPGP bridge, KMS/HSM, GUI, parallel streaming, 10 GiB tests,
  metadata privacy/key commitment (v3 research).

## 4. Verification summary

| Check | Result |
|---|---|
| Sable Rust tests | **67 Windows / 69 Unix** (unchanged) |
| Test Me v6 | **86 checks** PASS |
| ACVP | **115 cases** (unchanged) |
| SBOM | CycloneDX 1.5, root `sable@1.5.0`, **140 components / 141 nodes** |
| Reproducible binary (this environment) | `0cb459808d36900bd4ee7b1531b71e0bbf1f13cfa29de50d705c38c7900171e0` — **1,550,336 B** |
| Formal | 7 SMT obligations (model-level, unchanged) |
| Fuzz | 7 targets; multi-OS workflow; no new change |
| Independent audit/external testing | **Not performed (out of scope)** |

## 5. Known limits

- No independent audit, external testing, certification, code signing/SLSA provenance.
- Only the Windows x86_64 GNU artifact is published.
- No age/OpenPGP compatibility; the trust store is a fingerprint list only.
- Benchmark is single-run, in-memory and competitor-free; not a performance claim.
- No KMS/HSM, GUI, hardware keys, parallel streaming or metadata privacy.
- No absolute guarantee for OS/allocator/compiler/dependency copies or aarch64
  GHASH/Polyval zeroize; no masking/DPA resistance.

## 6. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [docs/INTEROP.en.md](../docs/INTEROP.en.md) / [Türkçe](../docs/INTEROP.md)
- [docs/BENCHMARK.en.md](../docs/BENCHMARK.en.md) / [Türkçe](../docs/BENCHMARK.md)
- [ROADMAP_NEXT.en.md](../docs/ROADMAP_NEXT.en.md) / [Türkçe](../docs/ROADMAP_NEXT.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Türkçe](../CHANGELOG.md#turkce)
- [v1.4 release notes](RELEASE_NOTES_v1.4.en.md) / [Türkçe](RELEASE_NOTES_v1.4.md)

**This software is provided as-is under the terms of MIT OR Apache-2.0.**
