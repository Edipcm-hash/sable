# Sable vB-0.9 Beta (Johnny Bravo) — BETA / release-candidate release notes

> [Türkçe](RELEASE_NOTES_vB-0.9-beta.md) | **English**

**Date:** 21 December 2026
**Tag:** `vB-0.9-beta`
**Cargo version:** `0.9.0-beta.1`
**Status:** **BETA / release candidate — not independently audited, do not use in production.**

The **final release of the beta train and the pre-v1.0 release candidate**. There are no
new features; only supply-chain hardening, a release-candidate checklist, test
regressions and documentation freeze. The wire format, identity format, cryptographic
construction, CLI behavior and JSON contract are the same as vB-0.8 Beta (Edd).

## 1. vB-0.9 scope

- **No new features:** no new command, format, primitive, dependency or API change.
- **GitHub Actions pinning:** every `uses:` line in `ci.yml` and `fuzz.yml` is pinned to
  a 40-character commit SHA, with the release version in the trailing comment
  (actions/checkout v4, Swatinem/rust-cache v2, rustsec/audit-check v2.0.0,
  EmbarkStudios/cargo-deny-action v2.1.5, actions/upload-artifact v4,
  dtolnay/rust-toolchain stable/nightly).
- **cargo-fuzz version:** `fuzz.yml` pins `cargo-fuzz 0.13.2` and uses `--locked`.
- **Release-candidate checklist:** new
  [`docs/RELEASE_CHECKLIST.en.md`](../docs/RELEASE_CHECKLIST.en.md) /
  [`Türkçe`](../docs/RELEASE_CHECKLIST.md): freeze scope, local verification, release-day
  steps, frozen known limits and open v1.0 gates.
- **v1.0 is a separate release:** `Sable v1.0 Stable Untested` is not automatically
  published with this release; its entry gate remains open.

## 2. Sable Lab vB-0.9

- The Lab release, under the **Johnny Bravo** name, ships on the same day with the same
  `vB-0.9-beta` tag: <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.9-beta>
- No new features; `sl128` version 0.2.2 and SL-128 v0.2 design are unchanged.
- Lab test count **19** (7 library + 12 integration); Python reference 9/9.

## 3. Release name

- vB-0.9 Beta character: **Johnny Bravo**.
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby),
  vB-0.3 (Darwin Watterson), vB-0.4 (Benson), vB-0.5 (Courage), vB-0.6 (Bloo),
  vB-0.7 (Ed), vB-0.8 (Edd) and vB-0.9 (Johnny Bravo) names are preserved.
- Nicknames are fan-chosen; no affiliation with or endorsement by Cartoon Network or
  Warner Bros. Discovery is implied.

## 4. Tests and verification status

| Check | Result |
|---|---|
| Production tests (Sable Rust) | **38 on Windows, 39 on Unix** (12 unit + 5 ACVP + 4 CLI + 2 robustness + 9 end-to-end + 3 signed container + 1 deterministic KAT + 1 JSON contract + 1 documentation; Unix-only permission test included) |
| Test Me v2 smoke | **43 checks** (`scripts/test_me.py`; exact JSON field sets, types, hex and failure output) |
| ACVP vectors | **115 cases** |
| Sable Lab tests | **19/19** (7 library + 12 integration); Python reference 9/9 |
| JSON/compatibility | `JSON_CONTRACT` + `COMPATIBILITY` freeze candidates; contract test unchanged |
| SBOM | CycloneDX 1.5; 139 components / 140 nodes; structural + schema validation; root `0.9.0-beta.1` |
| Packaging | `sable-vB-0.9-beta-windows-x86_64-gnu.zip`, `RELEASE_MANIFEST.json`, `SHA256SUMS`, SBOM (with the release) |
| Reproducible binary | `cbfbd61ef0005ce957b1f736f742cd3b6b2fd89bee290cd06762397fbc844642` — 1,375,744 B; two builds byte-identical (controlled same environment) |
| Fuzz targets | Six: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations` |
| Clippy (`-D warnings`) / fmt | Sable and Lab clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| GitHub CI (Sable) | test, audit, deny, reproducible, windows-test; SBOM schema/packaging smoke |
| GitHub CI (sable-lab) | fmt, clippy, tests, Python reference, link check |
| Independent verification | [docs/research/independent-verification-vB-0.9.en.md](../docs/research/independent-verification-vB-0.9.en.md) |

## 5. Open gates remaining for v1.0

The v1.0 tag is not issued with this release. The entry gate and the following open items
are assessed in
[`docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md`](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md) /
[Turkish](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md):

- **License decision:** no license selected yet; all rights reserved. Open decision
  before commercial/public distribution.
- **External evaluation:** independent test/feedback invitation (Test Me v2) and an
  independent security review/audit are absent.
- **Scope:** no long/multi-environment fuzz campaign, SMT/formal verification, full
  side-channel/masking or expanded memory-locking scope.
- **Release infrastructure:** no code signing, signed checksum or SLSA provenance; only
  the Windows x86_64 GNU binary is published.
- **Separate release:** the v1.0 release note, title and entry-gate checklist must be
  filled separately.

## 6. Known limits (frozen)

- **BETA / release candidate; no independent audit.** "Final beta" is not a security
  approval.
- The JSON contract and compatibility matrix are freeze candidates; before 1.0 there is
  no backward-compatibility guarantee for APIs; this document is not a security or
  production claim.
- Side-channel probes are exploratory: one machine/compiler, limited samples, not proof.
  There is no independent measurement or expert review.
- Memory locking covers only short-lived buffers and is best-effort; long-lived keys,
  Argon2id memory and shared/IKM intermediates are not locked.
- The published artifact contains only the Windows x86_64 GNU binary; other platforms
  need separate builds. There is no code signing, signed checksum or SLSA provenance.
- Reproducibility was verified only in a controlled same environment; not a
  cross-environment guarantee.
- There is no comprehensive/long fuzz campaign; Test Me is a narrow black-box smoke test.
- KATs are deterministic regression vectors; not a security proof or official ACVP
  certification.
- v1.0 Stable Untested is only a roadmap; "Untested" explicitly states no independent
  external testing has been done.

## 7. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.en.md](README.en.md) / [release-notes/README.md](README.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/RELEASE_CHECKLIST.en.md](../docs/RELEASE_CHECKLIST.en.md) / [Türkçe](../docs/RELEASE_CHECKLIST.md)
- [docs/JSON_CONTRACT.en.md](../docs/JSON_CONTRACT.en.md) / [Türkçe](../docs/JSON_CONTRACT.md)
- [docs/COMPATIBILITY.en.md](../docs/COMPATIBILITY.en.md) / [Türkçe](../docs/COMPATIBILITY.md)
- [docs/TEST_ME.en.md](../docs/TEST_ME.en.md) / [docs/TEST_ME.md](../docs/TEST_ME.md)
- [docs/RELEASE_PROCESS.en.md](../docs/RELEASE_PROCESS.en.md) / [Türkçe](../docs/RELEASE_PROCESS.md)
- [docs/SIDE_CHANNEL.en.md](../docs/SIDE_CHANNEL.en.md) / [Türkçe](../docs/SIDE_CHANNEL.md)
- [docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md) /
  [Turkish](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.9-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.9-beta)
- [Independent verification report](../docs/research/independent-verification-vB-0.9.en.md)

**This software is provided as-is; no express or implied warranty is given.**
