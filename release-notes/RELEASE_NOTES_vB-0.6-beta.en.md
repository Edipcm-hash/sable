# Sable vB-0.6 Beta (Bloo) — BETA release notes

> [Türkçe](RELEASE_NOTES_vB-0.6-beta.md) | **English**

**Date:** 21 December 2026
**Tag:** `vB-0.6-beta`
**Cargo version:** `0.6.0-beta.1`
**Status:** **BETA — not independently audited, do not use in production.**

The sixth beta release. The wire format, identity format, cryptographic construction
and CLI behavior are unchanged. This is the **supply chain and release** step of the
v1.0 roadmap: SBOM consistency validation, packaging/checksum tooling and published
artifacts.

## 1. Supply chain and release improvements

- New [`scripts/validate_sbom.py`](../scripts/validate_sbom.py):
  - Checks CycloneDX 1.5 structural consistency: root Cargo version, unique
    `bom-ref`s, a dependency node for every component, root and no unknown targets.
  - Optional `--schema <bom-1.5.schema.json>` applies official JSON Schema validation
    (requires the `jsonschema` Python package).
- New [`scripts/package_release.py`](../scripts/package_release.py):
  - Produces a fixed-timestamp (1980-01-01), sorted-entry ZIP.
  - Writes `RELEASE_MANIFEST.json` (tag, Cargo version, commit, target, rustc,
    binary/SBOM SHA-256, warning) and `sha256sum -c`-compatible `SHA256SUMS`.
  - Bundle: `sable.exe`, `sbom.cdx.json`, `RELEASE_MANIFEST.json`, README, SECURITY
    and release notes.
- New [`docs/RELEASE_PROCESS.en.md`](../docs/RELEASE_PROCESS.en.md) /
  [`Türkçe`](../docs/RELEASE_PROCESS.md): pre-release checks, packaging, attaching
  artifacts to GitHub releases, verification commands, scope and limits.
- CI now runs SBOM structural validation, a packaging smoke and `sha256sum -c`.
- Assets to be attached with the vB-0.6 GitHub release:
  - `sable-vB-0.6-beta-windows-x86_64-gnu.zip`
  - `SHA256SUMS`
  - `RELEASE_MANIFEST.json`
  - `sbom.cdx.json`
- **Scope:** Windows x86_64 GNU binary only. **No code signing, signed checksum or
  SLSA/build provenance exists**; obtain checksums through a trusted channel.

## 2. Project audit

- Whole-project health audit before vB-0.6:
  [docs/research/project-audit-pre-vB-0.6.en.md](../docs/research/project-audit-pre-vB-0.6.en.md)
  and [Türkçe](../docs/research/project-audit-pre-vB-0.6.md).
- Findings and closure status are listed in this release's verification report:
  [docs/research/independent-verification-vB-0.6.en.md](../docs/research/independent-verification-vB-0.6.en.md).

## 3. Sable Lab vB-0.6

- `sl128`: added the `reduced_decrypt_rejects_more_than_rounds` regression test;
  the `rounds <= ROUNDS` precondition of `decrypt_block_reduced_with_schedule` is
  documented with `#[should_panic]`.
- Lab test count **17** (7 library + 10 integration); Python reference 9/9. The
  `sl128` crate version 0.2.2 and SL-128 v0.2 design are unchanged.
- The Lab release is published in sync with the same `vB-0.6-beta` tag:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.6-beta>

## 4. Release name

- vB-0.6 Beta character: **Bloo** (Foster's Home for Imaginary Friends).
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby),
  vB-0.3 (Darwin Watterson), vB-0.4 (Benson), vB-0.5 (Courage) and vB-0.6 (Bloo)
  names are preserved.
- Nicknames are fan-chosen; no affiliation with or endorsement by Cartoon Network or
  Warner Bros. Discovery is implied.

## 5. Tests and verification status

| Check | Result |
|---|---|
| Production tests (Sable Rust) | **37 on Windows, 38 on Unix** (12 unit + 1 deterministic KAT; Unix-only permission test included); unchanged |
| Test Me smoke | **43 checks** (`scripts/test_me.py`) |
| ACVP vectors | **115 cases** |
| Sable Lab tests | **17/17** (7 library + 10 integration); Python reference 9/9 |
| SBOM | CycloneDX 1.5; 139 components / 140 nodes; structural validation and local schema validation passed; root `0.6.0-beta.1` |
| Packaging | ZIP + `RELEASE_MANIFEST.json` + `SHA256SUMS`; verified with `sha256sum -c` |
| Fuzz targets | Six: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations` |
| Clippy (`-D warnings`) / fmt | Sable and Lab clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| `scripts/check_reproducible.py` | two release builds byte-identical (controlled environment) |
| GitHub CI (Sable) | test, audit, deny, reproducible; includes SBOM validation and packaging smoke |
| GitHub CI (sable-lab) | fmt, clippy, tests, Python reference, link check |
| Independent verification | [docs/research/independent-verification-vB-0.6.en.md](../docs/research/independent-verification-vB-0.6.en.md) |

## 6. Compatibility and dependencies

- Wire format, identity format and cryptographic construction are the same as vB-0.5
  Beta.
- No new normal or dev dependencies; the `sbom.cdx.json` root is `0.6.0-beta.1`
  (CycloneDX 1.5, 139 components, 140 dependency nodes).
- The new Python tools use only the standard library; optional `--schema` validation
  requires `jsonschema`.
- Test counts: Sable Rust 37/38 and Test Me 43 unchanged; Lab 16 → **17**.
- `verify_signature`, JSON outputs, deterministic KATs, fuzz targets, `cargo deny`,
  SBOM drift and the `reproducible` CI job remain.

## 7. Known limitations

- **BETA; no independent audit.** The beta label is a release-train name, not a security
  certification.
- The published artifact contains only Windows x86_64 GNU; other platforms need
  separate builds.
- No code signing, signed checksum, SLSA/build provenance, independent rebuild or
  external audit. Checksums only check download integrity.
- Reproducibility was verified only in a controlled same environment; not a
  cross-environment guarantee.
- The new fuzz target deepens coverage; no comprehensive/long fuzz campaign exists.
- The Test Me script is a narrow black-box smoke test, not a security audit.
- v1.0 Stable Untested is only a roadmap; "Untested" explicitly states no independent
  external testing has been done.
- KATs are deterministic regression vectors; not a security proof or official ACVP
  certification.
- Performance numbers are approximate, noisy and single-machine; not a formal benchmark
  or cross-platform guarantee.
- No comprehensive side-channel measurement, masking review or independent evaluation;
  DudeCT probes are exploratory.
- `LockedKey` covers only transient CEK/KEK; long-lived keys, Argon2id memory and
  shared-secret/IKM buffers are not locked. Locking is best-effort.

## 8. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.en.md](README.en.md) / [release-notes/README.md](README.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/RELEASE_PROCESS.en.md](../docs/RELEASE_PROCESS.en.md) / [Türkçe](../docs/RELEASE_PROCESS.md)
- [docs/TEST_ME.en.md](../docs/TEST_ME.en.md) / [docs/TEST_ME.md](../docs/TEST_ME.md)
- [docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md) /
  [Turkish](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md)
- [scripts/validate_sbom.py](../scripts/validate_sbom.py) /
  [scripts/package_release.py](../scripts/package_release.py)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.6-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.6-beta)
- [Independent verification report](../docs/research/independent-verification-vB-0.6.en.md)

**This software is provided as-is; no express or implied warranty is given.**
