# Sable vB-0.3 Beta (Darwin Watterson) — BETA release notes

> [Türkçe](RELEASE_NOTES_vB-0.3-beta.md) | **English**

**Date:** 20 December 2026
**Tag:** `vB-0.3-beta`
**Cargo version:** `0.3.0-beta.1`
**Status:** **BETA — not independently audited, do not use in production.**

The third beta release. The wire format, identity format, cryptographic construction
and CLI behavior are unchanged. This release brings **short-lived key material into
locked memory** and adds a **scheduled-decryption API** to Sable Lab.

## 1. Memory hardening: locking CEK/KEK with LockedKey

- The locked-memory type in `src/mem.rs` is generalised as `LockedBytes<N>`:
  - `LockedBuffer`: 64 KiB usable payload; remains the chunk plaintext and
    identity-secret serialization buffer.
  - `LockedKey`: 4 KiB usable payload (16 KiB aligned allocation); the transient
    **content encryption key (CEK)** and **key-encryption key (KEK)** now live here.
- These buffers are 16 KiB aligned and best-effort locked with `mlock`/`VirtualLock`;
`zeroize` still applies if locking is refused. Drop zeroizes the usable payload before
releasing the lock; alignment padding is unused and carries no secret.
- CEK/KEK are no longer only `Zeroizing` heap arrays; page-aligned locked memory now
  covers these short-lived keys on the encryption and decryption hot paths.
- A new unit test covers `LockedKey` usage. Scope limits: long-lived
  `Identity`/`SigningIdentity` objects, Argon2id working memory, `shared_x`/`shared_ml`
  and `ikm` remain `Zeroizing`/library-managed; there is no Windows ACL/DPAPI/TPM/HSM
  integration.

### Performance check

Same Windows x64 GNU machine, release profile, `examples/transform_bench.rs`, 4/32 MiB,
median of 4 iterations, 3 serial runs. At 32 MiB encrypt ≈1.704–1.742 MiB/s, decrypt
≈1.068–1.149 MiB/s; within run noise of vB-0.2's ≈1.71/1.08 MiB/s. No measurable
regression from the locked key allocations was observed; this is not a formal benchmark
or cross-platform guarantee.

## 2. Sable Lab vB-0.3

- Added `sl128::decrypt_block_with_schedule(cipher, &schedule)`; `decrypt_block` now
  calls it. Decrypting many blocks under one key can reuse key-schedule expansion.
- `sl128/examples/throughput.rs` now reports one-shot (key-schedule expansion per call)
  and precomputed-schedule measurements together.
- `sl128` crate version **0.2.1**; the SL-128 v0.2 design, KAT files and 9 vectors are
  unchanged. The KAT test also verifies scheduled decryption; the test count remains 14.
- The Lab release is published in sync with the same `vB-0.3-beta` tag:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.3-beta>
- Lab is an independent research track; it makes no security claim and is not used by
  production Sable code.

## 3. Release name

- vB-0.3 Beta character: **Darwin Watterson** (The Amazing World of Gumball).
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby) and
  vB-0.3 (Darwin Watterson) names are preserved.
- Nicknames are fan-chosen; no affiliation with or endorsement by Cartoon Network or
  Warner Bros. Discovery is implied.

## 4. Tests and verification status

| Check | Result |
|---|---|
| Production tests (Sable) | **37 on Windows, 38 on Unix** (12 unit + 1 deterministic KAT test; Unix-only permission test included) |
| ACVP vectors | **115 cases** |
| Sable Lab tests | **14/14** (in independent sable-lab CI); Python reference 9/9 |
| Clippy (`-D warnings`) / fmt | Sable and Lab clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| `scripts/check_reproducible.py` | two release builds byte-identical (controlled environment) |
| GitHub CI (Sable) | test, audit, deny, reproducible |
| GitHub CI (sable-lab) | fmt, clippy, tests, Python reference, link check |
| Independent verification | [docs/research/independent-verification-vB-0.3.en.md](../docs/research/independent-verification-vB-0.3.en.md) |

## 5. Compatibility and dependencies

- Wire format, identity format and cryptographic construction are the same as
  vB-0.2 Beta.
- No new normal or dev dependencies; the `sbom.cdx.json` root is `0.3.0-beta.1`
  (CycloneDX 1.5, 139 components, 140 dependency nodes).
- `verify_signature`, JSON outputs, deterministic KATs, fuzz targets, `cargo deny`,
  SBOM drift and the `reproducible` CI job remain.

## 6. Known limitations

- **BETA; no independent audit.** The beta label is a release-train name, not a
  security certification.
- `LockedKey` extends coverage only to transient CEK/KEK; long-lived keys, Argon2id
  memory, shared-secret/IKM intermediates and dependency copies are not locked.
  Hibernation, core dumps and privileged memory access are out of scope.
- Locking may fail (`mlock`/`VirtualLock` is best-effort); in that case the guarantee
  relied upon is `zeroize`.
- KATs are deterministic regression vectors; not a security proof or official ACVP
  certification.
- `sable verify` verifies only the signature transcript; it does not prove AEAD
  validity, content decryptability, key ownership or freshness.
- Performance numbers are approximate, noisy and single-machine; not a formal benchmark
  or cross-platform guarantee.
- Reproducibility was verified only in a controlled same environment; there is no signed
  release or cross-environment guarantee.
- No comprehensive side-channel measurement, masking review or independent evaluation;
  DudeCT probes are exploratory.
- No comprehensive libFuzzer campaign; five targets and a smoke job exist.

## 7. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md) / [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [src/mem.rs](../src/mem.rs) / [src/container.rs](../src/container.rs)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.3-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.3-beta)
- [Independent verification report](../docs/research/independent-verification-vB-0.3.en.md)

**This software is provided as-is; no express or implied warranty is given.**
