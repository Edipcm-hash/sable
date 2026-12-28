# Sable vB-0.6 Beta (Bloo) — Independent Verification Report

> [Türkçe](independent-verification-vB-0.6.md) | **English**

- **Date:** 2026-12-21, 00:30–00:35 (+03:00)
- **Main repository:** `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = ba7292659b158981144e0f92f6c45ccefed8bdcf` (`release prep: Sable vB-0.6 Beta (Bloo) - SBOM validation, release packaging/checksums, audit fixes`); the working tree was clean at commit time. The commit has not yet been pushed/tagged.
- **Lab repository:** `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = c2a45588019ebc9cff26ce2869e4818b7a07ffed` (`vB-0.6 Beta (Bloo) - reduced-round limit regression test and beta notes`); pushed to GitHub.
- **Scope:** Only this new report file was created; no other file was changed. No long fuzz/SMT/side-channel campaign was run; CI runs could not be observed here. Packaging outputs are under `target/`.

## 1. PASS/FAIL table

| # | Check | Result | Evidence |
|---:|---|---|---|
| 1 | Baseline and working tree | PASS | Main `ba72926`, clean; Lab `c2a4558`, clean; vB-0.6 tag/release does not exist yet |
| 2 | Root tests (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 12 unit + 5 ACVP + 4 CLI + 1 known_answer + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **37/37**, exit 0 |
| 3 | Doc tests | **PASS** | `cargo test --doc --offline --locked --quiet`: 1/1, exit 0 |
| 4 | Clippy + fmt | **PASS** | `clippy --all-targets -DenyWarnings` exit 0; `cargo fmt --check` exit 0 |
| 5 | Build for the Linux target | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 6 | `cargo deny check` | **PASS** | advisories/bans/licenses/sources ok; only 12 duplicate warnings |
| 7 | Test Me smoke | **PASS** | With the `sable 0.6.0-beta.1` release binary: **PASS: 43 checks in 0.1s**, exit 0; no temporary folder remained |
| 8 | Reproduction | **PASS (controlled environment)** | `check_reproducible.py --offline` exit 0; both builds `a339c26c2fd82369ccaf2ff416f20dbb00066e7949b0e4152ce324984a2207b7`, **1,375,232 bytes** |
| 9 | Deterministic SBOM generation and version | **PASS** | Committed + two new generations are byte-identical: SHA-256 `dd31809fcbb032cbdfdadedb312e8430cec5ad483a8d30dc4f90df28e4ad2b85`; root `sable@0.6.0-beta.1`; 139 components / 140 dependency nodes; serial `urn:uuid:8e090a4f-a200-5df7-8ca7-d57ee2cb4fb3` |
| 10 | `validate_sbom.py` structural + official schema | **PASS** | `validate_sbom.py --sbom sbom.cdx.json` exit 0; `--schema target/bom-1.5.schema.json` (jsonschema, CycloneDX 1.5) **0 errors**; root name/version, unique bom-refs, all-node coverage, no unknown targets |
| 11 | Metadata / lock / script compilation | **PASS** | Cargo.toml + root Cargo.lock + fuzz/Cargo.lock → `0.6.0-beta.1`; root + fuzz `cargo metadata --offline --locked` exit 0; six fuzz bins (`decrypt, identity, inspect, public_keys, valid_mutations, verify`); `py_compile` of five scripts exit 0 |
| 12 | `package_release.py` smoke | **PASS** | `--tag ci --binary target/release/sable.exe --target-label windows-x86_64-gnu --output-dir target/release-artifacts-verify`: exit 0; ZIP `sable-ci-windows-x86_64-gnu.zip` 664,524 B, SHA-256 `11e599fbd90ca3a70eb60dd8f1b25ab835e215c578ec7f5f749c8308ad57488e`; second generation has the same hash |
| 13 | ZIP / manifest / checksum consistency | **PASS** | `ZipFile.testzip()` → `None`; all entry times `(1980,1,1,0,0,0)`; two generations identical; contents include `sable.exe`, `sbom.cdx.json`, `RELEASE_MANIFEST.json`, README/SECURITY files; manifest binary SHA-256 `e787f12c77d058600649cbc93ab899f4ff589c30fa4d50d955c8dbf610a81a8b`, 1,375,232 B, SBOM `dd3180…`; all three lines of `SHA256SUMS` were verified with Python + PowerShell hashes (Windows has no `sha256sum`; for the CI Linux line see §3.2) |
| 14 | CI YAML and SBOM/schema steps | **PASS (static)** | `ci.yml` is valid YAML with 5 jobs; it has SBOM generate/diff + `validate_sbom.py` structural + `jsonschema==4.23.0` + official schema fetch + validate + packaging smoke + `sha256sum -c`; the schema URL (tag `1.5`) returned HTTP 200; the CI run was not observed |
| 15 | Windows CI job | **PASS (static; target note)** | The `windows-test` job uses `windows-latest`: `cargo test --all-targets --locked`, `cargo test --doc --locked`, release build + `python scripts/test_me.py --binary target/release/sable.exe`; YAML is valid; target/toolchain detail in §4.4 |
| 16 | `--force` fix | **PASS (with a residual note)** | `src/main.rs:391-448`: if no output exists, `persist_noclobber`; with `--force`, the old output is moved to a backup in the same directory with `rename`, `tmp.persist(out)` is called, and on failure the backup is restored with `rename`. The old `remove_file(out)` path that deleted before persist is gone. `tests/cli.rs:269-303` force-less protection + force-writing tests passed among the 4 CLI tests |
| 17 | Main link/language check (before report) | **PASS/FAIL (expected)** | **68 `.md`**, 34 complete pairs, 68/68 switches, **730 relative links**, **8 missing** — all are the not-yet-written vB-0.6 verification report: README EN/TR (2) + vB-0.6 TR/EN notes (6) |
| 18 | Main links after this report | **FAIL (low–medium, pre-release)** | **69 `.md`**, 34 complete pairs + 1 unpaired TR report; 730 relative links, the remaining **4 missing**: `README.md:184` to the EN report, and `release-notes/RELEASE_NOTES_vB-0.6-beta.en.md:46,83,135` to the EN report |
| 19 | Release notes and indexes | **PASS** | Main `release-notes/` has **32 files** = 30 notes (15 versions × TR/EN) + 2 indexes; the index has **15 rows**; Lab `release-notes/` has **14 files** = 12 notes (6 beta × TR/EN) + 2 indexes; the index has **6 rows**; the link integrity of migrated old notes is preserved |
| 20 | Version/naming/documentation consistency | **PASS (minor documentation findings §4.3, §4.5)** | **Bloo** (*Foster's Home for Imaginary Friends*) is a real/popular CN character; README(.tr) vB-0.6, 17 Lab tests, release-notes link, release-process link, release names; CHANGELOG `[vB-0.6 Beta] (Bloo)`; SECURITY/ARCHITECTURE/THREAT_MODEL current; ROADMAP vB-0.6 row + Completed + Ongoing; the v0.1–v0.9 + vB-0.1–vB-0.5 names are preserved; 37/38 Rust, 12 unit, 43 Test Me, 17 Lab are consistent |
| 21 | Visuals | **PASS (with one low note §4.6)** | `docs/assets/test-summary-vB-0.6.{en,tr}.png`, `fuzz-targets-vB-0.6.{en,tr}.png` exist and are linked from README; the test-summary image shows **17/17 Lab**, 37/38, 43, 115, **1,375,232 B** (consistent with measurement); `sable-container-v2` is current for vB-0.6 |
| 22 | GitHub release bodies | **PASS (release does not exist yet)** | Main repo has **14 releases** (v0.1–v0.9 + vB-0.1–vB-0.5), all 14 bodies exactly match the current TR notes; there is no vB-0.6 release, no assets; Lab has five beta releases vB-0.1–vB-0.5 |
| 23 | Lab vB-0.6 | **PASS** | `sl128` **0.2.2**; **7 library + 10 integration = 17/17**; Python **9/9**; fmt/clippy exit 0; links **70 md / 244 relative links / 0 missing**; `reduced_decrypt_rejects_more_than_rounds` tests the `rounds > ROUNDS` boundary with `#[should_panic]`; README(.en) vB-0.6 (Bloo), 17 tests, release-notes link are correct; commit public/pushed |
| 24 | New `--force` CLI behavior | **PASS** | The 4 CLI tests within the 37/37 tests; `tests/cli.rs:269-303` force-less existing-output protection and writing with `--force`; the existing normal flow is unaffected. There is no automated fault-injection test for the backup-restore failure path |

## 2. Supply-chain and packaging review

### 2.1 `validate_sbom.py`

`validate_sbom.py` independently reads the `version` field in `Cargo.toml` and compares it with the SBOM root name/version/purl; it checks `bomFormat=CycloneDX`, `specVersion=1.5`, root type=application, the root bom-ref/components distinction, unique bom-refs, a dependency node per component, dependency targets being known refs, and coverage of all nodes. With `--schema`, it applies the official schema via `jsonschema.Draft7Validator`. Locally:

- `python scripts/validate_sbom.py --sbom sbom.cdx.json` → `SBOM validation OK: sable@0.6.0-beta.1, 139 components, 140 dependency nodes`, exit 0.
- `python scripts/validate_sbom.py --sbom sbom.cdx.json --schema target/bom-1.5.schema.json` → the same + schema **0 errors**, exit 0.

I verified that these structural checks are correct and that the current SBOM conforms to the schema. Without `--schema`, the script performs only structural checks (the documentation says so correctly); CI runs both. `validate_sbom.py` does not independently rederive the Cargo.lock dependency graph; however, CI's diff of `generate_sbom.py` output against the committed file closes that gap. I note this as a design limit, not a bug.

### 2.2 `package_release.py` and checksum correctness

I ran the smoke command:

```text
python scripts/package_release.py --tag ci --binary target/release/sable.exe --target-label windows-x86_64-gnu --output-dir target/release-artifacts-verify
```

Result: exit 0; `sable-ci-windows-x86_64-gnu.zip`, `RELEASE_MANIFEST.json`, `sbom.cdx.json`, and `SHA256SUMS` were produced. ZIP `testzip()` → `None`; contents are `README.md`, `README.tr.md`, `RELEASE_MANIFEST.json`, `SECURITY.en.md`, `SECURITY.md`, `sable.exe`, `sbom.cdx.json` (sorted); all ZIP entries have the fixed date `(1980,1,1,0,0,0)`. The second generation gave the same SHA-256: archive `11e599fbd90ca3a70eb60dd8f1b25ab835e215c578ec7f5f749c8308ad57488e`, manifest `791ce7433729021759255b89439dc3e702dd2cf781f5fbd49fa65fd47ffcf689`, SBOM `dd31809f…`; the binary/SBOM/manifest hashes inside the ZIP matched the target inputs. Manifest: `tag=ci`, `cargo_version=0.6.0-beta.1`, `git_commit=ba72926…`, `tag_commit_verified=false`, binary `e787f12c…` / **1,375,232 B**, SBOM `dd3180…`, rustc `1.100.0 (0ef1bc386 2026-11-09)`. All archive/SBOM/manifest lines in `SHA256SUMS` were verified with Python `hashlib` and PowerShell `Get-FileHash` (Windows has no `sha256sum`; the CI Linux job has `sha256sum -c SHA256SUMS`). **The packaging/checksum mechanics work correctly.**

### 2.3 CI and SBOM schema validation

`.github/workflows/ci.yml` is valid YAML with 5 jobs (`test`, `audit`, `windows-test`, `deny`, `reproducible`). The `test` job has this order: generate SBOM → diff against commit → `validate_sbom.py --sbom sbom.cdx.json` → `pip install jsonschema==4.23.0` → fetch the official CycloneDX tag `1.5` schema to `/tmp/bom-1.5.schema.json` → validate with `--schema` → `package_release.py --tag ci ...` → `sha256sum -c SHA256SUMS`. The schema URL `https://raw.githubusercontent.com/CycloneDX/specification/1.5/schema/bom-1.5.schema.json` returned HTTP **200**. The `windows-test` job runs `cargo test --all-targets --locked`, `cargo test --doc --locked`, the release build, and the Test Me smoke on `windows-latest`. CI runs were not observed here because the commit has not yet been pushed; statically, the YAML/commands are valid.

**Note:** The `windows-test` job uses the default `windows-latest` MSVC toolchain (`dtolnay/rust-toolchain@stable` does not pin a target); local verification and the release artifact use `windows-x86_64-gnu`/`build.ps1`. This job covers Windows tests on MSVC, but it does not run the exact equivalent of the GNU release binary in Windows CI. Either pin the target to `x86_64-pc-windows-gnu` or document the MSVC/GNU coverage explicitly.

### 2.4 `docs/RELEASE_PROCESS.md/.en.md`

Both languages have the same structure: version identity/tag/Cargo mapping, the clean-tree and tag-commit requirement, verification commands, SBOM structural/schema validation, packaging outputs, steps for attaching to a GitHub release, that `SHA256SUMS` is not signed, Windows GNU-only artifact scope, and the limitation that code signing/SLSA/build provenance/independent rebuild/external audit **do not exist** are accurately stated. This document is basically consistent with the actual scripts' scope; the only difference is that the document text described below in §4.1 calls the vB-0.6 GitHub assets "added".

## 3. Audit closures (`project-audit-pre-vB-0.6`)

| Previous finding | vB-0.6 status | Evidence / note |
|---|---|---|
| **#16 MEDIUM — no release artifact/checksum/provenance/signature** | **Partial — preparation complete, awaiting asset publication** | `package_release.py` works; CI packaging + sha256sum smoke exist; `RELEASE_PROCESS` exists. However, there is no vB-0.6 release/asset on GitHub yet, and the assets of the 14 old main releases are also 0. There is no code signing/SLSA (the docs say this correctly). |
| **#17 MEDIUM — no SBOM schema validation in CI** | **Closed (static)** | `ci.yml:50-64`: `validate_sbom.py` structural + `jsonschema==4.23.0` + official schema fetch/validate; local schema validation has 0 errors. The CI run was not observed. |
| **#18 LOW–MEDIUM — no Windows CI** | **Closed (with a target note)** | `ci.yml:93-113` adds a `windows-test` job; the commands are valid YAML. The job's default MSVC toolchain is not exactly the Windows GNU release target (§4.4). |
| **#20 LOW — README fuzz link goes to `ci.yml`** | **Closed** | `README.md:151-154` and `README.tr.md:151-155` now link to `.github/workflows/fuzz.yml`. |
| **#21 LOW — ROADMAP old "Ongoing vB-0.5" and missing `valid_mutations`** | **Partially closed** | The heading/version was updated to vB-0.6, but Ongoing item 3 at `docs/ROADMAP.md:268-282` / `.en.md:274-288` still lists only `inspect, decrypt, public_keys, identity, verify`; `valid_mutations` is missing. |
| **#22 LOW–MEDIUM — `--force` delete-before-persist data loss** | **Closed (with a residual note)** | `src/main.rs:391-448`: `persist_noclobber`, same-directory backup `rename`, restore on error; the old `remove_file(out)` path is gone. `tests/cli.rs` 4 CLI tests (force-less/force) passed. After `Ok`, `let _ = fs::remove_file(&backup)` swallows a cleanup error; there is also no persistent fault-injection test (§4.5). |
| **#19 LOW — actions not pinned to commit SHA; cargo-fuzz version not fixed** | **Open / known risk** | `ci.yml` and `fuzz.yml` still use tags such as `@v4`, `@stable`, `@v2`, `@v2.1.5`; `fuzz.yml:29` `cargo install cargo-fuzz --locked` does not pin a version. Not closed; an accepted open risk within vB-0.6 scope. |
| **#26 LOW — no license selected** | **Open / known risk** | `README.md` "No license has been selected yet / all rights reserved"; there is no `license` in `Cargo.toml` and no `LICENSE` file. Not closed; a decision before v1.0. |

## 4. Findings (in order of severity)

### 4.1 LOW–MEDIUM — `package_release.py` clean-tree/tag check is fail-open

- `scripts/package_release.py:72` uses `git status --porcelain --untracked-files=no`: **untracked** files are ignored completely. Yet RELEASE_PROCESS says "the working tree must be clean"; an untracked `build.rs`/source file could affect the build, and the manifest would still point to that commit via the `git_commit` field. `--allow-dirty` also leaves no `dirty`/`allow_dirty` field in the manifest.
- `scripts/package_release.py:76-78`: no error is raised if the tag is missing; `tag_commit` stays empty and packaging continues, with only `"tag_commit_verified": false` written to the manifest (`:106`). I tried with an actual release name: `--tag vB-0.6-beta` (with no such tag at this commit) gave **exit 0**, `tag=vB-0.6-beta`, `tag_commit_verified=False`. For the `--tag ci` smoke this may be intentionally tolerated; however, the final release packaging step should stop when the tag is missing (a separate `--allow-untagged`/`--smoke` mode, or a tag requirement in the release command).
- `scripts/package_release.py:81-84`: the tag/version mapping is applied only for the pattern `vB-0\.(\d+)-beta`; `ci` or other free labels are accepted independently of the version; `archive_name` (`:93`) does not sanitize the tag/target-label. This is not a significant security vulnerability for a CLI-local tool, but a tag/target whitelist and filename validation should be added for automation.

**Impact:** The packaging/checksum mechanics are correct; the gap concerns the commit/tag assurance the manifest claims (supply-chain provenance). **Suggestion:** In final-release mode, require that the tag exists and `tag_commit==HEAD`; use `git status --porcelain` (including untracked files) or at least `--untracked-files=all`; add `dirty` and `allow_dirty` fields to the manifest to mark a dirty build explicitly. The `--tag ci` exception should be tied to a separate, explicit `--smoke` flag.

### 4.2 LOW–MEDIUM — vB-0.6 GitHub assets are described as "added" but do not exist yet

`docs/ROADMAP.md:254-256` says "**GitHub assets:** ... added to the vB-0.6 release"; `.en.md:261-263` says "the vB-0.6 release includes ..."; `release-notes/RELEASE_NOTES_vB-0.6-beta.md:31-35` says "assets added to the vB-0.6 GitHub release", and `.en.md:32-36` says "Assets attached to the vB-0.6 GitHub release". At the time of this audit there is **no** vB-0.6 release on GitHub; none of the main repo's 14 releases (v0.1–vB-0.5) has assets. The packaging infrastructure is ready; the actual release step will be done after this verification. The texts should say "ready/packaged" or conditionally "will be added when published"; after the assets are actually uploaded, verify and change to "added". This is an important release-order correction so that the closure of #16 does not become a slogan on the documentation side.

### 4.3 LOW — #21 is not fully closed: the Ongoing ROADMAP still does not count `valid_mutations`

`docs/ROADMAP.md:268-282` (EN `:274-288`) has the heading updated to vB-0.6, but item 3 still lists the fuzz targets as `inspect, decrypt, public_keys, identity, verify`. `valid_mutations`, added in vB-0.5 and documented in vB-0.6 as one of six targets, is missing from this current "Ongoing" list. README/ARCHITECTURE/TEST_ME and the release notes correctly list six targets; only the ROADMAP Ongoing list is incomplete. `valid_mutations` should be added, or this section should be moved to "completed".

### 4.4 LOW — Windows CI job is MSVC, release artifact is Windows GNU

`ci.yml:93-113` uses the default `dtolnay/rust-toolchain@stable` on `windows-latest`; GitHub's default host target for `windows-latest` is `x86_64-pc-windows-msvc`. Local verification and the `package_release.py` artifact target `windows-x86_64-gnu` (MinGW, `build.ps1`). The job commands are valuable if they run the Windows tests on MSVC, but they do not show that the GNU binary is validated in the same Windows CI environment. Pinning the target to `x86_64-pc-windows-gnu`, or specifying both targets in separate jobs/an explicit matrix, is recommended. Since the CI run was not observed here, this is a static scope note.

### 4.5 LOW — `--force` backup: the main data-loss path is closed, but cleanup errors are swallowed

`src/main.rs:391-448` now uses `persist_noclobber` + `rename(out, backup)` + `tmp.persist(out)` + on error `rename(backup, out)`; the old output is not deleted before persist fails, so the main data-loss window of the previous finding is closed. `tests/cli.rs:269-303` tests force-less protection and successful writing with `--force`; 37/37 tests passed. Remaining low notes:

- After a successful persist, `let _ = fs::remove_file(&backup)` (`main.rs:434`) swallows a backup-deletion error; if deletion fails, the old output (e.g. old plaintext in decrypt) may remain in the hidden file `.ad.sable-backup-<pid>-0`. For a user who expects old content to be lost with `--force`, this is now a backup leak; the error should be reported or at least warned about.
- If restore fails, the error message reports the backup path (`main.rs:442-447`), which is good; however, there is no automated test that actually triggers the persist/restore error paths. `--force` behavior under a file lock on PowerShell/Windows should be tested separately.

The main `--force` finding is **closed**; these items are low-severity residual robustness notes.

### 4.6 LOW — The test-summary image shows the expected result as "CI results / 0 broken links"

`docs/assets/test-summary-vB-0.6.en.png` (and its TR counterpart) shows `links — 0 broken relative links` and many `PASS` entries under the heading "RELEASE GATES / vB-0.6 · CI results". However, at commit `ba72926` there was no GitHub CI run/the commit was not pushed; because the verification reports did not exist yet, the main link scan gave **8 missing** (README EN/TR + vB-0.6 TR/EN release notes; `README.md:184` and `README.tr.md:186`). Even after this report is added, 4 remain missing because the EN report is absent. Even if the image is a "target/snapshot", it does not currently match the real state; before release it should be updated after CI is green and both reports are added, or labeled "expected CI gates". The test/binary numbers in the image (17/17, 37/38, 43, 115, 1,375,232 B) are correct according to the measurements.

## 5. Other observations and verified items

- In addition to structural checks, `validate_sbom.py` applies the official schema with `--schema`; the jsonschema version `4.23.0` in CI is a reasonable version, and the same SBOM gave 0 errors with the locally installed jsonschema. The schema URL fetched by CI from the network returns HTTP 200; still, the step must actually be run in CI.
- In the `package_release.py` `--tag ci` smoke, ZIP/manifest/SHA256SUMS are consistent; two generations with fixed timestamps gave the same hash. The `sha256sum -c SHA256SUMS` command in Linux CI is compatible with the `SHA256SUMS` line format. Since `sha256sum` is not available on Windows, hashes were verified with Python + PowerShell.
- Other than the `src/main.rs` `--force` fix, the Rust library/CLI code, Lab, SBOM, and dependencies did not change; the 37/38 test counts from vB-0.5 verification, Test Me 43, LockedKey/secret hygiene, and other known limits remain valid.
- `cargo deny check` gave only duplicate warnings; `deny.toml`'s wildcard/unknown-registry policy is preserved. There are no new normal/dev dependencies; metadata --offline --locked passed.
- Lab vB-0.6: `reduced_decrypt_rejects_more_than_rounds` checks a `ROUNDS + 1` call with `#[should_panic(expected = "rounds en fazla ROUNDS olabilir")]`; the 64-block × 10-round equivalence test remains as before. 17/17 tests, Python 9/9, fmt/clippy, and link check passed; README(.en) vB-0.6 (Bloo), 17 tests, and the release-notes link are correct. Lab `sl128` is still experimental research code with no security claim.
- GitHub API: main repo has 14 releases (v0.1–v0.9 + vB-0.1–vB-0.5), all bodies exactly match the current TR notes; there is no vB-0.6 release/tag; all old release asset counts are 0. Lab has five beta releases vB-0.1–vB-0.5. This is consistent with the limitation that vB-0.6 has not yet been released; however, it conflicts with the "added" texts in §4.2.

## 6. Remaining risks and pre-release notes

- **There is no code signing, signed checksum, or SLSA/build provenance.** `SHA256SUMS` is only an integrity check; it must come from a trusted channel. `RELEASE_MANIFEST.json` records environment/rustc/commit/hash, not trusted-publisher proof. The docs say this correctly.
- **Actual GitHub assets do not exist yet.** This verification and packaging smoke confirm pre-release preparation; after the vB-0.6 tag is pushed and assets are uploaded, the asset list/checksums must be verified separately.
- **CI runs could not be observed.** The YAML, commands, schema URL, and local counterparts were verified; because the Windows job is MSVC by default, it is not the exact same target as the Windows GNU release artifact. Release should not be made before CI is green.
- **Known BETA limits:** no independent external audit; no long/coverage-guided fuzz, SMT, side-channel, or different-platform matrix; long-lived `Identity`/signing keys are not locked; Argon2id memory/OS copies/Windows ACL/DPAPI/TPM/HSM are out of scope; `LockedKey` zeroizes only usable payload; `verify` validates only the signature transcript; Lab `sl128` is non-production.
- **Selected unclosed risks:** CI actions are not pinned to commit SHAs, and the `cargo-fuzz` version is not fixed (#19); no license has been selected / no `LICENSE` (#26). These were not closed in vB-0.6; they are documented open risks.

**Conclusion:** Positive vB-0.6 verification results: 37/37 Windows + 1/1 doc, clippy/fmt/Linux check/deny, 43 Test Me, two builds `a339c26c…` / 1,375,232 B, SBOM deterministic `dd3180…` with 139/140 + schema 0 errors, `validate_sbom.py --schema` exit 0, `package_release.py` smoke archive `11e599…` + all hashes consistent, Lab 17/17 + Python 9/9. Of the audit closures, #17 and #20 are closed; #16 preparation is complete but awaiting asset publication; #18 was added (MSVC target note); #22's main data-loss path was closed (cleanup residual note); #21 partially (ROADMAP Ongoing still does not count valid_mutations); #19/#26 open. The most important pre-release corrections are: **§4.1 package tag/untracked provenance fail-open**, **§4.2 saying "added" before assets were actually uploaded**, **adding the EN vB-0.6 report**, and **the low documentation/CI notes in §4.3–4.6**. I found no critical or high-severity new cryptographic/production code defect.

---

## Addendum — fix verification (2026-12-21, 00:36 +03:00)

**Status:** Main repo `main` is still `HEAD = ba72926`; the fixes are in the uncommitted working tree. Lab `c2a4558` is unchanged. In this addendum only this report file was changed. The EN vB-0.6 report arrived in the meantime and an EN switcher was added to the TR report. The first-round sections above record the time of the initial review; the current state is as follows.

| Previous finding | Verification of the final state | Result |
|---|---|---|
| §4.1 — `package_release.py` untracked/tag/dirty fail-open | `scripts/package_release.py:73-80`: `git status --porcelain` now includes untracked files; it errors if dirty and there is no `--allow-dirty`; it errors if the tag is missing without `--allow-untagged`; if a tag exists, equality with HEAD is still enforced. The manifest has `tag_commit_verified` and the new `working_tree_dirty` field. Tests: `--tag ci` (no flags) → **exit 1**, "working tree has uncommitted changes"; `--tag ci --allow-dirty` (no allow-untagged) → **exit 1**, "tag ci does not exist"; `--tag ci --allow-untagged --allow-dirty ...` → **exit 0**, manifest `tag=ci`, `tag_commit_verified=false`, `working_tree_dirty=true`; ZIP `testzip()` clean, all three `SHA256SUMS` lines correct (archive `c8e643be…`, manifest `5cfc14c0…`, SBOM `dd3180…`). CI smoke uses `--allow-untagged`. | **PASS** |
| §4.2 — vB-0.6 assets were described as "added" | `docs/ROADMAP.md:254-256` / `.en.md:261-263`: "will be uploaded with the vB-0.6 release" / "will include ... when published"; `release-notes/RELEASE_NOTES_vB-0.6-beta.md:31` / `.en.md:32`: "to be attached with its release" / "to be attached"; `CHANGELOG.md#turkce:25-26` / `.en.md:24-25`: "will be attached with the release" / "when published". They now say future/with publication; there is no vB-0.6 release/asset on GitHub yet (at verification time: 14 old releases, 0 assets). | **PASS (awaiting release step)** |
| §4.3 — `valid_mutations` was missing from the ROADMAP Ongoing fuzz list | `docs/ROADMAP.md:279-280`: "`inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations`"; `.en.md:285-286` has the same six targets. | **PASS** |
| §4.4 — Windows CI target MSVC / artifact GNU | `ci.yml:93-94`: a comment was added that the Windows job is MSVC test coverage and the release artifact is produced separately as `x86_64-pc-windows-gnu`; `docs/RELEASE_PROCESS.md:44-47` / `.en.md:45-47` have the same scope note. CI runs were still not observed here; the target difference is explicitly documented. | **PASS (documentation/CI scope note)** |
| §4.5 — after a successful `--force`, backup deletion errors were swallowed | `src/main.rs:434-439`: the `fs::remove_file(&backup)` error is now written to stderr via `eprintln!("UYARI: önceki çıktının geçici yedeği silinemedi ...")`; the operation is considered successful and the user is directed to delete the file safely. `build.ps1 test` again **37/37**, clippy `-DenyWarnings` and fmt exit 0; the force-less/force `tests/cli.rs` tests passed. A backup may remain; this is now an explicit warning, not silent. | **PASS (residual warning behavior)** |
| §4.1/§2.4 — RELEASE_PROCESS lacked the tag/clean-tree rule | `docs/RELEASE_PROCESS.md:59-62` / `.en.md:60-63`: it is written that the tag must exist and point to HEAD and that a clean tree is required by default; CI smoke deliberately uses `--allow-untagged`; `--allow-dirty` is only for local trials and `working_tree_dirty: true` will be visible in the manifest. | **PASS** |

**Link status:** `docs/research/independent-verification-vB-0.6.en.md` arrived (00:36); the TR report has an EN switcher. Current scan: **70 `.md`, 35 complete pairs, 70/70 switches, 732 relative links, 0 missing**. The previous 4 missing EN report links are closed; there are no new broken links.

**Remaining state:** The low/medium documentation and CI scope notes from the first round were fixed as described; the packaging provenance gates are now fail-closed. The real vB-0.6 tag, GitHub release, and asset upload will be done at the release step; CI runs were not observed here. #19 (action commit-SHA pinning / cargo-fuzz version) and #26 (license) continue as deliberately open risks. There is no code signing/SLSA; long fuzz/SMT/side-channel and other BETA limits are unchanged.
