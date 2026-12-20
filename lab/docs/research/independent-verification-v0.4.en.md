# Sable v0.4.0-alpha.1 — Independent Verification Report (v0.4 round)

> [Türkçe](independent-verification-v0.4.md) | **English**

- **Date:** 2026-12-20, 03:05–03:12 (+03:00)
- **Branch / commit:** `main`; `HEAD = 3a495d5146ae5b163b4491c8e54f8c85a2d1e02c` (`docs: record v0.3 independent verification and RUSTSEC upgrade addendum`). v0.4 changes are in the uncommitted working tree.
- **Status:** 35 tracked files are modified (mostly documentation and language switches; also `Cargo.toml`, `Cargo.lock`, `fuzz/Cargo.lock`, `.github/workflows/ci.yml`, `tests/roundtrip.rs`). New: `sbom.cdx.json`, `scripts/generate_sbom.py`, `CHANGELOG.en.md`, `SECURITY.en.md`, `docs/*.en.md`, `fuzz/README.tr.md`, `tests/vectors/README.tr.md`, `lab/README.en.md`, `lab/analysis/README.en.md`, `lab/docs/**/*.en.md`, bilingual `RELEASE_NOTES_v0.4.0-alpha.1.{md,en.md}`.
- **Method:** Read-only inspection, code/data review, tests/lint, regenerating the SBOM into a temporary file (I deleted the temporary file I had created), and document/link analysis. Only this report was created; no other repository file was changed. Passing tests is not a security proof.

## 1. PASS/FAIL table

| # | Check | Result | Evidence |
|---:|---|---|---|
| 1 | Branch/commit and working-tree determination | PASS | `main`, `3a495d5`, changes uncommitted |
| 2 | Root tests (Windows) | **PASS** | `.\scripts\build.ps1 test --offline --quiet`: 7 unit + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **31/31**, exit 0 |
| 3 | Root clippy + fmt | **PASS** | `-DenyWarnings` clippy exit 0; `cargo fmt --check` exit 0 |
| 4 | Lab tests + clippy + fmt | **PASS** | 7 library + 7 integration = **14/14**; lab clippy `-D warnings` exit 0; lab fmt exit 0 |
| 5 | Fuzz lock + offline/locked metadata | **PASS** | `cargo metadata --manifest-path fuzz/Cargo.toml --offline --locked` exit 0; `cargo tree ... --depth 1`: `sable v0.4.0-alpha.1` and `libfuzzer-sys v0.4.7` |
| 6 | Bilingual matching (at the start of the review) | **PASS** | 60 `.md` = **30 complete pairs**; no file without a counterpart; in every file the language switch is in the first lines and points to the correct counterpart (**60/60**) |
| 7 | Bilingual matching (after this report is added) | **FAIL (low–medium, integration)** | 61 `.md`; this report has no English counterpart; two links in `RELEASE_NOTES_v0.4.0-alpha.1.en.md:70,103` are broken (§4.1) |
| 8 | All relative links | **FAIL (only the above 2 EN report links)** | Before this report was added, 4 of 330 relative links were missing (TR+EN report links); with this report the TR target exists, leaving 2 missing for the EN report (§4.1, §6) |
| 9 | Technical values in English translations | PASS (minor link/wording errors exist) | Across all pairs, 64+ character hex hashes, versions, CLI flags, and code blocks were compared; no notable differences in technical values; test/ACVP counts are correct (§4.2) |
| 10 | SBOM format and schema | **PASS** | `bomFormat=CycloneDX`, `specVersion=1.5`, valid `urn:uuid`; with `jsonschema 4.26.0` + the official `bom-1.5.schema.json`, **0 validation errors** |
| 11 | SBOM content/counts | **PASS** | Root `sable@0.4.0-alpha.1`; **114 components**, **115 dependency nodes**; 114/114 license expressions; 217 edges, 0 dangling refs; all 115 nodes are reachable from the root (§3) |
| 12 | SBOM regeneration | **PASS** | Temporary output: 114 components / 115 nodes; **structurally equal** to the committed `sbom.cdx.json` except for `serialNumber` and `metadata.timestamp` |
| 13 | CI SBOM step + artifact | **PASS** | `ci.yml:52-59`: SBOM generation, `actions/upload-artifact@v4`, name `sable-cyclonedx-sbom`, path `sbom.cdx.json` are correct (§3.3) |
| 14 | Source of the Unix permission test | PASS (static) | `tests/roundtrip.rs:393-409`; `#[cfg(unix)]`, expects the `.sdrk` mode to be `0o600` under a `0o777` mask; not compiled on Windows (§4.3) |
| 15 | Execution of the Unix test in CI | PASS (static) | CI runs `cargo test --all-targets` on Ubuntu; the test compiles and runs under that target; the Windows 31 / Unix 32 counts are consistent with this. The Unix test could not be run on this machine |
| 16 | Version consistency | PASS (one minor heading error) | `Cargo.toml`, root `Cargo.lock`, and `fuzz/Cargo.lock` have sable **0.4.0-alpha.1**; README/README.tr/SECURITY/THREAT_MODEL/ROADMAP/CHANGELOG/release notes describe v0.4. `docs/ARCHITECTURE*.md:5` still says v0.2.0-alpha.1 (§4.4) |
| 17 | v0.4 release-note links | PASS (apart from the EN report, which is outside the TR report) | TR release notes → this report and all other links resolve; the only issue with the EN release notes is the missing EN report (§4.1) |

