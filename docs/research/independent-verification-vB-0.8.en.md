# Sable vB-0.8 Beta (Edd) — Independent Verification Report

> [Türkçe](independent-verification-vB-0.8.md) | **English**

- **Date:** 2026-12-21, 01:02–01:12 (+03:00)
- **Main repository:** `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = 936e05cc1ea095acde88c5992c66f21b57719d3e` (`release prep: Sable vB-0.8 Beta (Edd) - JSON contract, compatibility matrix and Test Me v2`); the working tree is clean, and the commit has not yet been pushed/tagged.
- **Lab repository:** `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = 2950c1f25d409558c8f6e5c7fdc454d19f80a787`; GitHub `main` has the same SHA, public/pushed.
- **Scope:** Only this new report file was created; no other file was changed. No long fuzz/SMT/side-channel campaign was run; CI runs could not be observed here. vB-0.8 tag/release/assets do not exist yet.

## 1. PASS/FAIL table

| # | Check | Result | Evidence |
|---:|---|---|---|
| 1 | Baseline and repositories | PASS | Main `936e05c`, clean, not pushed/tagged; Lab `2950c1f`, clean, GitHub `main` the same; no vB-0.8 release |
| 2 | Root tests (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet` twice: 12 unit + 5 ACVP + 4 CLI + 1 known_answer + 1 json_contract + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **38/38**, both runs exit 0 |
| 3 | Doc tests | **PASS** | `cargo test --doc --offline --locked --quiet`: 1/1, exit 0 |
| 4 | Clippy + fmt | **PASS** | `clippy --all-targets -DenyWarnings` exit 0; `cargo fmt --check` exit 0 |
| 5 | Linux target + cargo deny | **PASS** | Linux `cargo check --all-targets --offline` exit 0; `cargo deny check`: advisories/bans/licenses/sources ok, only 12 duplicate warnings |
| 6 | Test Me v2 smoke | **PASS** | With the `sable 0.8.0-beta.1` release binary, `Sable Test Me v2 smoke`; **PASS: 43 checks in 0.1s**, exit 0; no temporary folder remained |
| 7 | Test Me `--help` / `--keep` | **PASS** | `--help` exit 0, options `--binary/--timeout/--work-dir/--keep`; `--work-dir ... --keep` → 43 PASS, the 15-file folder was preserved and I cleaned it |
| 8 | Reproduction | **PASS (controlled environment)** | `check_reproducible.py --offline` exit 0; both builds `79e30ac90608517d4f601e31c03fed57ecf50368fb168bf4e97656c12dd5b501`, **1,375,744 bytes** |
| 9 | Version / lock / metadata / fuzz | **PASS** | Cargo.toml + root Cargo.lock + fuzz/Cargo.lock → `0.8.0-beta.1`; root + fuzz metadata `--offline --locked` exit 0; six fuzz bins (`decrypt, identity, inspect, public_keys, valid_mutations, verify`); no new normal/dev dependencies |
| 10 | SBOM generation and schema | **PASS** | Committed + new generation are byte-identical: SHA-256 `fcfa9c8cb58ba77a3c91e99b304350c1e28b289b0cef011ab2b34f06839ac78d`; root `sable@0.8.0-beta.1`, **139 components / 140 nodes**; `validate_sbom.py` structural + `--schema target/bom-1.5.schema.json` exit 0, 0 errors |
| 11 | Python scripts | **PASS** | `python -m py_compile scripts/*.py` (5 scripts) exit 0 |
| 12 | CLI JSON contract — real outputs | **PASS** | With independently generated synthetic identities/containers: `verify --json` has exactly 4 fields (`signer_pinned` true with `--from`, false without), `inspect --json` exactly 7 fields (v2 `signature_present=true`, v1 `false`, `signature_verified=false`), `identity --json` recipient 4 fields / signer 3 fields; the hex values are 32/64 lowercase characters; values match the tables in the document |
| 13 | Error behavior | **PASS (one low UX note §3.5)** | In the independent test, `verify` v1, wrong `--from` key, and missing/corrupt `inspect`/`identity` inputs: exit 1, stdout **empty**, stderr non-empty. `json_contract.rs` verifies the same for one error path after the full load/setup |
| 14 | Scope of `tests/json_contract.rs` | **PASS (coverage note §3.4)** | Full key set (`BTreeSet` equality), types (`is_string/is_number/is_boolean`), hex length+lowercase, recipient/signer distinction, `signer_pinned=true`, and tampered `verify` error stdout/stderr checks are present. It passed with build.ps1 twice; however, there are no additional cases for the branches below |
| 15 | Test Me v2 contract assertions | **PASS** | `TEST_ME_VERSION=2`; complete `VERIFY_KEYS`, `INSPECT_KEYS`, `RECIPIENT_KEYS`, and `SIGNER_KEYS` sets; `is_hex` 32/64 lowercase; `Harness.run` requires empty stdout and non-empty stderr on every `expect != 0` call; the 43-check count is preserved |
| 16 | `docs/TEST_ME` v2 description | **PASS** | `.md:14,29-42` / `.en.md:14,30-43`: v2 smoke, complete JSON field/type/hex, error stdout/stderr scope; the negative-coverage note is current (stderr content and JSON error schemas out of scope); 43 checks are correct |
| 17 | JSON_CONTRACT document | **PASS** | `docs/JSON_CONTRACT.md/.en.md`: inspect 7 fields/types, verify 4 fields, identity recipient/signer, hex 32/64, `signature_present`/`signature_verified`, v1 rejection, error exit; consistent with the real outputs and `tests/json_contract.rs` |
| 18 | COMPATIBILITY matrix | **PASS** | `docs/COMPATIBILITY.md/.en.md`: v1/v2 container read/write, v1/v2 `.sdrk`, `.sdrpub` `sable-pub-v1:` / `.sigpub` `sable-sign-pub-v1:`, keygen v2, no `--sign` with a v1 identity, verify v1 rejection, chunk 65536/suite 1, and the versioning/freeze-candidate language are consistent with the code; it is explicit that there is no security/backward-compatibility guarantee |
| 19 | README(.tr) | **PASS** | vB-0.8 Beta (Edd), 38/39 Rust tests, 19 Lab tests, JSON_CONTRACT/COMPATIBILITY links (in both languages), Test Me v2 43, release-notes link, release names; the four+ probe link is preserved in SIDE_CHANNEL |
| 20 | CHANGELOG / ROADMAP / security docs | **PASS** | CHANGELOG `[vB-0.8 Beta] (Edd)`; ROADMAP vB-0.8 row + Completed + Ongoing; SECURITY/ARCHITECTURE/THREAT_MODEL headings/version vB-0.8; **Edd** ("Double D", Ed, Edd n Eddy) is a real/popular CN character; the v0.1–v0.9 + vB-0.1–vB-0.7 names are preserved |
| 21 | Release notes and indexes | **PASS** | Main `release-notes/` has **36 files** = 34 notes (17 versions × TR/EN) + 2 indexes; the index has **17 rows**; vB-0.8 TR/EN and its row exist. Lab `release-notes/` has **18 files** = 16 notes (8 beta × TR/EN) + 2 indexes; the index has **8 rows**; both correctly list the version |
| 22 | Main link scan (before report) | **PASS/FAIL (expected)** | **82 `.md`**, 41 complete pairs, 82/82 switches, **894 relative links**, **6 missing** — all are not-yet-written vB-0.8 report links: README EN/TR (2) + vB-0.8 TR/EN notes (4) |
| 23 | Main links after this report | **FAIL (low–medium, awaiting EN report)** | **83 `.md`**, 41 complete pairs + 1 unpaired TR report; 894 relative links, the remaining **3 missing**: `README.md:191`, `release-notes/RELEASE_NOTES_vB-0.8-beta.en.md:69,122` → EN report |
| 24 | Visuals — files and numeric values | **PASS (two low visual findings §3.1–3.3)** | `test-summary-vB-0.8.{en,tr}.png`, `fuzz-targets-vB-0.8.{en,tr}.png` exist/linked; the test images have the correct **38/39, 43, 115, 19/19, Edd, 21 Dec 2026, 1,375,744 B**; the phrases "what the release candidate is checked for/CI gate/relative link check" are present; however, the release-gate box still has the old 37/38, and the container badge is wrong (below) |
| 25 | GitHub release status | **PASS (release limitation)** | Main repo has **16 releases** (v0.1–v0.9 + vB-0.1–vB-0.7); all 16 bodies exactly match the current TR notes; vB-0.6 and vB-0.7 each have 4 assets (SBOM/manifest/SHA256SUMS/zip), the others 0; no vB-0.8. Lab has vB-0.1–vB-0.7 releases |
| 26 | Lab vB-0.8 | **PASS** | `sl128` **0.2.2**; **7 library + 12 integration = 19/19**; Python **9/9**; fmt/clippy exit 0; links **74 md / 272 relative links / 0 missing**; the new `key_schedule_is_deterministic_and_has_round_keys` checks equality of two `expand_key` calls + `round_keys.len()==ROUNDS`; README(.en) vB-0.8 (Edd), 19 tests, release-notes link; GitHub `main` `2950c1f` |
| 27 | Supply-chain CI | **PASS (static; no CI run)** | `ci.yml` is valid; SBOM validation/schema, `package_release.py --allow-untagged` smoke, `sha256sum -c`, and `windows-test` steps remain as before; there is no change in the vB-0.8 commit that breaks these steps |

## 2. JSON contract, test, and Test Me v2

### 2.1 Document–real CLI comparison

I verified via the release binary with a synthetic identity:

- `verify signed.sdr --json` (no pin): the exact field set `{format_version, signature_verified, signer_fingerprint_hex, signer_pinned}`; `format_version=2`, `signature_verified=true`, `signer_pinned=false`, 64-character lowercase fingerprint. With `--from alice.sigpub`, the same output and `signer_pinned=true`.
- `inspect signed.sdr --json`: exactly 7 fields; `version=2`, `suite=1`, `chunk_size=65536`, `file_id_hex` 32 lowercase hex, `recipients` with the single field `recipient_id_hex` (32 lowercase hex), `signature_present=true`, `signature_verified=false`. `inspect unsigned.sdr --json`: `version=1`, `signature_present=false`, `signature_verified=false`; the other fields are the same.
- `identity alice.sdrpub --json`: `{kind:"recipient", recipient_id_hex(32), fingerprint_hex(64), size_bytes:1216}`; `identity alice.sigpub --json`: `{kind:"signer", fingerprint_hex(64), size_bytes:1984}`, with no `recipient_id_hex`.
- Error cases: `verify unsigned.sdr --json` (v1), `verify signed.sdr --from alice.sdrpub --json` (wrong key type), and missing/corrupt `inspect`/`identity` inputs → exit **1**, stdout **empty**, stderr non-empty. This is consistent with `docs/JSON_CONTRACT.md/.en.md`.

### 2.2 Binding power of `tests/json_contract.rs`

The test is a single integration function (`tests/json_contract.rs:54-218`) and generates a synthetic v2 signed container; for recipient/signer identity, v2 inspect, and pinned verify outputs it checks the **exact key set**, JSON types, and hex length/lowercase; for `signer` it verifies the absence of `recipient_id_hex`, `signature_present=true`/`signature_verified=false`, and `signer_pinned=true`. On a tampered signed file, for `verify --json` it checks exit !=0, empty stdout, non-empty stderr. The root test was run twice; `json_contract` passed 1/1 both times (38/38 total). The test is binding enough to catch strict field-name/hex breakage; however, the coverage gaps are in §3.4.

### 2.3 Test Me v2

At the start of `scripts/test_me.py`, `TEST_ME_VERSION=2`; it has `VERIFY_KEYS`, `INSPECT_KEYS`, `RECIPIENT_KEYS`, and `SIGNER_KEYS` sets, and an `is_hex(value,length)` lowercase check. In failed commands with `expect != 0`, `Harness.run` requires stdout to be empty after `strip()` and stderr to be non-empty after `strip()`. With the release binary: `PASS: 43 checks in 0.1s`, exit 0; `--help` shows four options; with `--work-dir ... --keep`, a 15-file folder was preserved (I cleaned it). `docs/TEST_ME.md/.en.md` correctly explain v2 and the negative scope: error exit code, empty stdout, and non-empty stderr are checked; stderr text content and JSON error schemas are out of scope. All existing failing commands passed these new assertions.

## 3. Findings (in order of severity)

### 3.1 LOW — Container SVG/PNG badge shows the wrong alias for vB-0.8: "Courage" (should be Edd)

`docs/assets/sable-container-v2.en.svg:8` says "Current: vB-0.8 Beta **(Courage)** · 21 Dec 2026" and `:69` says "Updated for vB-0.8 Beta **(Courage)**"; `docs/assets/sable-container-v2.tr.svg:8,69` likewise says "vB-0.8 Beta (Courage)". The PNGs (`docs/assets/sable-container-v2.en.png` / `.tr.png`) carry this badge too; I opened the EN PNG and verified: "Current vB-0.8 Beta (Courage) · 21 Dec 2026". vB-0.8's alias is **Edd** ("Double D", Ed, Edd n Eddy); Courage is vB-0.5's name. README, the test snapshot, and CHANGELOG correctly say Edd; only the container visual's badge/caption kept the old name when updated. The images should be regenerated; this is a low-severity documentation/visual inconsistency.

### 3.2 LOW — The test snapshot's "RELEASE GATES" box still says 37/38 Rust tests (the top correctly says 38/39)

`docs/assets/test-summary-vB-0.8.en.png` and `.tr.png` correctly show **38/39 Sable Rust Tests** at the top; however, in the lower "RELEASE GATES" section's `test PASS` box the subtext still says **"37/38 Rust tests, 43 Test Me"**. This is a numerical contradiction within the same image; the actual test result is **38 Windows / 39 Unix** (including 12 unit + 1 JSON contract). The other values (43, 115, 19/19, 1,375,744 B) are correct. The lower box should be updated when the image is regenerated; a low-severity visual error.

### 3.3 LOW — The vB-0.8 fuzz map still carries a "NEW" label for `valid_mutations`

In the target list of `docs/assets/fuzz-targets-vB-0.8.en.png` (and TR), `valid_mutations` has an orange **"NEW"** label; the target was added in vB-0.5, so it is not new in vB-0.8. The title "Sable fuzz map — vB-0.8 Beta", "target 6", and the six-target information are correct; only the "NEW" label is left over from the previous map. A low-severity visual-label inconsistency.

### 3.4 LOW–MEDIUM — The JSON contract test does not freeze some branches of the document

`tests/json_contract.rs:54-218` tests only signed v2 success outputs and **one error** path (tampered `verify --json`). There are no tests for these contract branches:

- `verify --json` without pin: `signer_pinned` being **false** (the test only verifies true with `--from`);
- `inspect --json` v1 unsigned container: `version=1` and `signature_present=false` (the test only tests the v2/true path);
- `identity --json` error output and `inspect` error output: empty stdout/non-empty stderr (the test only checks the tampered verify error; TestMe v2 does not separately run the `identity`/`inspect` error path either);
- Successful JSON commands leaving stderr empty (the test checks only stdout parsing and status; in my independent run stderr was empty).

The current behavior of these branches **matches** the documentation (my independent CLI tests are above); however, a future regression would not be caught by `json_contract`/TestMe v2. For the contract to be truly binding, these four cases should be added; especially `signer_pinned=false` and `inspect` v1 are core meanings of the JSON contract. This is not a code bug, but a test-coverage/guarantee gap.

### 3.5 LOW — The `verify` error message repeats "sender signature could not be verified" twice

In an independent `verify unsigned.sdr --json` run, stderr was:

```text
hata: gönderen imzası doğrulanamadı: gönderen imzası doğrulanamadı: v1 imzasız konteynerde doğrulanacak imza yok
```

`src/error.rs:49` `Error::Signature(msg)` Display adds the prefix "gönderen imzası doğrulanamadı: {msg}"; `src/main.rs:732-733` `cmd_verify` adds the same prefix again. From the contract perspective only "stderr non-empty/exit !=0" is required, and that is satisfied; however, the error text is repetitive and ugly. One of the two prefix layers should be removed. A low-severity CLI error-message defect.

## 4. Compatibility matrix assessment

`docs/COMPATIBILITY.md/.en.md` is consistent with the code:

- `.sdr` v1 unsigned: `encrypt`/`decrypt`/`inspect`; `verify` rejects it (in an independent try, exit 1). v2 signed: `encrypt --sign`/`decrypt`/`inspect`/`verify`; footer mandatory.
- `.sdrk` v1 is readable and has no signing key; `encrypt --sign` errors. `.sdrk` v2 is produced with `keygen`; it supports `decrypt` and `encrypt --sign`.
- `.sdrpub` text is `sable-pub-v1:` + the hex of a 1216 B raw key; `.sigpub` is `sable-sign-pub-v1:` + the hex of a 1984 B raw key; `identity` distinguishes the two types with `kind`.
- Chunk size 65536 bytes, suite 1; `inspect` reports these numerically; unknown version/suite is rejected. `tests/json_contract.rs` covers the related numbers; existing CLI/roundtrip tests support the other flows.
- The "freeze candidate" language gives no security/backward-compatibility guarantee; it is explicitly stated that there is no API guarantee before v1.0 and that silent breakage should not occur. I found no exaggerated claim/contradiction.

## 5. Version, documentation, visual, and supply-chain summary

- **Edd** ("Double D", *Ed, Edd n Eddy*) is a real/popular CN character. README(.tr) vB-0.8 Beta (Edd), 38/39 Rust tests, 19 Lab tests, JSON_CONTRACT/COMPATIBILITY links, Test Me v2 43, release-notes link, release names; CHANGELOG `[vB-0.8 Beta] (Edd)`; ROADMAP vB-0.8 row + Completed + Ongoing (six fuzz targets, four probes); SECURITY/ARCHITECTURE/THREAT_MODEL vB-0.8 headings; old names are preserved. Test counters: **38 Windows / 39 Unix**, 12 unit, 1 JSON contract, Test Me 43, ACVP 115, Lab **19/19**. I found no serious typo/wrong wording in the release notes.
- **Release notes:** main 36 files (34 notes + 2 indexes), index 17 rows; Lab 18 files (16 notes + 2 indexes), index 8 rows. Links before the report: **82 md/41 complete pairs/894 relative links/6 missing**, all belonging to the vB-0.8 report; after this TR report, 83 md, 41 complete pairs + 1 unpaired TR, 894 links, 3 missing for EN. No other broken links before the report; all old versions and both languages are preserved.
- **Visuals:** the vB-0.8 test-summary/fuzz-map PNGs exist and are linked in README; the container SVG/PNG was updated. The numeric test values (38/39, 43, 115, 19/19, 1,375,744 B), Edd/21 Dec 2026, and the "release candidate is checked for / CI gate / relative link check" phrases are correct; however, the two errors in §3.1–3.2 (container badge Courage, release-gate box 37/38) and the "NEW" label in §3.3 should be fixed.
- **GitHub:** main has 16 releases (v0.1–v0.9 + vB-0.1–vB-0.7), all 16 bodies exactly match the current TR notes, titles are preserved; vB-0.6 and vB-0.7 still have 4 assets each (SBOM, manifest, SHA256SUMS, zip); the other 14 have 0 assets; there is no vB-0.8 release/tag. Lab has seven beta releases vB-0.1–vB-0.7, no vB-0.8. Tag + packaging + asset upload are at the release step; there is no CI run.
- **Supply chain:** SBOM deterministic `fcfa9c8c…`, 139/140, structural+schema 0 errors; reproducibility `79e30ac9…` / 1,375,744 B; root+fuzz metadata and six fuzz bins verified; `ci.yml` is valid and preserves the SBOM/schema/packaging/windows-test steps. The remaining supply-chain gaps are as in previous reports: no code signing/SLSA, actions not pinned to commit SHAs (#19), the `cargo-fuzz` version not fixed, no license selected (#26).

## 6. Lab vB-0.8

`key_schedule_is_deterministic_and_has_round_keys` (`sl128/tests/sl128.rs:425+`) calls `expand_key(&key)` twice with a fixed 32 B key and checks `first == second` and `first.round_keys.len() == ROUNDS`; the `KeySchedule` `PartialEq` comparison and the `ROUNDS` length are the test's real assertions. Tests **7 library + 12 integration = 19/19**, Python **9/9**, fmt/clippy exit 0, links **74 md / 272 relative links / 0 missing**. README(.en) vB-0.8 (Edd), 19 tests, release-notes link are correct; `sl128` crate version **0.2.2** is unchanged; Lab GitHub `main` `2950c1f` (public/pushed). The Lab CI run was not observed here; `sl128` is still experimental research code with no security claim.

## 7. Remaining risks and pre-release notes

- **Visual fixes:** the §3.1 container badge, the §3.2 test-summary release-gate count, and the §3.3 `NEW` label should be fixed before release; publishing test/CI claims with these images would be misleading.
- **Contract test:** the §3.4 cases `signer_pinned=false`, `inspect` v1, `identity`/`inspect` error stdout/stderr, and success-with-empty-stderr should be added; current behavior is correct, but regression protection is missing.
- **Error message:** the repeated "gönderen imzası doğrulanamadı:" prefix in §3.5 should be fixed.
- vB-0.8 tag/release/asset upload and a CI run do not exist yet; after the release step, assets/checksums should be verified separately. There is no code signing, signed checksum, or SLSA/build provenance; SHA256SUMS is only for integrity.
- BETA, no independent external audit; no long/coverage-guided fuzz, SMT, or side-channel/independent measurement; `verify` validates only the signature transcript; long-lived Identity/signing keys, Argon2id memory, shared_x/shared_ml/ikm, and dependency copies are not locked; Lab `sl128` is non-production. #19/#26 are open risks.
- This report is local execution/static review + synthetic CLI verification; it is not an independent external security audit.

**Conclusion:** vB-0.8's JSON contract, `tests/json_contract.rs`, and Test Me v2 largely match the real CLI outputs; 38/38 Windows tests twice, doc 1/1, clippy/fmt/Linux check/deny, Test Me v2 43, SBOM `fcfa9c8c…` 139/140 + schema 0 errors, repro `79e30ac9…` / 1,375,744 B, and Lab 19/19 passed. The compatibility matrix is consistent with the code and makes no exaggerated claim. The findings are low severity: **container badge vB-0.8 (Courage) (§3.1), test-snapshot release-gate box 37/38 (§3.2), `NEW` label in the fuzz map (§3.3), four coverage gaps in the JSON contract test (§3.4), and the repeated verify error prefix (§3.5)**. I found no critical or high-severity new code/cryptographic security defect.

---

## Addendum — fix verification (2026-12-21, 01:08 +03:00)

**Status:** Main repo `main` is still `HEAD = 936e05c`; the fixes are in the uncommitted working tree. Lab `2950c1f` is unchanged. In this addendum only this report file was changed. The EN vB-0.8 report arrived at 01:08; the TR report has an EN switcher.

| Previous low finding | Verification of the final state | Result |
|---|---|---|
| §3.1 Container badge `vB-0.8 Beta (Courage)` | `docs/assets/sable-container-v2.en.svg:8,69` and `.tr.svg:8,69` now say **`vB-0.8 Beta (Edd)`**; I verified both SVG texts and the EN/TR PNGs: "Current vB-0.8 Beta (Edd) · 21 Dec 2026" / "Güncel vB-0.8 Beta (Edd) · 21 Ara 2026" and the captions say Edd. | **PASS** |
| §3.2 Test snapshot RELEASE GATES `37/38` | `docs/assets/test-summary-vB-0.8.en.png` and `.tr.png` were regenerated; the lower `test PASS` box now says **"38/39 · Test Me 43"**. The top values 38/39, 43, 115, 19/19, 1,375,744 B are preserved; I opened and verified both PNGs. | **PASS** |
| §3.3 `NEW` label for `valid_mutations` in the fuzz map | `docs/assets/fuzz-targets-vB-0.8.en.png` (and TR) were regenerated; the `valid_mutations — target 6` entry starts with that title, and there is **no NEW/YENİ label**. The six targets and deterministic-net information are correct. | **PASS** |
| §3.4 JSON contract test coverage gaps | `tests/json_contract.rs` was expanded: successful JSONs have empty stderr (`object_with_exact_keys`), unpinned `verify --json` (`signer_pinned=false`), unsigned v1 `inspect` (`version=1`, `signature_present=false`, `signature_verified=false`) and v1 verify rejection (`stdout empty`, `stderr nonempty`), `inspect`/`identity` error output with missing files, tampered verify error stdout/stderr, and no "gönderen imzası doğrulanamadı: gönderen…" duplicate prefix. Test count is the same: 38 Windows/39 Unix. Root tests again **38/38**, clippy `-DenyWarnings` + fmt exit 0. | **PASS** |
| §3.5 Repeated verify error prefix | `src/main.rs:732-740`: the `verify_signature` error is now taken with `e.to_string()` and the prefix `gönderen imzası doğrulanamadı: ` is added only if it does not already start with it. In my independent `verify unsigned.sdr --json` run, stderr had a single prefix: `hata: gönderen imzası doğrulanamadı: v1 imzasız konteynerde doğrulanacak imza yok`; exit 1, stdout empty. | **PASS** |

**Additional verification:** After the fixes `check_reproducible.py --offline` exit 0; both builds are **`f4bd90a2973a2cbb2949ccdfdce415740acade719d3f24c8e8101117ebede74a`**, **1,375,744 bytes** (the first-round `79e30ac9…` is invalid because of the message change; the new hash is valid). Test Me v2 with the release binary again **PASS: 43 checks**, exit 0. SBOM `fcfa9c8c…` 139/140 + schema 0 errors; Lab vB-0.8 **19/19**; the other previous results remain valid.

**Link status:** The EN vB-0.8 report arrived (01:08); the TR report has an EN switcher. Current scan: **84 `.md`**, **42 complete pairs**, **896 relative links**, **0 missing**. The previous EN report missing links (4 links) are closed; there are no new broken links.

**Remaining state:** The five low findings from the first round were closed; there is no new change other than code/CLI. The actual vB-0.8 tag/release/asset upload and CI run await the release step. #19 (action commit-SHA pinning / `cargo-fuzz` version), #26 (license), no code signing/SLSA, BETA unaudited, and long fuzz/SMT/side-channel limits are unchanged. There are no remaining significant findings.
