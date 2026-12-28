# Sable vB-0.4 Beta (Benson) — BETA release notes

> [Türkçe](RELEASE_NOTES_vB-0.4-beta.md) | **English**

**Date:** 20 December 2026
**Tag:** `vB-0.4-beta`
**Cargo version:** `0.4.0-beta.1`
**Status:** **BETA — not independently audited, do not use in production.**

The fourth beta release. The wire format, identity format, cryptographic construction
and CLI behavior are unchanged. This release brings the **Test Me** external evaluation
entry point, the **v1.0 Stable Untested** roadmap, and a single folder for all release
notes.

## 1. Release notes now live in one folder

- All release notes were moved to [`release-notes/`](README.en.md); the repository root is
  cleaner.
- Bilingual index: [`release-notes/README.en.md`](README.en.md) /
  [`release-notes/README.md`](README.md).
- The previous 24 notes plus this release's two notes now share one layout; all
  relative links were updated for the new depth. Root README and CHANGELOG links point
  to the new path.
- The same layout was applied to the Sable Lab repository.

## 2. Test Me: an entry point for external evaluators

- New [`docs/TEST_ME.en.md`](../docs/TEST_ME.en.md) / [`docs/TEST_ME.md`](../docs/TEST_ME.md):
  an evaluation roadmap at levels L0–L7 for people who want to try Sable in their own
  environment, attempt to break it, or report on it — functional checklist, robustness
  ideas, good-report format and known limits.
- New [`scripts/test_me.py`](../scripts/test_me.py): a black-box smoke script using only
  the standard library. In a disposable directory with synthetic data it performs
  **43 checks**: two keygens, signed v2 encrypt/decrypt of 70,000 bytes crossing the
  64 KiB chunk boundary, JSON verification/inspection, wrong recipient/password/pinned
  signer rejection, body/signature tampering, unsigned v1 path, overwrite protection
  and identity metadata.
- Usage: `cargo build --release --locked --offline` then
  `python scripts/test_me.py --binary target/release/sable.exe` (on Unix `sable`).
- This is a **functional smoke test**; it is not an independent security audit, fuzz
  campaign or side-channel proof. Use synthetic/expendable data in an isolated
  environment, never real secrets.

## 3. v1.0 Stable Untested roadmap

- New [`docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md`](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md) /
  [Turkish](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md).
- The intended roadmap **after vB-0.9 Beta**: vB-0.5 robustness/fuzzing, vB-0.6 supply
  chain/releases, vB-0.7 side channels/memory, vB-0.8 API/format freeze candidate,
  vB-0.9 release candidate.
- **Stable** means the goal of freezing format/API/release discipline; **Untested**
  means no independent external evaluation/audit has been done. No "audited", "safe"
  or "production-ready" claim will be made without external testing; the `Untested`
  title and "do not use in production" warning remain.
- The roadmap contains an entry gate, release-day checklist, risk/stop conditions and
  post-v1.0 evaluation steps.

## 4. Sable Lab vB-0.4

- `sl128/tests/sl128.rs`: added a random-block regression test for the scheduled API
  (`scheduled_api_matches_one_shot_across_random_blocks`). Across 256 random blocks it
  compares `encrypt_block_with_schedule`/`decrypt_block_with_schedule` results with the
  one-shot API.
- Lab test count **15** (7 library + 8 integration); KAT 9/9 and Python reference 9/9.
  Lab release notes also moved into `release-notes/`; an index was added.
- `sl128` crate version 0.2.1 and the SL-128 v0.2 design are unchanged.
- The Lab release is published in sync with the same `vB-0.4-beta` tag:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.4-beta>

## 5. Release name

- vB-0.4 Beta character: **Benson** (Regular Show).
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby),
  vB-0.3 (Darwin Watterson) and vB-0.4 (Benson) names are preserved.
- Nicknames are fan-chosen; no affiliation with or endorsement by Cartoon Network or
  Warner Bros. Discovery is implied.

## 6. Tests and verification status

| Check | Result |
|---|---|
| Production tests (Sable Rust) | **37 on Windows, 38 on Unix** (12 unit + 1 deterministic KAT test; Unix-only permission test included); unchanged in this release |
| Test Me smoke | **43 checks** (`scripts/test_me.py`) |
| ACVP vectors | **115 cases** |
| Sable Lab tests | **15/15** (7 library + 8 integration); Python reference 9/9 |
| Clippy (`-D warnings`) / fmt | Sable and Lab clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| `scripts/check_reproducible.py` | two release builds byte-identical (controlled environment) |
| GitHub CI (Sable) | test, audit, deny, reproducible |
| GitHub CI (sable-lab) | fmt, clippy, tests, Python reference, link check |
| Independent verification | [docs/research/independent-verification-vB-0.4.en.md](../docs/research/independent-verification-vB-0.4.en.md) |

## 7. Compatibility and dependencies

- Wire format, identity format and cryptographic construction are the same as vB-0.3
  Beta.
- No new normal or dev dependencies; the `sbom.cdx.json` root is `0.4.0-beta.1`
  (CycloneDX 1.5, 139 components, 140 dependency nodes).
- Rust test count is unchanged; the Test Me script uses only the Python standard
  library.
- `verify_signature`, JSON outputs, deterministic KATs, fuzz targets, `cargo deny`,
  SBOM drift and the `reproducible` CI job remain.

## 8. Known limitations

- **BETA; no independent audit.** The beta label is a release-train name, not a security
  certification.
- The Test Me script is a narrow black-box smoke test, not a security audit. Do not run
  it with real secrets or production keys.
- v1.0 Stable Untested is not a release yet; it is only a roadmap. The "Untested"
  label explicitly states that no independent external testing has been done.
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
- `LockedKey` covers only transient CEK/KEK; long-lived keys, Argon2id memory and
  shared-secret/IKM buffers are not locked. Locking is best-effort.

## 9. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.en.md](README.en.md) / [release-notes/README.md](README.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/TEST_ME.en.md](../docs/TEST_ME.en.md) / [docs/TEST_ME.md](../docs/TEST_ME.md)
- [docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md) /
  [Turkish](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md)
- [scripts/test_me.py](../scripts/test_me.py)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md) / [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.4-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.4-beta)
- [Independent verification report](../docs/research/independent-verification-vB-0.4.en.md)

**This software is provided as-is; no express or implied warranty is given.**