**Overall:** The tests, version/lock files, SBOM content/schema/CI integration, and the 30-pair bilingual set (before this report) are correct. I found no critical or medium-high-severity code/SBOM defect. Remaining issues: (1) this report has no English counterpart, and two links in the EN release notes are broken (should be resolved before release), (2) several document links point to the wrong language, (3) the stale version in the ARCHITECTURE heading, and (4) a minor translation remnant.

## 2. Run summaries

Root test output: 7, 0, 5, 4, 2, 9, 3, 1 test targets; total **31/31**, exit 0 (Windows). README `:101-102` and release notes `:52` say "Windows 31 / Unix 32"; the difference comes from the `#[cfg(unix)]` test. That test is not compiled on Windows; on Unix the total becomes 32. Lab **14/14**; all clippy/fmt checks exit 0. Fuzz lock: `sable 0.4.0-alpha.1`, `libfuzzer-sys 0.4.7`, metadata exit 0. Long fuzz/SMT runs were not performed.

`python scripts/generate_sbom.py --output <temporary>` exited 0; output: `wrote ... (114 components, 115 dependency nodes, root pkg:cargo/sable@0.4.0-alpha.1)`. The temporary file was deleted after comparison.

## 3. SBOM review

### 3.1 Generation and schema

`scripts/generate_sbom.py` uses no dependencies beyond the standard library. It runs `cargo metadata --format-version 1 --locked` and generates CycloneDX 1.5 JSON from `packages`, `resolve.nodes`, and `workspace_members`. The root component is `metadata.component`; the other packages are under `components`. `metadata.tools.components` is in 1.5 format; `serialNumber` is `urn:uuid:...`, `version=1`, `bomFormat=CycloneDX`, `specVersion=1.5`. All components have `bom-ref`, `name`, `version`, `purl`, `type`, and `licenses`; no field is missing.

The official CycloneDX `bom-1.5.schema.json` (GitHub CycloneDX/specification master, downloaded during the review) was tested with `jsonschema 4.26.0` Draft7Validator: **0 errors**. (The schema is not a locally pinned file; it was fetched from the official source at runtime. This validation checks schema conformance, not the semantic correctness of SPDX license expressions.)

### 3.2 Numbers, licenses, graph

- Root: `pkg:cargo/sable@0.4.0-alpha.1`, `type=application`; `components`: **114**, `dependencies`: **115** (root + 114); all `bom-ref`s are unique.
- Licenses: **114/114** components have `licenses: [{"expression": ...}]`. Distribution: `MIT OR Apache-2.0` 73, `Apache-2.0 OR MIT` 23, `BSD-3-Clause` 4, `MIT` 3, `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` 3, `Apache-2.0` 2, `BSD-2-Clause OR Apache-2.0 OR MIT` 2, other single expressions 4. The `MIT/Apache-2.0` → `MIT OR Apache-2.0` normalization works.
- Graph: all 115 dependency nodes match component/root references; there are no dangling `dependsOn` entries; **217 edges**; reachability from the root is **115/115**; there are no duplicate `bom-ref`s. So the graph is consistent and complete.
- Scanner/tool components are not excluded; all packages in Cargo's root resolve (including dev-dependencies and platform-specific packages) are in the list. This is consistent with the description at `scripts/generate_sbom.py:7-8`.

