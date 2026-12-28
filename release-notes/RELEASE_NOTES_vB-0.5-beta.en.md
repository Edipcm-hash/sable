# Sable vB-0.5 Beta (Courage) — BETA release notes

> [Türkçe](RELEASE_NOTES_vB-0.5-beta.md) | **English**

**Date:** 21 December 2026
**Tag:** `vB-0.5-beta`
**Cargo version:** `0.5.0-beta.1`
**Status:** **BETA — not independently audited, do not use in production.**

The fifth beta release. The wire format, identity format, cryptographic construction
and CLI behavior are unchanged. This starts the **robustness and fuzz depth** step of
the v1.0 roadmap: a new fuzz target aimed at valid signed containers and an extension
of the deterministic regression net to the signature path.

## 1. Fuzz depth: the `valid_mutations` target

- New [`fuzz/fuzz_targets/valid_mutations.rs`](../fuzz/fuzz_targets/valid_mutations.rs):
  - Generates a valid signed v2 container and recipient identity once per process.
  - Applies the fuzz input as **XOR mutations** over those valid bytes.
  - Runs `inspect`, `verify_signature` and `decrypt_with_info` on the same input.
  - Aims to reach post-header/KEM/AEAD parsing paths that fully random input rarely
    gets past.
- The fuzz smoke workflow now runs **six** targets: `inspect`, `decrypt`,
  `public_keys`, `identity`, `verify`, `valid_mutations`.
- The fuzz READMEs (TR/EN) document the new target and local run command. The targets
  were compile-checked on Windows GNU with `cargo check --manifest-path fuzz/Cargo.toml
  --offline --locked --bins`; libFuzzer itself cannot link on Windows GNU, so a real
  coverage-guided run needs Linux/macOS or the CI smoke.
- A comprehensive/long fuzz campaign still does not exist; this target is a step to
  deepen coverage, not a campaign claim.

## 2. Deterministic robustness net

- [`tests/robustness.rs`](../tests/robustness.rs): the mutated and random-input loops
  now call `verify_signature` in addition to `inspect` and `decrypt_with_info`. The same
  input set also exercises the signature parsing/verification path.
- Test count unchanged: **37 on Windows, 38 on Unix** (12 unit + 1 deterministic KAT;
  Unix-only permission test included). Test Me smoke: **43 checks**.

## 3. Sable Lab vB-0.5

- New `sl128::decrypt_block_reduced_with_schedule(cipher, &schedule, rounds)` API;
  `decrypt_block_reduced` uses it. For reduced rounds, the `expand_key` result can be
  reused for scheduled decryption.
- Added a regression test across 64 random blocks × 10 round values
  (0,1,2,3,4,7,8,16,31,32) comparing scheduled and one-shot decryption equivalence.
- Lab test count **16** (7 library + 9 integration); `sl128` crate version **0.2.2**.
  SL-128 v0.2 design and KAT vectors are unchanged.
- The Lab release is published in sync with the same `vB-0.5-beta` tag:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.5-beta>

## 4. Release name

- vB-0.5 Beta character: **Courage** (Courage the Cowardly Dog).
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby),
  vB-0.3 (Darwin Watterson), vB-0.4 (Benson) and vB-0.5 (Courage) names are preserved.
- Nicknames are fan-chosen; no affiliation with or endorsement by Cartoon Network or
  Warner Bros. Discovery is implied.

## 5. Tests and verification status

| Check | Result |
|---|---|
| Production tests (Sable Rust) | **37 on Windows, 38 on Unix** (12 unit + 1 deterministic KAT; Unix-only permission test included) |
| Test Me smoke | **43 checks** (`scripts/test_me.py`) |
| ACVP vectors | **115 cases** |
| Sable Lab tests | **16/16** (7 library + 9 integration); Python reference 9/9 |
| Fuzz targets | Six: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations`; Windows GNU `cargo check --bins` passed |
| Clippy (`-D warnings`) / fmt | Sable and Lab clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| `scripts/check_reproducible.py` | two release builds byte-identical (controlled environment) |
| GitHub CI (Sable) | test, audit, deny, reproducible |
| GitHub CI (sable-lab) | fmt, clippy, tests, Python reference, link check |
| Independent verification | [docs/research/independent-verification-vB-0.5.en.md](../docs/research/independent-verification-vB-0.5.en.md) |

## 6. Compatibility and dependencies

- Wire format, identity format and cryptographic construction are the same as vB-0.4
  Beta.
- No new normal or dev dependencies; the `sbom.cdx.json` root is `0.5.0-beta.1`
  (CycloneDX 1.5, 139 components, 140 dependency nodes).
- Test counts (Sable Rust 37/38, Test Me 43) unchanged; Lab 15 → **16**.
- `verify_signature`, JSON outputs, deterministic KATs, fuzz targets, `cargo deny`,
  SBOM drift and the `reproducible` CI job remain.

## 7. Known limitations

- **BETA; no independent audit.** The beta label is a release-train name, not a security
  certification.
- The new fuzz target helps deepen coverage; no comprehensive or long-running fuzz
  campaign is claimed. Fuzz smoke and coverage-guided fuzzing remain limited.
- The Test Me script is a narrow black-box smoke test, not a security audit.
- v1.0 Stable Untested is only a roadmap; "Untested" explicitly states no independent
  external testing has been done.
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

## 8. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.en.md](README.en.md) / [release-notes/README.md](README.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/TEST_ME.en.md](../docs/TEST_ME.en.md) / [docs/TEST_ME.md](../docs/TEST_ME.md)
- [docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md) /
  [Turkish](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md)
- [fuzz/README.md](../fuzz/README.md) / [fuzz/README.tr.md](../fuzz/README.tr.md)
- [fuzz/fuzz_targets/valid_mutations.rs](../fuzz/fuzz_targets/valid_mutations.rs)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.5-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.5-beta)
- [Independent verification report](../docs/research/independent-verification-vB-0.5.en.md)

**This software is provided as-is; no express or implied warranty is given.**
