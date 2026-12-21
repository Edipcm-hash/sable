# Sable vB-0.9 Beta (Johnny Bravo) — Independent Verification Report

> [Türkçe](independent-verification-vB-0.9.md) | **English**

- **Date:** 2026-12-21, 15:28–15:38 (+03:00)
- **Main repository:** `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = bd8310470db0f25f3de823fd517274b97b49e271` (`release prep: Sable vB-0.9 Beta (Johnny Bravo) - final beta, action SHA pins and release candidate checklist`); the working tree is clean, and the commit has not yet been pushed/tagged.
- **Lab repository:** `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = 048cbac998633f67bfbec1d85072e4ee4f9fb992`; GitHub `main` has the same SHA, public/pushed.
- **Scope:** Only this new report file was created; no other file was changed. No long fuzz/SMT/side-channel campaign was run; CI runs could not be observed here. vB-0.9 tag/release/assets do not exist yet.

## 1. PASS/FAIL table

| # | Check | Result | Evidence |
|---:|---|---|---|
| 1 | Baseline and repositories | PASS | Main `bd83104`, clean, not pushed/tagged; Lab `048cbac`, clean, GitHub `main` the same; no vB-0.9 release |
| 2 | Scope after vB-0.8 (`fdfa8e9..bd83104`) | **PASS** | 32 files changed: only CI workflows, CHANGELOG/README/SECURITY/ARCHITECTURE/THREAT_MODEL/ROADMAP/release-notes/RELEASE_CHECKLIST, the Cargo version, SBOM, visuals, and the `fuzz/Cargo.lock` version. `src/`, `tests/`, `examples/`, `scripts/`, fuzz target sources, and the dependency graph did not change; consistent with the "no new features" claim |
| 3 | Root tests (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 12 unit + 5 ACVP + 4 CLI + 1 known_answer + 1 json_contract + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **38/38**, exit 0 |
| 4 | Doc tests | **PASS** | `cargo test --doc --offline --locked --quiet`: 1/1, exit 0 |
| 5 | Clippy + fmt | **PASS** | `clippy --all-targets -DenyWarnings` exit 0; `cargo fmt --check` exit 0 |
| 6 | Linux target + cargo deny | **PASS** | Linux `cargo check --all-targets --offline` exit 0; `cargo deny check`: advisories/bans/licenses/sources ok, only **12 duplicate** warnings |
| 7 | Test Me v2 | **PASS** | With the `sable 0.9.0-beta.1` release binary, `Sable Test Me v2 smoke`: **PASS: 43 checks in 0.1s**, exit 0; no temporary folder remained |
| 8 | Reproduction | **PASS (controlled environment)** | `check_reproducible.py --offline` exit 0; both builds `cbfbd61ef0005ce957b1f736f742cd3b6b2fd89bee290cd06762397fbc844642`, **1,375,744 bytes** |
| 9 | Version / lock / metadata / dependency | **PASS** | Cargo.toml + root Cargo.lock + fuzz/Cargo.lock → `0.9.0-beta.1`; root + fuzz metadata `--offline --locked` exit 0; six fuzz bins (`decrypt, identity, inspect, public_keys, valid_mutations, verify`); no new normal/dev dependencies |
| 10 | SBOM generation and schema | **PASS** | Committed + new generation are byte-identical: SHA-256 `a24efe19ba803f8d8dc7359e13d3b2e7b36b627d31ff0780d44d1b56a127b98c`; root `sable@0.9.0-beta.1`, **139 components / 140 nodes**; `validate_sbom.py` structural + `--schema target/bom-1.5.schema.json` exit 0, 0 errors |
| 11 | Python scripts | **PASS** | `python -m py_compile scripts/check_reproducible.py scripts/generate_sbom.py scripts/test_me.py scripts/validate_sbom.py scripts/package_release.py` exit 0 |
| 12 | CI pins — scope | **PASS** | `ci.yml` 14 + `fuzz.yml` 3 = **17 `uses:` lines**; all are pinned to 40 hex commit SHAs, with no tag/branch pins remaining; the YAML is valid (`test, audit, windows-test, deny, reproducible` / `fuzz`) |
| 13 | CI pins — SHA correctness | **PASS** | Verified with `git ls-remote`: actions/checkout `11d5960a…` = v4; dtolnay/rust-toolchain stable `e3de266d…` and nightly `433b3478…`; actions/upload-artifact `ea165f8d…` = v4; rustsec/audit-check `69366f33…` = v2.0.0. Swatinem/rust-cache v2 annotated tag object `e9d7b9f1…` → peeled commit **`d1527c8f…`**; EmbarkStudios/cargo-deny-action v2.1.5 tag object `bf6969bd…` → peeled commit **`bb119f76…`**; the pins in the workflows match these commits |
| 14 | cargo-fuzz version pin | **PASS** | `fuzz.yml:29` `cargo install cargo-fuzz --version 0.13.2 --locked`; crates.io API: **0.13.2 exists and is not yanked** (published 2026-06-09); the six-target loop and `cargo +nightly fuzz run "$target"` commands are preserved as before; there is no long-campaign claim |
| 15 | RELEASE_CHECKLIST numbers/claims | **FAIL (low–medium, §3.1)** | The numbers are correct: 38/39, 12 unit, 43 Test Me, 115 ACVP, 19 Lab, 139/140, root 0.9.0-beta.1, 12 duplicate, `cbfbd61e…` / 1,375,744 B. However, the independent-verification and 0-missing-link boxes are checked before the report/EN translation; the Lab simultaneous-release box is also checked while there is no Lab vB-0.9 tag/release (§3.1) |
| 16 | RELEASE_CHECKLIST release-day steps | **PASS (content)** | Section 4's numbered steps (`tag`, packaging, CI, four assets, release titles) are clearly to be executed on release day; they are not marked "done" with a checkbox; §5–§6 correctly state the known limits and v1.0 open gates |
| 17 | v1.0 gate and automatic release | **PASS** | `docs/ROADMAP_v1.0_STABLE_UNTESTED.md/.en.md` entry gate is open with `[ ]` conditions; ROADMAP.md:333 / .en.md:337 says "does not come automatically with vB-0.9"; release notes `.md:30` / `.en.md:28`, CHANGELOG, and checklist §5 use the same language; there is no v1.0 completed claim |
| 18 | README(.tr) | **PASS (one low note §3.2)** | vB-0.9 Beta (Johnny Bravo) — BETA (release candidate), RELEASE_CHECKLIST link, release notes, 38/39, 19 Lab, Test Me v2, release names; the version-specific reproducibility hash is not in README, but is in the release notes (§3.2) |
| 19 | CHANGELOG / ROADMAP / security docs | **PASS** | CHANGELOG `[vB-0.9 Beta] (Johnny Bravo)`; ROADMAP vB-0.9 row + Completed + Ongoing; SECURITY/ARCHITECTURE/THREAT_MODEL vB-0.9 heading; Johnny Bravo is a real/popular CN character; the v0.1–v0.9 + vB-0.1–vB-0.8 names are preserved |
| 20 | Release notes and indexes | **PASS** | Main `release-notes/` has **38 files** = 36 notes (18 versions × TR/EN) + 2 indexes; the index has **18 rows**; vB-0.9 TR/EN and its row exist. Lab `release-notes/` has **20 files** = 18 notes (9 beta × TR/EN) + 2 indexes; the index has **9 rows** |
| 21 | Visuals | **PASS** | `test-summary-vB-0.9.{en,tr}.png` and `fuzz-targets-vB-0.9.{en,tr}.png` exist/linked; the test image correctly shows **38/39, 43, 115, 19/19, Johnny Bravo, 21 Dec 2026, 1,375,744 B** and "release candidate is checked for / CI gate / relative link check"; the fuzz map has six targets and no `NEW` label; the container SVG/PNG has a vB-0.9 Beta (Johnny Bravo) badge; I opened and verified the EN test/fuzz/container PNGs and the TR test PNG |
| 22 | Main link scan (before report) | **FAIL (expected)** | **88 `.md`**, 44 complete pairs, 88/88 switches, **982 relative links**, **8 missing** — all are the not-yet-written vB-0.9 report: README EN/TR (2), RELEASE_CHECKLIST EN/TR (2), vB-0.9 TR/EN notes (4) |
| 23 | Main links after this report | **FAIL (low–medium, awaiting EN report)** | **89 `.md`**, 44 complete pairs + 1 unpaired TR report; 982 relative links, the remaining **4 missing**: `README.md:192`, `docs/RELEASE_CHECKLIST.en.md:45`, `release-notes/RELEASE_NOTES_vB-0.9-beta.en.md:64,122` → EN report |
| 24 | GitHub release status | **PASS (release limitation)** | Main repo has **17 releases** (v0.1–v0.9 + vB-0.1–vB-0.8); 17 bodies exactly match the current TR notes; vB-0.6, vB-0.7, and vB-0.8 have 4 assets each, the others 0; no vB-0.9. Lab has eight beta releases vB-0.1–vB-0.8, no vB-0.9 |
| 25 | Lab vB-0.9 | **PASS** | `sl128` **0.2.2**; **7 library + 12 integration = 19/19**; Python **9/9**; fmt/clippy exit 0; links **76 md / 286 relative links / 0 missing**; no `sl128` source/test change after vB-0.8; README(.en) vB-0.9 (Johnny Bravo), 19 tests, release-notes link; GitHub `main` `048cbac` |
| 26 | Supply-chain CI | **PASS (static; no CI run)** | `ci.yml` preserves SBOM validation/schema, `package_release.py --allow-untagged` smoke, `sha256sum -c`, `windows-test`, audit/deny/reproducible steps; the workflow commands are the same as vB-0.8; only action pins/cargo-fuzz version changed |

## 2. Scope and supply-chain review

### 2.1 The "no new features" claim

`git diff --name-status fdfa8e9..bd83104` shows 32 files; `src/`, `tests/`, `examples/`, `scripts/`, fuzz targets, and the Cargo dependency list are absent from this diff. The changes are CI workflows, version texts (CHANGELOG/README/SECURITY/ARCHITECTURE/THREAT_MODEL/ROADMAP/release-notes/RELEASE_CHECKLIST), the Cargo version (`0.9.0-beta.1`), lock files, SBOM, and visuals. Therefore, the **"final beta / release candidate, no new features"** claim is correct; test counts (38/39) and CLI/format behavior did not change.

### 2.2 Action SHA pins

All `uses:` lines in `ci.yml` and `fuzz.yml` are in the form `owner/repo@<40 hex>`; no short pins such as `@v4`, `@stable`, `@nightly`, or `@v2` remain. `git ls-remote` results:

- `actions/checkout` v4 → `11d5960a326750d5838078e36cf38b85af677262` (matched).
- `dtolnay/rust-toolchain` stable → `e3de266d830a87de7ef0d2a8fd0427848d6e58f1`; nightly → `433b34784f5b975f1a98afdfcd8723899f9db394` (branch heads matched).
- `actions/upload-artifact` v4 → `ea165f8d65b6e75b540449e92b4886f43607fa02` (matched).
- `rustsec/audit-check` v2.0.0 → `69366f33c96575abad1ee0dba8212993eecbe998` (matched).
- `Swatinem/rust-cache` v2 annotated tag object `e9d7b9f1…`; **peeled commit** `d1527c8f67ef9af357290475d4af4b0fab8f12e0` = the workflow pin (matched).
- `EmbarkStudios/cargo-deny-action` v2.1.5 annotated tag object `bf6969bd…`; **peeled commit** `bb119f768ea239e765aeaef5769558d4f21213aa` = the workflow pin (matched).

The version names in the comments are consistent with the tags to which these commits belong. The workflows are valid via `yaml.safe_load`; `ci.yml` has five jobs, `fuzz.yml` one job. `fuzz.yml:29` `cargo install cargo-fuzz --version 0.13.2 --locked`; I verified on crates.io that 0.13.2 exists and is not yanked. The fuzz loop runs six targets with the same commands; there is no long-fuzz campaign claim. **Action pinning and the cargo-fuzz version pin are closed.**

## 3. Findings (in order of severity)

### 3.1 LOW–MEDIUM — RELEASE_CHECKLIST marks several pre-release gates `[x]` before they happen

`docs/RELEASE_CHECKLIST.md:44-45` / `.en.md:45-46`:

- `- [x] Bağımsız doğrulama — vB-0.9 raporu (research/independent-verification-vB-0.9.md)` — at commit time the report file **did not exist**; this TR report partially satisfies it, but the EN report is still missing.
- `- [x] Göreli bağlantılar — tüm belgelerde 0 eksik.` — the scan before the report gave **8 missing** (README EN/TR 2, checklist EN/TR 2, vB-0.9 TR/EN notes 4); even after this report **4 remain missing** because of the EN report. The claim in the checklist only becomes true after the EN translation and verification are complete.
- `docs/RELEASE_CHECKLIST.md:49-50` / `.en.md:50-51`: `- [x] Lab vB-0.9 Beta ... aynı gün/aynı etiketle eşzamanlı yayınlanır` — on GitHub Lab has the eight releases vB-0.1–vB-0.8, and **there is no vB-0.9 tag/release**; this can only be verified at the release step.

The checklist's **§4 "Release-day steps" are numbered/non-checkbox and written in the future tense; they do not mark them as "done" — it is honest in this respect.** However, the `[x]` marks above in §2/§3 present states that cannot be verified before release day as complete; they should be `[ ]` and checked only after the real verification/EN report/asset upload. Because this is a release-gate document, it is a low–medium severity finding.

### 3.2 LOW — README lacks the version-specific reproducibility hash/size (present in the release notes)

`README.md` / `README.tr.md` only explain what `check_reproducible.py` does and the controlled same-environment limit (`README.md:166-172`, TR:170-174); **the `cbfbd61e…` hash and 1,375,744 B size do not appear in README**. This information is correctly present in the vB-0.9 release notes (`RELEASE_NOTES_vB-0.9-beta.md:60`, EN:58); details are referred to the release notes. It is reasonable for README to be a high-level summary; however, if the version candidate's verifiable hash/size is expected in README as users might expect, it should be added. (Not a date/number error; a low-priority documentation omission.)

## 4. Release checklist and v1.0 gate

- **Numbers are correct:** Checklist 38 Windows / 39 Unix tests (12 unit + 1 KAT + 1 JSON contract and others), doc 1/1, clippy/fmt, Linux check, deny 12 duplicate, ACVP 115, Test Me v2 43, Lab 19, SBOM root 0.9.0-beta.1 / 139-140, repro `cbfbd61e…` / 1,375,744 B; consistent with the measurements.
- **v1.0 is not automatic:** The `docs/ROADMAP_v1.0_STABLE_UNTESTED.md/.en.md` entry gate and risk/stop conditions are still open; `docs/ROADMAP.md:333` / `.en.md:337` say "v1.0 Stable Untested is a separate release; it does not come automatically with the vB-0.9 release"; release notes `.md:30` / `.en.md:28`, CHANGELOG `.md:24` / `.en.md:23`, and checklist §5–§6 say the same. There is no completed/shipped v1.0 claim.
- **Open gates:** The license decision, external evaluation/independent audit, long/multi-environment fuzz, side-channel/memory scope, code signing/SLSA, and a separate v1.0 release note are listed as `[ ]` correctly in the checklist; the BETA unaudited and Windows GNU-only artifact limits are correct.
- **Checklist links/translation:** TR/EN structure and numbers are the same; checklist links other than the link scan (COMPATIBILITY, JSON_CONTRACT, README license, ROADMAP v1.0) resolve; the missing links are only the not-yet-written vB-0.9 verification report.

## 5. Version, documentation, visual, and Lab summary

- **Johnny Bravo** is a real/popular Cartoon Network character; README(.tr) vB-0.9 Beta (Johnny Bravo), BETA/release candidate, RELEASE_CHECKLIST link, release notes, 38/39 and 19 Lab; CHANGELOG `[vB-0.9 Beta] (Johnny Bravo)`; ROADMAP vB-0.9 row + Completed + Ongoing; SECURITY/ARCHITECTURE/THREAT_MODEL vB-0.9 heading; the v0.1–v0.9 + vB-0.1–vB-0.8 names are preserved.
- **Release notes:** Main 38 files (36 notes + 2 indexes), index 18 rows; Lab 20 files (18 notes + 2 indexes), index 9 rows. Lab README vB-0.9 (Johnny Bravo), 19 tests, `sl128` 0.2.2; no sl128 source/test diff after Lab vB-0.8; GitHub `main` `048cbac`.
- **Visuals:** The vB-0.9 test summary and fuzz map PNGs exist/in README; the test summary in EN/TR correctly has 38/39, 43, 115, 19/19, Johnny Bravo, 21 Dec 2026, 1,375,744 B and "release candidate is checked for / CI gate / relative link check"; the fuzz map has six targets and no `NEW` label; the container SVG/EN PNG has a vB-0.9 Beta (Johnny Bravo) badge. I found no old character/version remnants.
- **GitHub:** Main has 17 releases (v0.1–v0.9 + vB-0.1–vB-0.8); 17 bodies exactly match the current TR notes; vB-0.6, vB-0.7, and vB-0.8 have 4 assets each, the other 14 have 0; no vB-0.9. Lab has the eight releases vB-0.1–vB-0.8; no vB-0.9. Tag/release/assets await the release step.
- **Tests:** Root 38/38 Windows, doc 1/1, clippy/fmt/Linux check/deny passed; Test Me v2 43 PASS; Lab 19/19 + Python 9/9; SBOM `a24efe19…` 139/140 + schema 0 errors; repro `cbfbd61e…` / 1,375,744 B. `src/`, `tests/`, `examples/`, `scripts/`, and fuzz target sources did not change in vB-0.9; therefore, the JSON contract test, `--force` fix, SIDE_CHANNEL probes, and other behavior from vB-0.8 verification remain valid as-is.

## 6. Remaining risks and pre-release notes

- **Open:** The §3.1 checklist `[x]` marks should be fixed; the EN vB-0.9 report does not exist yet, so the EN links are broken. vB-0.9 tag/release/asset upload and a CI run have not been done; the checklist's independent-verification and Lab simultaneous-release marks only become correct at the release step.
- **Remaining risks:** No license selected / no `LICENSE`; no external independent test/audit; no long/multi-environment fuzz, SMT/formal verification, comprehensive side-channel/measurement and masking; no code signing, signed checksum, SLSA/build provenance; Windows x86_64 GNU artifact only; BETA unaudited; `LockedKey` zeroizes only usable payload, and long-lived Identity/signing, Argon2id memory, and shared/IKM buffers are not locked; `verify` validates only the signature transcript; Lab `sl128` is non-production.
- **Action pin risk:** closed as verified (17/17 `uses:` have 40 hex SHAs; all seven action/ref pins match upstream; cargo-fuzz 0.13.2 exists and `--locked` is used). The remaining CI risk is that actual GitHub runs were not observed.
- This report is local test/static review and upstream pin verification; it is not an independent external security audit. The v1.0 tag is not issued with this release.

**Conclusion:** vB-0.9's scope is consistent with the "no new features" claim; source/test/CLI/cryptography did not change, only CI supply-chain pins, version/documentation/visuals changed. All 17 action `uses:` pins were verified against upstream SHAs (peeled commits were used for annotated tags), and cargo-fuzz 0.13.2 is real and not yanked. 38/38 Windows tests, doc 1/1, clippy/fmt/Linux check/deny, Test Me v2 43, SBOM `a24efe19…` 139/140 + schema 0 errors, repro `cbfbd61e…` / 1,375,744 B, and Lab 19/19 + 76 md/286 links/0 missing passed. The findings are low severity: **RELEASE_CHECKLIST marks the independent-verification/0-missing-links/Lab simultaneous-release boxes `[x]` before they happen (§3.1)** and **README lacks the version-specific hash/size (§3.2; present in the release notes)**. I found no critical or high-severity new code/cryptographic security defect.

---

## Addendum — fix verification (2026-12-21, 15:32 +03:00)

**Status:** Main repo `HEAD` is still `bd83104`; the fixes are in the uncommitted working tree. Only this report file was changed. The TR report has an EN switcher; the EN vB-0.9 report has not arrived yet.

| Previous low finding | Verification of the final state | Result |
|---|---|---|
| §3.1 RELEASE_CHECKLIST marked the independent verification, 0 missing links, and Lab simultaneous-release items as `[x]` | `docs/RELEASE_CHECKLIST.md:44-46` / `.en.md:45-47`: these three items are now neutral text rather than checkboxes — independent verification/TR-EN reports/the final link scan **are verified at the release step**, and relative links **must be 0 missing at the release step**. `RELEASE_CHECKLIST.md:51-54` / `.en.md:51-54`: Lab matching is written in the future tense to be released at the release step. §4 release-day steps were already numbered/future tense and remain so. Gates are no longer shown as completed before they happen. | **PASS** |
| §3.2 README lacked the version-specific reproducibility hash/size | `README.md:172-173`: "The vB-0.9 controlled check produced `cbfbd61e…` (1,375,744 bytes); see the release notes for the full hash and scope." `README.tr.md:174-175`: "vB-0.9 kontrollü kontrolü `cbfbd61e…` (1.375.744 bayt) üretti; tam hash ve kapsam için sürüm notlarına bakın." The full hash `cbfbd61ef0005ce957b1f736f742cd3b6b2fd89bee290cd06762397fbc844642` is consistent with the 1,375,744 B measurement; the full hash is available in the release notes. | **PASS** |

**Verification scope:** The changed files are only README.md/README.tr.md and the two RELEASE_CHECKLIST files; code, tests, CI, SBOM, and Lab did not change. Previous 38/38 Windows tests, Test Me v2 43, SBOM `a24efe19…` 139/140 + schema 0 errors, repro `cbfbd61e…` / 1,375,744 B, action SHA pins, and Lab 19/19 results remain valid.

**Link status:** The TR report has an EN switcher; the EN report does not exist yet. Current scan: **89 `.md`**, 44 complete pairs + 1 unpaired TR report, **983 relative links**, **5 missing** — `README.md:192`, `docs/RELEASE_CHECKLIST.en.md:45`, the TR report's EN switcher, `release-notes/RELEASE_NOTES_vB-0.9-beta.en.md:64,122`. When the EN report arrives, the expected state is **90 `.md` / 45 complete pairs / 984 relative links / 0 missing**.

**Remaining state:** The two low findings were closed. The actual vB-0.9 tag/release/asset upload and CI run await the release step; the CHECKLIST items to be verified at the release step depend on that. Previous risks remain unchanged: no license, no external independent test/audit, no long fuzz/SMT/side-channel, no code signing/SLSA; action pinning and cargo-fuzz 0.13.2 pin were verified.