### 3.3 Regeneration and CI

The script was rerun into a temporary file; compared with the committed `sbom.cdx.json`, `serialNumber` (random UUID) and `metadata.timestamp` (current time) differ, while all other fields (root, 114 components, licenses, 115 nodes, 217 edges) are **identical**. So the structure is preserved; only these two fields change on each generation. `SOURCE_DATE_EPOCH` can pin the timestamp; `serialNumber` is still a random UUID, so the file is not reproducible byte-for-byte. The documentation says "no reproducible build"; this is not a bug, but a limitation that should be known.

`.github/workflows/ci.yml:52-59`: `python3 scripts/generate_sbom.py --output sbom.cdx.json` and `actions/upload-artifact@v4` (`name: sable-cyclonedx-sbom`, `path: sbom.cdx.json`) are correct. The artifact name and path match the script output; `contents: read` is sufficient (uploading an artifact does not require `GITHUB_TOKEN` write permission). Note: CI regenerates and uploads an SBOM but does not compare it with the committed `sbom.cdx.json`; the committed snapshot can silently become stale. Optional improvement: add a `git diff --exit-code -- sbom.cdx.json` step (or write the output to a separate file and compare).

## 4. Documentation, translations, Unix test

### 4.1 Matching pairs, language switches, and links

At the start of the review there were 60 `.md` files, and all of them formed **30 pairs**: root `README.md ↔ README.tr.md`; `fuzz/README.md ↔ fuzz/README.tr.md`; `tests/vectors/README.md ↔ tests/vectors/README.tr.md`; other main documents `*.md ↔ *.en.md` (CHANGELOG, SECURITY, v0.1–v0.4 release notes, `docs/ARCHITECTURE|FORMAT|ROADMAP|THREAT_MODEL`, `lab/README`, `lab/analysis/README`, `lab/docs/*`, `lab/docs/research/*`). No counterpart is missing. In the first 12 lines of every file there is a link to the other language, and **60/60** point to the correct counterpart; Every file uses a language-switch link to its counterpart.

Full relative-link scan (excluding code blocks/inline code and HTTP(S)): at the start of the review there were 330 relative links and 4 were missing — all from the v0.4 release notes to the verification reports: the TR notes point to `independent-verification-v0.4.md` (2 times), and the EN notes to `independent-verification-v0.4.en.md` (2 times). When this report was created, the TR target was created; **the only remaining broken links are to this report's English counterpart** (`RELEASE_NOTES_v0.4.0-alpha.1.en.md:70,103`). Because of the constraint to create only this file, `independent-verification-v0.4.en.md` could not be added. Before release the English counterpart (with a language switch) should be added; otherwise the claim that "every document has two counterparts" and the two links in the EN release notes remain broken. Additionally, the scope wording "three independent verification reports" in the release notes should become "four" once the v0.4 report is added.

### 4.2 Technical accuracy of translations

Automated comparison (all 30 pairs): heading counts are the same in every pair (no missing section/paragraph markers); 64+ character hex constants/hashes, version numbers, and CLI flags are largely identical; in fenced code blocks, the only difference in technical tokens was one caused by translating a variable name in the `FORMAT` translation (not a constant). Random examples:

- README.md ↔ README.tr.md: v0.4.0-alpha.1, Windows 31 / Unix 32 tests, 115 ACVP, 14 lab tests, `--sign`, `--from`, `--passphrase-file`, `--force`, the `sbom.cdx.json` command, and dalek versions (3.0.0/3.0.0/5.1.0) are the same.
- `tests/vectors/README.md` ↔ `README.tr.md`: commit `c719d09…`, five file paths, the 25/25/10 and 25/15/15 counts, and two SHA-256 digests (`eaaf6550…bdefa`, `dac4e08b…d0a59`) are identical.
- v0.4 release notes TR/EN: 31/32 tests, 115 ACVP, 0600, the SBOM name/artifact name, version, and links are the same; no meaningful missing paragraph was observed.
- CHANGELOG top section TR/EN: SBOM, the 0600 test, the 31/32 counts, and filenames match.

