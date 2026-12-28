# Sable vB-0.8 Beta (Edd) — BETA release notes

> [Türkçe](RELEASE_NOTES_vB-0.8-beta.md) | **English**

**Date:** 21 December 2026
**Tag:** `vB-0.8-beta`
**Cargo version:** `0.8.0-beta.1`
**Status:** **BETA — not independently audited, do not use in production.**

The eighth beta release. The wire format, identity format, cryptographic construction
and CLI behavior are unchanged. This is the **API/format freeze candidate** step of the
v1.0 roadmap: JSON contract, compatibility matrix, a new contract test and Test Me v2.

## 1. API/format freeze candidate

- New [`docs/JSON_CONTRACT.en.md`](../docs/JSON_CONTRACT.en.md) /
  [`Türkçe`](../docs/JSON_CONTRACT.md):
  - Exact field sets, types, hex lengths and meanings for `inspect --json`,
    `verify --json`, `identity --json`.
  - Failure behavior: non-zero exit, stderr explanation, no success JSON on stdout.
  - `inspect` does not verify signatures (`signature_verified` is always `false`);
    `verify` verifies only the signature transcript.
- New [`docs/COMPATIBILITY.en.md`](../docs/COMPATIBILITY.en.md) /
  [`Türkçe`](../docs/COMPATIBILITY.md): freeze-candidate matrix for container v1/v2,
  identity v1/v2, `.sdrpub`/`.sigpub` text, CLI JSON contract and versioning.
- New [`tests/json_contract.rs`](../tests/json_contract.rs): verifies the field-name
  set, JSON types, hex lengths and the empty-stdout / non-empty-stderr contract of
  `verify --json` on a corrupt container. Test count is now **38 on Windows, 39 on
  Unix** (12 unit + 1 KAT + 1 JSON contract + others).
- [`scripts/test_me.py`](../scripts/test_me.py) **Test Me v2**: 43 checks unchanged;
  exact JSON key sets, types, hex lengths and failure stdout-empty/stderr-present
  contract added.

## 2. Sable Lab vB-0.8

- `sl128/tests/sl128.rs`: `key_schedule_is_deterministic_and_has_round_keys` test; it
  verifies two `expand_key` calls return the same result and `round_keys` length is 32.
- Lab test count **19** (7 library + 12 integration); Python reference 9/9. The `sl128`
  crate version 0.2.2 and SL-128 v0.2 design are unchanged.
- The Lab release is published in sync with the same `vB-0.8-beta` tag:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.8-beta>

## 3. Release name

- vB-0.8 Beta character: **Edd** ("Double D", Ed, Edd n Eddy).
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby),
  vB-0.3 (Darwin Watterson), vB-0.4 (Benson), vB-0.5 (Courage), vB-0.6 (Bloo),
  vB-0.7 (Ed) and vB-0.8 (Edd) names are preserved.
- Nicknames are fan-chosen; no affiliation with or endorsement by Cartoon Network or
  Warner Bros. Discovery is implied.

## 4. Tests and verification status

| Check | Result |
|---|---|
| Production tests (Sable Rust) | **38 on Windows, 39 on Unix** (12 unit + 5 ACVP + 4 CLI + 2 robustness + 9 end-to-end + 3 signed container + 1 deterministic KAT + 1 JSON contract + 1 documentation; Unix-only permission test included) |
| Test Me v2 smoke | **43 checks** (`scripts/test_me.py`; exact JSON key sets/types/hex and failure output) |
| ACVP vectors | **115 cases** |
| Sable Lab tests | **19/19** (7 library + 12 integration); Python reference 9/9 |
| JSON/compatibility | `JSON_CONTRACT` + `COMPATIBILITY` freeze candidates; new contract test passed |
| SBOM | CycloneDX 1.5; 139 components / 140 nodes; structural + schema validation; root `0.8.0-beta.1` |
| Packaging | `sable-vB-0.8-beta-windows-x86_64-gnu.zip`, `RELEASE_MANIFEST.json`, `SHA256SUMS`, SBOM (with the release) |
| Fuzz targets | Six: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations` |
| Clippy (`-D warnings`) / fmt | Sable and Lab clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| `scripts/check_reproducible.py` | two release builds byte-identical (controlled environment) |
| GitHub CI (Sable) | test, audit, deny, reproducible, windows-test; SBOM schema/packaging smoke |
| GitHub CI (sable-lab) | fmt, clippy, tests, Python reference, link check |
| Independent verification | [docs/research/independent-verification-vB-0.8.en.md](../docs/research/independent-verification-vB-0.8.en.md) |

## 5. Compatibility and dependencies

- Wire format, identity format and cryptographic construction are the same as vB-0.7
  Beta.
- No new normal or dev dependencies; the `sbom.cdx.json` root is `0.8.0-beta.1`
  (CycloneDX 1.5, 139 components, 140 dependency nodes).
- Test counts: Sable Rust 37/38 → **38/39** (new JSON contract test); Test Me 43 →
  **43** (checks strengthened in v2); Lab 18 → **19**.
- `verify_signature`, JSON outputs, deterministic KATs, fuzz targets, `cargo deny`,
  SBOM validation/packaging and the `reproducible` CI job remain.
- The vB-0.8 release will attach the Windows x86_64 GNU archive, SBOM, manifest and
  `SHA256SUMS`; there is no code signing or SLSA provenance.

## 6. Known limitations

- **BETA; no independent audit.** The beta label is a release-train name, not a security
  certification.
- The JSON contract is a freeze candidate; before 1.0 there is no backward-compatibility
  guarantee for APIs, and this document is not a security/production claim.
- Side-channel probes are exploratory: one machine/compiler, limited samples, not proof.
  There is no independent measurement or expert review.
- Memory locking covers only short-lived buffers and is best-effort; long-lived keys,
  Argon2id memory and shared/IKM intermediates are not locked.
- The published artifact contains only the Windows x86_64 GNU binary; other platforms
  need separate builds. There is no code signing, signed checksum or SLSA provenance.
- Reproducibility was verified only in a controlled same environment; not a
  cross-environment guarantee.
- The new fuzz target deepens coverage; no comprehensive/long fuzz campaign exists.
- The Test Me script is a narrow black-box smoke test, not a security audit.
- v1.0 Stable Untested is only a roadmap; "Untested" explicitly states no independent
  external testing has been done.
- KATs are deterministic regression vectors; not a security proof or official ACVP
  certification.

## 7. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.en.md](README.en.md) / [release-notes/README.md](README.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/JSON_CONTRACT.en.md](../docs/JSON_CONTRACT.en.md) / [Türkçe](../docs/JSON_CONTRACT.md)
- [docs/COMPATIBILITY.en.md](../docs/COMPATIBILITY.en.md) / [Türkçe](../docs/COMPATIBILITY.md)
- [docs/TEST_ME.en.md](../docs/TEST_ME.en.md) / [docs/TEST_ME.md](../docs/TEST_ME.md)
- [docs/RELEASE_PROCESS.en.md](../docs/RELEASE_PROCESS.en.md) / [Türkçe](../docs/RELEASE_PROCESS.md)
- [docs/SIDE_CHANNEL.en.md](../docs/SIDE_CHANNEL.en.md) / [Türkçe](../docs/SIDE_CHANNEL.md)
- [docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md) /
  [Turkish](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md)
- [tests/json_contract.rs](../tests/json_contract.rs)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.8-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.8-beta)
- [Independent verification report](../docs/research/independent-verification-vB-0.8.en.md)

**This software is provided as-is; no express or implied warranty is given.**
