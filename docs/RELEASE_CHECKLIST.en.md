# vB-0.9 Beta release-candidate checklist

> [Türkçe](RELEASE_CHECKLIST.md) | **English**

**Release:** Sable vB-0.9 Beta (**Johnny Bravo**) · Cargo `0.9.0-beta.1` · tag
`vB-0.9-beta` · **BETA — no independent audit, do not use in production.**

vB-0.9 is the **final beta / release candidate** of the beta train. No new feature was
added; only fixes, hardening, tests and documentation freeze. The wire format,
identity format, cryptographic construction, CLI behavior and JSON contract are the
same as vB-0.8.

## 1. Freeze and scope

- [x] **No new features:** vB-0.9 changes are limited to CI supply-chain hardening,
  test/documentation fixes and release notes.
- [x] **GitHub Actions pinning:** every `uses:` line is pinned to a 40-character commit
  SHA; the corresponding version is noted in the trailing comment.
- [x] **cargo-fuzz version:** `fuzz.yml` pins `cargo-fuzz 0.13.2`; `--locked`.
- [x] **Format/CLI freeze candidate kept:** v1/v2 read/write, JSON field sets, error
  output and the 43-check Test Me v2 are unchanged. Details:
  [COMPATIBILITY.en.md](COMPATIBILITY.en.md) and [JSON_CONTRACT.en.md](JSON_CONTRACT.en.md).
- [x] **License not selected:** recorded as an open risk; this release adds no license.
  See [README license section](../README.md#license).

## 2. Local verification (pre-release)

- [x] `cargo test` — **38 Windows / 39 Unix** tests: 12 unit + 5 ACVP + 4 CLI + 2
  robustness + 9 end-to-end + 3 signed container + 1 deterministic KAT + 1 JSON
  contract + 1 documentation; includes the Unix-only permission test.
- [x] `cargo test --doc` — 1/1.
- [x] `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` — clean.
- [x] `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline`.
- [x] `cargo deny check` — advisories, bans, licenses, sources; only 12 duplicate
  warnings.
- [x] ACVP vectors — **115 cases**; deterministic KATs unchanged.
- [x] Test Me v2 — **43 checks**, PASS (`Sable Test Me v2 smoke`).
- [x] JSON contract — `tests/json_contract.rs` exact key set, types, hex lengths,
  v1/v2 inspect, unpinned verify, failure stdout/stderr and no duplicated prefix.
- [x] SBOM — CycloneDX 1.5, root `sable@0.9.0-beta.1`, **139 components / 140 nodes**;
  structural + official schema validation; unchanged.
- [x] Reproducible build — two release builds byte-identical; hash and size in
  `RELEASE_MANIFEST.json`/release notes; controlled same-environment scope applies.
- [x] Fuzz targets — six `[[bin]]` targets compile; no long libFuzzer campaign.
- **Independent verification:** [vB-0.9 report](research/independent-verification-vB-0.9.en.md);
  the TR/EN report and final link scan are checked on release day.
- **Relative links:** must be zero missing across all documents on release day.

## 3. Sable Lab alignment

- **Lab alignment:** Lab vB-0.9 Beta (Johnny Bravo) is released on the same day with
  the same tag on release day; no new feature, 19 tests (7 library + 12 integration),
  Python reference 9/9, `sl128` version 0.2.2 and SL-128 v0.2 design unchanged.

## 4. Release-day steps (executed with the vB-0.9 tag)

1. A clean working tree and the `vB-0.9-beta` tag; tag commit equals HEAD.
2. `scripts/package_release.py --tag vB-0.9-beta` writes fixed-timestamp ZIP,
   `RELEASE_MANIFEST.json`, `SHA256SUMS`; manifest has `tag_commit_verified: true`,
   `working_tree_dirty: false`.
3. GitHub Actions CI (test, windows-test, audit, deny, reproducible) and Lab CI pass.
4. Create the GitHub release as a prerelease; upload four assets and verify their
   hashes by downloading them again.
5. Main release: `Sable vB-0.9 Beta (Johnny Bravo) — BETA (unaudited)`;
   Lab release: `Sable Lab vB-0.9 Beta (Johnny Bravo) — BETA (research)`.

## 5. Frozen known limits

- **BETA; no independent audit.** "Final beta" is not a security approval.
- There is no code signing, signed checksum or SLSA provenance; the published artifact
  is only the Windows x86_64 GNU binary.
- No license has been selected; all rights reserved, this is not a production/use
  recommendation.
- Side-channel probes are exploratory; comprehensive measurement, masking and expert
  review are absent.
- Memory locking covers short-lived buffers only and is best-effort.
- There is no long/multi-platform fuzz campaign, SMT/formal verification, official ACVP
  certification, independent external testing or audit.
- v1.0 Stable Untested is a separate release and is **not automatically published**
  when this release ships.

## 6. Open gates remaining for v1.0

The v1.0 tag is not issued with this release. The following remain open and should be
assessed against the v1.0 entry gate in
[ROADMAP_v1.0_STABLE_UNTESTED.en.md](ROADMAP_v1.0_STABLE_UNTESTED.en.md):

- [ ] License decision and clear legal terms of use.
- [ ] Independent testing/feedback from external evaluators (Test Me v2 invitation).
- [ ] Independent security review/audit; at least external testing.
- [ ] Long/multi-environment fuzz, broader side-channel and memory scope.
- [ ] Code signing/SLSA and additional platform artifacts (if targeted).
- [ ] A separate v1.0 release note, title and entry-gate checklist.

This document is not a warranty, legal commitment or independent audit.