**Links pointing to the wrong language / inconsistent links (low):** In the English README, links `Security policy → SECURITY.md` (`README.md:10`), `Threat model → docs/THREAT_MODEL.md` (`:11`), and `docs/FORMAT.md` (`:75`) near the top pointed to Turkish files even though English counterparts exist; the Documentation section of the same README uses `SECURITY.en.md`, `docs/THREAT_MODEL.en.md`, and `docs/FORMAT.en.md`. In the opposite direction, `README.tr.md:110` said `tests/vectors/README.md` (the main English file), whereas `tests/vectors/README.tr.md` exists; `lab/README.md:105` said root `README.md`, while `README.tr.md` exists. In the old Turkish release notes too (`RELEASE_NOTES_v0.1.0-alpha.1.md:195`, `v0.2:243`, `v0.3:38,159,162-163`), links remained that pointed to the English main README/fuzz/vector files. These are not broken, only language-consistency flaws; they were fixed.

**Minor translation remnants (low):** `docs/ARCHITECTURE.en.md:76,78` uses the names `alıcı_pk` / `alıcı_ek` in an English code block (Turkish variable names; no functional effect). `CHANGELOG.en.md:85` mentions the name `RELEASE_NOTES_v0.3.0-alpha.1.md` in the English section (its English counterpart is `.en.md`); cosmetic.

### 4.3 Unix permission test

`tests/roundtrip.rs:393-409`: `#[cfg(unix)] #[test] fn identity_file_permissions_are_private_on_unix()`. Inside `tempfile::tempdir()`, it calls `write_identity_file(&path, &identity, "dogru-parola-123", params)` and verifies that `metadata(&path).permissions().mode() & 0o777` is **0o600**. The production code (`src/identity.rs`, `write_identity_file`) applies `set_permissions(0o600)` to the temporary file on Unix and moves it to the target with `persist`; `persist` is a rename on Unix and preserves the permission. The test is not compiled on Windows because of `#[cfg(unix)]`; it could not be run on this machine (static review only). Because `.github/workflows/ci.yml` runs `cargo test --all-targets` and `cargo test --doc` on Ubuntu, this test would compile and run on Linux CI; the Windows 31 / Unix 32 counts are consistent with this single test added by `cfg(unix)`. Whether this step actually passed in CI could not be observed in this environment.

### 4.4 Version consistency

- `Cargo.toml:3`, root `Cargo.lock` (`sable 0.4.0-alpha.1`), and `fuzz/Cargo.lock` (`sable 0.4.0-alpha.1`) are consistent; fuzz metadata with `--offline --locked` exits 0.
- README/README.tr/SECURITY(.en)/THREAT_MODEL(.en)/ROADMAP(.en)/CHANGELOG(.en)/v0.4 release notes(.en) agree on v0.4.0-alpha.1. The README test counts (Windows 31, Unix 32) match the observed/inferred counts.
- **Finding (low):** The heading status line at `docs/ARCHITECTURE.md:5` and `docs/ARCHITECTURE.en.md:5` still says `v0.2.0-alpha.1`, whereas the §6 heading of the same files is `v0.4.0-alpha.1` and their test/verification sections describe v0.4. Both languages should be changed to v0.4.0-alpha.1.

## 5. Remaining risks and recommendations

1. **(Pre-release, low–medium)** Add `lab/docs/research/independent-verification-v0.4.en.md`; this closes the broken links at `RELEASE_NOTES_v0.4.0-alpha.1.en.md:70,103`. This report could only be created in Turkish (single-file constraint). The "three" reports wording in the scope list of the EN release notes should also be updated to four.
2. **(Low)** Fix links that point to the wrong language: `README.md:10-11,75`; `README.tr.md:110`; `lab/README.md:105`; and the `README.md`/`tests/vectors/README.md`/`fuzz/README.md` links in the old TR release notes (`v0.1:195`, `v0.2:243`, `v0.3:38,159,162-163`).
3. **(Low)** Change the version in `docs/ARCHITECTURE.md:5` and `.en.md:5` to `v0.4.0-alpha.1`. The `alıcı_pk/alıcı_ek` names at `docs/ARCHITECTURE.en.md:76-78` can be translated into English (cosmetic).
4. **(Low, optional)** CI has no diff step checking that the SBOM matches the committed version; `git diff --exit-code -- sbom.cdx.json` could be added. It is known that the SBOM is not reproducible byte-for-byte because of `serialNumber`/`timestamp`; this does not conflict with the existing "no reproducible build" limitation.
5. **Scope limits:** The Unix permission test could not be run on this Windows machine; only `cfg(unix)` and the CI command were examined. Long fuzz/SMT runs were not performed; the actual GitHub Actions run for this release was not observed in this environment. SBOM schema validation was performed with the official CycloneDX 1.5 schema; the semantic correctness of SPDX expressions was not separately checked with a tool. v0.4 does not change cryptographic code; the alpha risks from earlier reports (no independent audit, optional signature, no PKI/revocation/freshness, library-level partial output, no side-channel/fuzzing campaign, SL-128 experimental) apply unchanged.

