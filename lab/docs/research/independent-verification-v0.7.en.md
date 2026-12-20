# Sable v0.7.0-alpha.1 — Independent Verification Report (v0.7 round)

> [Türkçe](independent-verification-v0.7.md) | **English**

- **Date:** 2026-12-20, 14:48–14:53 (+03:00)
- **Branch / commit:** `main`; `HEAD = 1dc36e14c76c0087dc8f06a2d9fe1d6ac1f54f9d` (`release: Sable v0.6.0-alpha.1 - reproducible build check and identity-header fuzz target`). v0.7 changes are in the uncommitted working tree.
- **Status:** 30 tracked files are modified; new: `RELEASE_NOTES_v0.7.0-alpha.1.{md,en.md}`. `src/main.rs` (`inspect --json`), `tests/cli.rs` (JSON assertions), `Cargo.toml`/`Cargo.lock`/`fuzz/Cargo.lock` (version only), `sbom.cdx.json`, and the documentation for the release aliases were updated. There are no new dependencies.
- **Method:** Read-only inspection, code/data review, tests/lint, generating the SBOM twice into temporary files, and two actual release builds. Only this report was created; build outputs are under `target/`, and the temporary SBOM files were deleted. Passing tests is not a security proof.

## 1. PASS/FAIL table

| # | Check | Result | Evidence |
|---:|---|---|---|
| 1 | Branch/commit and working-tree determination | PASS | `main`, `1dc36e1`, v0.7 changes uncommitted |
| 2 | Root tests (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 11 unit + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **35/35**, exit 0 |
| 3 | Root clippy + fmt | **PASS** | `-DenyWarnings` clippy exit 0; `cargo fmt --check` exit 0 |
| 4 | Lab tests + clippy + fmt | **PASS** | 7 library + 7 integration = **14/14**; clippy `-D warnings` exit 0; fmt exit 0 |
| 5 | Build for the Linux target | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 6 | `cargo deny check` | **PASS** | cargo-deny 0.22.3: `advisories ok, bans ok, licenses ok, sources ok`; only 12 `duplicate` warnings |
| 7 | `inspect --json` format and fields | **PASS** | `src/main.rs:594-633`: valid JSON; `version`, `suite`, `chunk_size` are numbers; `file_id_hex`; `recipients[].recipient_id_hex`; `signature_present`; `signature_verified:false`; parsed with serde_json in the tests (§2) |
| 8 | JSON escaping/injection risk | **PASS** | The only interpolated strings are `file_id_hex` and `recipient_id_hex`, which are `hex::encode` outputs (container.rs:288-293); only `[0-9a-f]`; numeric fields are parsed integers |
| 9 | Is the existing human-readable output preserved? | **PASS** | `git diff src/main.rs`: only `Inspect { json }`, the function signature, and the `if json { ... return }` block were added; the human-output lines are unchanged. CLI tests still pass the human-output assertions |
| 10 | Are there no new runtime dependencies? | **PASS** | The only difference in `Cargo.toml`/`Cargo.lock`/`fuzz/Cargo.lock` is `0.7.0-alpha.1`; `serde_json` remains a dev-dependency only |
| 11 | CLI JSON tests (v1 + v2) | **PASS** (there is a minor coverage note) | `tests/cli.rs:174-187` v1: version=1, suite=1, chunk_size=65536, 2 recipients, signature_present=false, signature_verified=false, file_id_hex length 32. `:509-518` v2: version=2, signature_present=true, signature_verified=false (§2.3) |
| 12 | Alias mapping and reality | **PASS** | Finn the Human, Samurai Jack, Dexter, Gumball Watterson, Garnet, Ben Tennyson, Steven Universe — all are real, popular Cartoon Network characters (knowledge-based; §3.1) |
| 13 | Consistency of the aliases in the documentation | **PASS** | Release notes v0.1–v0.7 TR+EN H1s, all CHANGELOG headings (including v0.1.0), ROADMAP table and completed headings, README/tr status line + links + "Release names" table, and current SECURITY/ARCHITECTURE/THREAT_MODEL lines use the same mapping (§3) |
| 14 | Old tags and GitHub releases | **FAIL (low, documentation claim)** | Local tags v0.1.0-alpha.1…v0.6.0-alpha.1 remain; however, the GitHub release titles/bodies have not yet been updated, while the release notes say "updated" (`RELEASE_NOTES_v0.7.0-alpha.1.md:61`, `.en.md:60`). Details in §3.3 |
| 15 | Is official partnership/endorsement implied? | **PASS** | README.md:172-173, README.tr.md:173-174, release notes `:65-66` / EN `:64-65`: it is explicit that the aliases are fan choices and that no connection or endorsement by Cartoon Network/Warner Bros. Discovery is implied |
| 16 | SBOM/version/lock | **PASS** | `Cargo.toml`, root+fuzz `Cargo.lock` → `0.7.0-alpha.1`; both metadata runs with `--offline --locked` exit 0. SBOM root `sable@0.7.0-alpha.1`, 139 components, 140 nodes, 263 edges, 140/140 reachable, 139/139 licenses; schema 0 errors |
| 17 | SBOM determinism/currency | **PASS** | Two generations + committed file are byte-identical: SHA-256 `d7fe85f76bee71cca014286e25b1e22e8d7c2a3654d9a8e0bdcced118b57d7d3` |
| 18 | Reproduction check | **PASS** | `python scripts/check_reproducible.py --offline` in the default environment (with build.ps1 PATH/TEMP preparation) exit 0; both builds `b102b2aee65b6083d2b0cb7b451526c4971df10edb9833401d891c85c9d2c362`, **1,350,656 bytes** |
| 19 | Documentation consistency (test/ACVP/SBOM) | **PASS** | README/tr, ARCHITECTURE/tr/en, ROADMAP/tr/en, CHANGELOG/tr/en, RELEASE_NOTES tr/en: **35 Windows / 36 Unix**, 11 unit, 115 ACVP, 14 lab, 139/140 SBOM; the historical v0.5/v0.6 sections are unchanged |
| 20 | Language/links (before report) | **PASS** | 72 `.md` = **36 complete pairs**, 72/72 switches correct; of 448 relative links, 4 missing, only the TR+EN v0.7 report links |
| 21 | Links after this report is added | **FAIL (low–medium, pre-release)** | 73 `.md`, 36 complete pairs + 1 unpaired TR report; 448 relative links, 2 remaining missing: `RELEASE_NOTES_v0.7.0-alpha.1.en.md:67,108` → `lab/docs/research/independent-verification-v0.7.en.md` (§4.2) |

**Overall:** `inspect --json` is a correct, valid addition that does not break existing behavior; the aliases are real characters and are consistent throughout the documentation; the tests, lock/SBOM, and reproduction results are correct. I found no critical or medium-high-severity code defect. Remaining work: adding the EN v0.7 report, correcting the release-notes statement that "GitHub release titles/bodies were updated", and also stating in the README that the `signature_present` field is header-based.

## 2. Review of `inspect --json`

### 2.1 Code

`src/main.rs:59-64`: `Inspect { input: PathBuf, #[arg(long)] json: bool }`; `run` passes this to `cmd_inspect(&input, json)`. `cmd_inspect` (`:594-633`) first opens the file and reads only the header with `inspect(&mut reader)`; if `json == false`, it prints the old human output verbatim. If `json == true`, it writes these fields: `version` (`u16` number), `suite` (`u16` number), `chunk_size` (`u32` number), `file_id_hex` (the `hex::encode` output of 16 bytes, 32 lowercase hex), `recipients` (each `{"recipient_id_hex":"..."}`, the 32 lowercase hex of the 16-byte id), `signature_present` (`info.version == SIGNED_FORMAT_VERSION`, i.e. true only in version 2), `signature_verified` (always false). Commas/newlines are correct; the output is a single JSON object plus a trailing newline. The JSON path adds nothing to the human output; stdout is JSON only.

**Injection/escaping:** The only hand-concatenated string fields are `HeaderInfo.file_id_hex` and `RecipientSummary.recipient_id_hex`; both are produced with `hex::encode` in `container.rs:288-293`, and the `hex` crate returns only `[0-9a-f]`. No other text from the file enters JSON; numeric fields are parsed integers. Therefore quote/backslash/control-character injection is not possible. Manual JSON writing could become fragile if new string fields are added in the future (serde_json is already a dev-dependency; choosing not to add a runtime dependency is deliberate); the current state is safe. `signature_present` is derived only from the header version: a file with a v2 header but a truncated/corrupt footer also reports `true`. Release notes describe this at `:37` as "(according to header version)" and at `:41-42` say "`signature_present: true` does not mean a file is validly signed"; `signature_verified` is always false. This warning is correct, but the field name may give the impression of physical footer presence; adding the same "according to header version" caveat to the README field list, or naming the field `signature_declared`, could be considered (low-severity naming/documentation note). `inspect` does not ask for a password and performs no signature/AEAD verification; this behavior is unchanged.

### 2.2 Human output

`git diff src/main.rs` adds only the new `use`, the enum field, the call change, and the `if json { ... return Ok(()) }` block; `println!("Sable konteyneri")` and all the human-output lines after it are identical at the byte level. The existing CLI tests' human-output assertions (`Biçim sürümü`, `AES-256-GCM`, `ML-KEM-768`, `v2 imza footer'ı`, etc.) continue to pass. The new `--json` option exists only on the `inspect` subcommand; other commands are unaffected.

### 2.3 CLI tests

`tests/cli.rs:173-188` (v1, 2 recipients): parsed with `serde_json::from_slice(&out.stdout)`; `version=1`, `suite=1`, `chunk_size=65536`, recipients length 2, `signature_present=false`, `signature_verified=false`, `file_id_hex` string length 32. `:508-519` (v2 signed): `version=2`, `signature_present=true`, `signature_verified=false`. Because the tests run the real binary and parse stdout, extra text, invalid JSON, or a wrong number is caught. Minor coverage note: the v1 test does not assert the content/format of `recipient_id_hex` or the exact `file_id_hex` value; the v2 test does not recheck the `suite`/`chunk_size`/`file_id_hex`/`recipients` fields (the shared code path is covered in v1). Optional strengthening: the fields' hex regex/length and the recipients content in v2 could also be verified.

## 3. Release aliases

### 3.1 Characters

Knowledge-based assessment (no web search was performed): **Finn the Human** (Finn Mertens, *Adventure Time*), **Samurai Jack** (Jack, *Samurai Jack*), **Dexter** (*Dexter's Laboratory*), **Gumball Watterson** (*The Amazing World of Gumball*), **Garnet** (*Steven Universe*), **Ben Tennyson** (*Ben 10*), and **Steven Universe** (*Steven Universe*) are characters from real, popular Cartoon Network productions; there are no invented names. Samurai Jack's having started on Cartoon Network and continued on Adult Swim, and Dexter's name also being the series name, do not invalidate the mapping. This is not a legal/trademark review; the names are fan choices, and the documentation clearly states that no partnership, affiliation, or endorsement by Cartoon Network/Warner Bros. Discovery is implied (README.md:172-173, README.tr.md:173-174, v0.7 release notes TR `:65-66`, EN `:64-65`).

### 3.2 Documentation consistency

- **Release notes:** v0.1 → Finn the Human, v0.2 → Samurai Jack, v0.3 → Dexter, v0.4 → Gumball Watterson, v0.5 → Garnet, v0.6 → Ben Tennyson, v0.7 → Steven Universe; the TR and EN H1s of the seven versions are the same. In the old notes, `git diff` changed only the H1 line (technical content/labels are the same).
- **CHANGELOG.md and .en.md:** the headings, in order, are `[0.7.0-alpha.1] (Steven Universe)`, `[0.6.0-alpha.1] (Ben Tennyson)`, `[0.5.0-alpha.1] (Garnet)`, `[0.4.0-alpha.1] (Gumball Watterson)`, `[0.3.0-alpha.1] (Dexter)`, `[0.2.0-alpha.1] (Samurai Jack)`, `[0.1.0-alpha.1] (Finn the Human)`, and **`[0.1.0] (Finn the Human) — 2026-12-19`** (the first non-alpha.1 entry is also Finn). The same in both languages.
- **ROADMAP.md/.en.md:** in the status table, seven versions and seven "Completed" headings carry the same names; the v0.1.0 MVP row has `(Finn the Human)`.
- **README.md/.tr.md:** the status line is `v0.7.0-alpha.1 (Steven Universe)`; the release-note links from v0.7 to v0.1 are all correct with their names; the `Release names` / `Sürüm adları` table lists the seven mappings; there is a footnote that does not imply endorsement.
- **Current version lines:** SECURITY.md/.en.md, docs/ARCHITECTURE.md/.en.md, docs/THREAT_MODEL.md/.en.md → `v0.7.0-alpha.1 (Steven Universe)` (including the ARCHITECTURE/THREAT_MODEL heading and out-of-scope sections).
- **Tags:** Local git tags `v0.1.0-alpha.1`…`v0.6.0-alpha.1` exist and their messages carry old release names; the `v0.7.0-alpha.1` tag does not exist yet (normal before commit/push). Tag names were not changed; whether remote tags/GitHub releases were changed cannot be verified from this environment.

### 3.3 GitHub releases claim (low finding)

`RELEASE_NOTES_v0.7.0-alpha.1.md:61-62`: "GitHub release titles and bodies, release notes/README headings, changelog headings, and roadmap tables were updated accordingly." The EN version at `:60-61` is the same. However, the GitHub release titles/bodies have not yet been updated during this review (they will be updated after commit/push). This sentence is a false claim of completion; it should be corrected to "GitHub release titles and bodies will be updated after commit/push" or removed from the list. This is not a code bug, but an issue of documentation accuracy and boundary disclosure.

## 4. SBOM, version, documentation, and links

### 4.1 SBOM and version

`Cargo.toml:3`, root `Cargo.lock`, `fuzz/Cargo.lock` → `sable 0.7.0-alpha.1`; Cargo.lock differences are only the version line; root and fuzz `cargo metadata --offline --locked` exit 0. There are no new normal/dev dependencies; `serde_json` remains a dev-dependency. `sbom.cdx.json`: `bomFormat=CycloneDX`, `specVersion=1.5`, root `pkg:cargo/sable@0.7.0-alpha.1`, **139 components / 140 nodes**, 263 edges, 0 dangling, 140/140 reachable, 139/139 licenses; `serialNumber=urn:uuid:9489b11c-6480-5203-8f24-b89713d9ff93`, no timestamp. Schema (official CycloneDX 1.5 + jsonschema 4.26.0) → **0 errors**. The script's output was generated twice into temporary files; together with the committed file, all three are byte-identical: SHA-256 `d7fe85f76bee71cca014286e25b1e22e8d7c2a3654d9a8e0bdcced118b57d7d3`. The SBOM is current.

### 4.2 Documentation and links

README/tr, SECURITY/en, ARCHITECTURE/en, THREAT_MODEL/en, ROADMAP/en, CHANGELOG/en, and v0.7 release notes/en: 0.7.0-alpha.1, **35 Windows / 36 Unix**, 11 unit, 115 ACVP, 14 lab, 139/140 SBOM, 4 fuzz targets, the reproducible job, and the `inspect --json` fields are consistent. The v0.5/v0.6 notes and reports were not changed in content; only an alias was added to the H1s of the old release notes. The claims in `RELEASE_NOTES_v0.7` about tests/ACVP/SBOM/"human output unchanged"/"no new runtime dependency"/"old tags unchanged" are correct; the only exception is the GitHub releases sentence in §3.3.

**Link scan.** At the start of the review: 72 `.md` = **36 complete pairs**, 72/72 language switches correct; of 448 relative links, 4 were missing: 2 from the v0.7 release notes to the TR report (`RELEASE_NOTES_v0.7.0-alpha.1.md:68,109`) and 2 to the EN report (`RELEASE_NOTES_v0.7.0-alpha.1.en.md:67,108`). When this TR report was created, the TR targets resolved. **Final state: 73 `.md`, 36 complete pairs + 1 unpaired TR report, 448 relative links, 2 missing** — the `lab/docs/research/independent-verification-v0.7.en.md` target in `RELEASE_NOTES_v0.7.0-alpha.1.en.md:67,108` does not exist. Because of the constraint to create only the TR file, the EN report was not added; the EN counterpart (with a language switch) should be added, and then an English switcher should also be put in this TR report (which would make **74 `.md` / 37 pairs**). No actual wrong-language link was found; the remaining candidates in the automated scan are only the intentional bilingual link lists in the release notes.

## 5. Reproduction and CI

`python scripts/check_reproducible.py --offline` this time in the default environment (without extra PATH/TEMP settings; the script uses `pwsh -NoProfile -File scripts/build.ps1` on Windows) gave **exit 0** (25.4 s). Result:

```text
target\repro-a\release\sable.exe  sha256=b102b2aee65b6083d2b0cb7b451526c4971df10edb9833401d891c85c9d2c362  bytes=1350656
target\repro-b\release\sable.exe  sha256=b102b2aee65b6083d2b0cb7b451526c4971df10edb9833401d891c85c9d2c362  bytes=1350656
reproducibility check OK: two release builds are byte-identical
```

The hash differs from v0.6 (`b102b2…`, 1,350,656 bytes), as expected because `src/main.rs` changed. Both builds are byte-identical. The four CI jobs (test, audit, deny, reproducible) are preserved; the `reproducible` job was not run in this environment. Reproduction is a controlled same-environment check; there is no guarantee across different toolchains/OS/environments. Long fuzz/SMT runs were not performed; there is no change outside the fuzz targets.

## 6. Findings (in order of severity)

1. **[Low–medium — pre-release] Missing EN v0.7 verification report.** `RELEASE_NOTES_v0.7.0-alpha.1.en.md:67,108` → `lab/docs/research/independent-verification-v0.7.en.md` is broken; final state is 73 `.md`, 36 complete pairs + 1 unpaired TR report, 448 relative links, 2 missing. The EN report should be added with a switcher, then an EN switcher should be placed in the TR report (74 `.md`/37 pairs).
2. **[Low — documentation accuracy] Release notes say GitHub release titles/bodies were updated** (`RELEASE_NOTES_v0.7.0-alpha.1.md:61`, `.en.md:60`), whereas they have not yet been updated (to be done after commit/push). The sentence should be corrected to "will be updated" or removed; GitHub releases could not be verified in this review.
3. **[Low — naming/documentation] `signature_present` is derived only from the header version** (`src/main.rs:619-622`): in a file with a v2 header but a missing/corrupt footer it is also `true`. Release notes `:37,41-42` correctly explain this as "(according to header version)" and "does not mean validly signed"; the README field list lacks this caveat. Adding the same note to the README or naming the field something like `signature_declared` would be less misleading. Because `signature_verified` is always false, there is no false verification claim from a security perspective.
4. **[Low — test coverage]** The CLI JSON tests assert `recipients.len()` and `file_id_hex` length in v1, and only version/signature_present/signature_verified in v2; `recipient_id_hex` values/hex format, the exact `file_id_hex`, and the other v2 fields are not re-tested. The field list and escaping safety were verified by code review; hex regex and field comparisons could be added to the tests.

**Remaining risks:** The aliases are fan choices, not a trademark/legal review; GitHub release titles/bodies and remote tags have not yet been updated/verified; the EN v0.7 report is pending. `inspect --json` reports the header only and performs no identity verification, signature verification, or content opening; manual JSON concatenation may require escaping for new string fields in the future. ALPHA, no independent audit, no signed release and no cross-environment reproducibility guarantee, no comprehensive side-channel/fuzzing campaign, and the SL-128 laboratory is experimental. Passing tests/ACVP/SBOM is not a security proof.

**Conclusion:** The `inspect --json` fields, JSON validity, escaping safety, and preservation of the human output were verified; the alias mapping is consistent with real characters and has been applied throughout the documentation; the version/lock/SBOM/links (except the report) and the byte-identity of two release builds were verified. There is no critical or medium-high-severity code defect. The remaining important work is the EN v0.7 report; the rest are low-severity documentation/test clarifications.

---

## Addendum — fix verification (2026-12-20, 14:52–14:53 +03:00)

**Status:** `main`, `HEAD = 1dc36e1`; the fixes are in the uncommitted working tree. In this addendum only this report file was changed. The first-round sections above record the time of the initial review; the current state is as follows.

| Previous finding | Verification of the final state | Result |
|---|---|---|
| §3.3 GitHub release titles/bodies had not yet been updated | GitHub API's `Edipcm-hash/sable` releases (6 records) were read: the titles `v0.1.0-alpha.1 (Finn the Human)`, `v0.2.0-alpha.1 (Samurai Jack)`, `v0.3.0-alpha.1 (Dexter)`, `v0.4.0-alpha.1 (Gumball Watterson)`, `v0.5.0-alpha.1 (Garnet)`, `v0.6.0-alpha.1 (Ben Tennyson)` are in the form **`Sable vX (Character) — ALPHA (unaudited)`**; all are prerelease, not draft. Their bodies, with normalized line endings, are **exactly equal** to the local `RELEASE_NOTES_vX.md` (Turkish) files. The `v0.7.0-alpha.1` release has not yet been created (6 total); once it is created in the same form during the release step, the statement in the release notes will be true for that release too. | **PASS** |
| §6.3 The README lacked the `signature_present` caveat | `README.md:39-44` and `README.tr.md:37-42` explicitly state that the field comes only from the header version, that it can be `true` even if the footer is truncated or invalid in a v2 header, and that `signature_verified` is always `false`. | **PASS** |
| §6.4 CLI JSON tests did not check the other fields | `tests/cli.rs` was updated: in v1, for `file_id_hex` and **each recipient's** `recipient_id_hex` value, a loop checks 32 characters + lowercase hex only (`[0-9a-f]`); in v2, `suite=1`, `chunk_size=65536`, recipients length 1, `file_id_hex` 32 characters + lowercase hex, and the signature fields are asserted. No new test function was added; the total test count is unchanged. | **PASS** |

**Rerun:** `.\scripts\build.ps1 test --offline --locked --quiet` → 11 unit + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **35/35**, exit 0; clippy `-DenyWarnings` exit 0; `cargo fmt --check` exit 0. The counters in the documentation — 35 Windows / 36 Unix / 11 unit, and 115 ACVP / 14 lab / 139-140 SBOM — are unchanged and consistent.

**Link status:** The English language switch has been added to the TR report (along with the README/report edits) → language switches are **73/73** correct. At the time of review (14:52:37), `independent-verification-v0.7.en.md` had not yet been created; therefore, in 73 `.md` files, **3 of 449 relative links are missing**: `RELEASE_NOTES_v0.7.0-alpha.1.en.md:67,108` (EN report links) and the TR report's English switcher. When the EN report is added to the same folder, these three links will resolve, resulting in **74 `.md` / 37 complete pairs / 0 missing**. This is a continuation of the first-round "EN report pending" item; it is not a new issue.

**Latest update (14:52:53):** The requested `independent-verification-v0.7.en.md` was created at 14:52:49 (it links back to the TR report). The final scan: **74 `.md`, 37 complete pairs, 450 relative links, 0 missing, 74/74 language switches.** This also closes the wait for the EN report.

**Remaining state:** Of the four low-severity findings from the first round, GitHub releases, the README caveat, and CLI test coverage have been closed; the EN v0.7 report has also arrived. No findings remain open (this report could only be created in Turkish; its EN counterpart was added separately). Unchanged limits: the aliases are fan choices, not a legal/trademark review; the v0.7 GitHub release has not yet been published; `inspect --json` reports only the header (it does not verify or open anything); the reproducible check is a controlled same-environment check, CI runs were not observed here; there is no fuzz/SMT campaign, and passing tests is not a security proof.
