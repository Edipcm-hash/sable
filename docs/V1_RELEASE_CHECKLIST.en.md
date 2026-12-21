# v1.0 Stable Untested — entry gate and release checklist

> [Türkçe](V1_RELEASE_CHECKLIST.md) | **English**

**Release:** `Sable v1.0 Stable Untested` · Cargo `1.0.0` · tag `v1.0.0`
**Status:** formats/APIs frozen, **not externally tested and not independently audited**;
do not use in production.

This document records the evidence for the post-vB-0.9 v1.0 entry gate and the final
release steps. "Stable" is a format/API compatibility and release-discipline target, not
a security certificate.

## 1. Scope and freeze

- [x] vB-0.1–vB-0.9 beta exit criteria are complete; no new command, wire format,
  identity format, primitive or JSON field was added for v1.0. Wire v1/v2, identity
  v1/v2 and the CLI JSON contract were freeze candidates since vB-0.8; they are
  **frozen in v1.0**.
- [x] v1.0 changes: performance optimizations removing per-chunk locked-buffer
  allocation/copies and doing AEAD in place in locked buffers; rejecting directory/
  symlink outputs with `--force`; no-clobber key writers; explicit ownership and
  zeroization of Argon2id working blocks plus AES round-key zeroization via `zeroize`
  features; release packaging/checksum, SBOM validation, reproducibility and test
  hardening.
- [x] Detailed compatibility matrix: [COMPATIBILITY.en.md](COMPATIBILITY.en.md) /
  [Türkçe](COMPATIBILITY.md). JSON contract: [JSON_CONTRACT.en.md](JSON_CONTRACT.en.md) /
  [Türkçe](JSON_CONTRACT.md).

## 2. Local verification

- [x] Windows tests: **38 tests** (12 unit + 5 ACVP + 4 CLI + 2 robustness + 9
  end-to-end + 3 signed container + 1 deterministic KAT + 1 JSON contract + 1 doc);
  39 on Unix (includes Unix-only permission test). `cargo test --doc` 1/1.
- [x] `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, Linux target
  `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline`,
  `cargo deny check` clean (12 duplicate warnings).
- [x] ACVP **115 cases**; deterministic KATs; JSON contract test; Test Me v2
  **43 checks** PASS.
- [x] SBOM: CycloneDX 1.5, root `sable@1.0.0`, **139 components / 140 nodes**, structural
  + official schema validation; root-only/malformed-type/unreachable graph rejection was
  checked manually.
- [x] Reproducible build: both builds are
  `a14bdafe0e8c91027d1d92439b012153971ab05b73c665408b04bf32dbb80485`,
  **1,379,840 bytes** (controlled same machine/toolchain).
- [x] v1.0 performance note and raw A/B evidence:
  [v1.0-performance-notes.en.md](research/v1.0-performance-notes.en.md) /
  [Türkçe](research/v1.0-performance-notes.md). Across 7 alternating process pairs at
  1–32 MiB: encrypt +3.5–10.1%; decrypt +33.3–135.3% (in-memory, one machine).
- [x] Security-review findings addressed: directory output, CRLF checksums, memory
  claims, packaging consistency, SBOM graph, key-generation race; details and remaining
  risks are in the release notes. **No known critical/high open issue** (project-internal
  review, not an external audit).
- **Independent verification:** [v1.0 report](research/independent-verification-v1.0.en.md)
  / [Türkçe](research/independent-verification-v1.0.md); TR/EN report and final link scan
  are checked on release day.
- **Relative links:** must be zero missing across all documents on release day.

## 3. v1.0 entry gate

- [x] All beta exit criteria are complete; no new feature was added (only fixes,
  hardening, performance and documentation).
- [x] Windows/Unix tests, ACVP, deterministic KATs and Test Me pass.
- [x] Compatibility matrix and JSON contract are written and frozen in v1.0.
- [x] No known critical/high open issue in the project's own tests; remaining issues are
  listed by severity in the release notes (internal review, not independent audit).
- **Independent verification report and "not externally audited" warning:** recorded in
  the release note and README; TR/EN report is checked on release day.
- [x] SBOM current and schema-validated; `cargo deny` passes; lockfiles current.
- **SHA-256 record:** the controlled reproducible-build check passed; archive/SBOM/
  manifest SHA-256 values are documented by `RELEASE_MANIFEST.json` and `SHA256SUMS`
  on release day.
- [x] Release notes are under `release-notes/`; README, TEST_ME, ROADMAP, THREAT_MODEL,
  SECURITY and changelog are current.
- [x] Test Me v2 is published; GitHub issue/PR feedback channel is open.
- **Title:** `Sable v1.0 Stable Untested`; the body explicitly states "not externally
  tested; do not use in production" (verified on release day).

## 4. Known limits (still open in v1.0)

- **No license selected:** all rights reserved; a separate license decision is required
  before commercial/public use. This release does not grant a usage right.
- **No external testing/audit:** the "Stable Untested" label is not a security approval;
  there is no independent external test, audit, external measurement or certification.
- **No code signing/SLSA:** only the Windows x86_64 GNU binary is published; other
  platforms need separate builds.
- **Scope:** no long/multi-environment fuzz, SMT/formal verification, comprehensive
  side-channel/masking, expanded memory locking, Windows ACL/DPAPI/TPM/HSM.
- **Memory:** short-lived locked buffers and zeroization are best-effort; GHASH/Polyval,
  HKDF/HMAC internal state and dependency copies are outside the wipe guarantee.
- **Argon2id/performance:** measurements are one machine, one platform and the in-memory
  API.

## 5. Release-day steps

1. Clean working tree; the `v1.0.0` tag points at HEAD; tag `v1.0.0` matches Cargo `1.0.0`.
2. `python scripts/package_release.py --tag v1.0.0 --binary target/repro-a/release/sable.exe`
   → LF `SHA256SUMS`, four artifacts; `check_reproducible.py --offline --bundle-dir ...`
   verifies archive binary/SBOM/manifest and checksum consistency.
3. GitHub Actions CI and Lab CI green; the Sable release uses the normal channel
   (not prerelease), title `Sable v1.0 Stable Untested`; Lab release `v1.0.0` in sync.
4. Upload four assets; verify hashes of downloaded copies.
5. Release note and README carry the "not externally tested" warning and known limits.

This document is not a warranty, legal license or independent audit.