**Conclusion:** Tests, clippy/fmt, lock files, SBOM content/schema/regeneration, the CI SBOM step, and (before this report) the 30-pair bilingual document set were successfully verified. There is no critical or medium-high-severity code/SBOM defect. Remaining work is the English counterpart of this report and the minor documentation fixes above. The presence of tests, ACVP vectors, or an SBOM is not a security proof.

---

## Addendum — fix verification (2026-12-20, 03:10–03:12 +03:00)

**Status:** `main`, `HEAD = 3a495d5`; the fixes are in the uncommitted working tree. In this addendum only this report file was changed: the short English link (language switch) was added and this section was written. The first-round PASS/FAIL table above and the "Remaining risks" section record the time of the initial review; the current state is as follows.

| Previous finding | Verification of the final state | Result |
|---|---|---|
| Missing EN verification report / 2 broken links | `lab/docs/research/independent-verification-v0.4.en.md` exists and its leading language switch points to the Turkish report. A language switch pointing to the English report was also added at the top of this report. There are now **62 `.md` files, 31 complete pairs, 62/62 correct language switches**; with this addition, **332 relative links in total, 0 missing**. Both report links in the EN release notes now resolve. The scope wording in the TR/EN release notes says "four independent verification reports". | **PASS** |
| README/links pointing to the wrong language | `README.md:10-11` now uses `SECURITY.en.md` and `docs/THREAT_MODEL.en.md`; `:75` uses `docs/FORMAT.en.md`. `README.tr.md:110` uses `tests/vectors/README.tr.md`; `lab/README.md:105` uses `../README.tr.md`. The old TR release notes and their EN counterparts have been pointed to the appropriate language. The only remaining "different-language" candidates in the automated scan are the intentional bilingual link pairs in the release notes (e.g., `README.md` / `README.tr.md` listed together). | **PASS** |
| Stale ARCHITECTURE heading; translation remnants | `docs/ARCHITECTURE.md:5` and `docs/ARCHITECTURE.en.md:5` now say `v0.4.0-alpha.1`. `ARCHITECTURE.en.md:76,78` uses `recipient_pk` / `recipient_ek`; `docs/FORMAT.en.md:228` uses `final_flag`. The inline release-note names in the English documents now use `.en.md`. | **PASS** |
| SBOM determinism and CI drift check | `scripts/generate_sbom.py:58-68` produces a deterministic `serialNumber` with `uuid5(NAMESPACE_URL, "sable-sbom:" + sha256(package set))`; `metadata.timestamp` has been removed. The script was run twice into temporary files: the two outputs and the committed `sbom.cdx.json` are **byte-identical** (SHA-256 `F00296458DA4DCD846F80977770529C6D3C4DF47B4D03934F645810810C37548`; `serialNumber=urn:uuid:b9e93dc2-5c2a-5453-ac36-ec8bc0f34ffb`). With the official CycloneDX 1.5 schema + `jsonschema 4.26.0`, there are **0 errors**; 114 components / 115 nodes are preserved. In `.github/workflows/ci.yml:55-56`, a "Check committed SBOM is current" step has been added that runs `git diff --exit-code -- sbom.cdx.json`. | **PASS** |

**Tests:** The root **31/31** (Windows) and lab **14/14** results, along with the clippy/fmt results from the previous round, did not change this round; because the fixes touched only documentation, the SBOM script/output, and the CI step, the tests were not rerun (on request). The Unix-specific permission test still cannot be run on this Windows machine; it is within the scope of Ubuntu CI.

**Remaining state:** All low-severity findings from the first round have been closed; the SBOM is now generated byte-for-byte identically and CI checks this. No new issue was found. The general alpha risks and earlier scope limits (no independent audit, optional signature, no side-channel/fuzzing campaign, SL-128 lab is experimental, GitHub Actions runs were not observed in this environment) remain fully applicable; the presence of tests/ACVP/SBOM is not a security proof.
