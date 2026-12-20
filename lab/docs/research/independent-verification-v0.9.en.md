# Sable v0.9.0-alpha.1 — Independent Verification Report (v0.9 round)

> [Türkçe](independent-verification-v0.9.md) | **English**

- **Date:** 2026-12-20, 15:53–15:59 (+03:00)
- **Branch / commit:** `main`; `HEAD = 8b160e66faa16470368bda3e1fc8ff7fcf6d0b96` (`release: Sable v0.8.0-alpha.1 (Jake the Dog) - verify signatures without decryption`). v0.9 changes are in the uncommitted working tree.
- **Status:** 22 tracked files are modified; new: `RELEASE_NOTES_v0.9.0-alpha.1.{md,en.md}`, `fuzz/fuzz_targets/verify.rs`. `src/main.rs` (`verify --json`, `identity --json`), `tests/cli.rs`, the fuzz manifest/workflow/READMEs, `Cargo.toml`/`Cargo.lock`/`fuzz/Cargo.lock` (version only), `sbom.cdx.json`, and the documentation were updated. There are no new dependencies.
- **Method:** Read-only inspection, code/data review, tests/lint, generating the SBOM twice into temporary files, two actual release builds, and a GitHub releases API check. Only this report was created; build outputs are under `target/`, and the temporary SBOM files were deleted. Passing tests is not a security proof.

## 1. PASS/FAIL table

| # | Check | Result | Evidence |
|---:|---|---|---|
| 1 | Branch/commit and working-tree determination | PASS | `main`, `8b160e6`, v0.9 changes uncommitted |
| 2 | Root tests (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 11 unit + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **35/35**, exit 0 |
| 3 | Root clippy + fmt | **PASS** | `-DenyWarnings` clippy exit 0; `cargo fmt --check` exit 0 |
| 4 | Lab tests + clippy + fmt | **PASS** | 7 library + 7 integration = **14/14**; clippy `-D warnings` exit 0; fmt exit 0 |
| 5 | Build for the Linux target | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 6 | `cargo deny check` | **PASS** | cargo-deny 0.22.3: `advisories ok, bans ok, licenses ok, sources ok`; only 12 `duplicate` warnings |
| 7 | `verify --json` fields | **PASS** | `src/main.rs:673-720`: on success `format_version=2`, `signature_verified=true`, `signer_fingerprint_hex` (hex), `signer_pinned` (true if `--from` is present and matched, otherwise false); a single JSON object, stdout is JSON only |
| 8 | `identity --json` fields | **PASS** | `src/main.rs:722-750`: recipient → `kind="recipient"`, `recipient_id_hex`, `fingerprint_hex`, `size_bytes=1216`; signer → `kind="signer"`, `fingerprint_hex`, `size_bytes=1984`, **no `recipient_id_hex`** |
| 9 | JSON escaping/injection risk | **PASS** | The interpolated strings are `fingerprint_hex()`, `recipient_id_hex()` (both `hex::encode` outputs), and constant `kind` values; numeric fields are constant integers, booleans are literals. User input does not enter JSON as a string |
| 10 | Does JSON leak on error? | **PASS (code review)** | `cmd_verify`: the JSON block comes after `verify_signature` and the `--from` read/fingerprint comparison (`main.rs:699`); all errors return `Err` before it. `cmd_identity`: both JSON blocks come after file reading/decoding; errors go via `?`/`map_err` to `main`'s stderr + `ExitCode::FAILURE` path. `--json` error scenarios are not directly tested (§4) |
| 11 | Is the human-readable output preserved? | **PASS** | The `src/main.rs` diff only adds `json` fields, `run` dispatch, the JSON `if` blocks, and the `cmd_identity` signature parameter; the human `println!` lines are unchanged. Existing human-output CLI assertions pass |
| 12 | CLI JSON tests | **PASS** (there is a coverage note) | `tests/cli.rs:143-163` recipient; `:518-535` signer; `:588-600` verify unpinned; `:614-628` verify pinned. `serde_json` parsing; field values; hex length/lowercase; pinned/unpinned; recipient/signer types. No new test function was added |
| 13 | Fuzz `verify` target | **PASS** | `fuzz/fuzz_targets/verify.rs`: `sable::container::verify_signature(&mut &data[..])`; `fuzz/Cargo.toml` `[[bin]] name="verify"`; the `fuzz.yml` loop is `inspect decrypt public_keys identity verify` (five targets); EN/TR fuzz READMEs list the five targets |
| 14 | Do the fuzz targets compile? | **PASS** | With `C:\msys64\mingw64\bin` (g++ 16.2.0) on `PATH`, `TEMP=TMP=target\tmp`, and `CARGO_TARGET_DIR=target\fuzz-check`, `cargo check --manifest-path fuzz/Cargo.toml --offline --bins` exit 0 (1 s; five bins) |
| 15 | Naming and documentation consistency | **PASS** | v0.9 → **Bubbles** (The Powerpuff Girls, a real/popular CN character) is consistent in README/tr, CHANGELOG, ROADMAP, SECURITY/ARCHITECTURE/THREAT_MODEL, and RELEASE_NOTES v0.9 tr/en; the v0.1–v0.8 names are preserved; the docs state that no endorsement is implied (§5) |
| 16 | Version/lock/metadata | **PASS** | `Cargo.toml:3`, root `Cargo.lock`, `fuzz/Cargo.lock` → `0.9.0-alpha.1`; Cargo.lock differences are version only; root+fuzz `cargo metadata --offline --locked` exit 0 |
| 17 | SBOM/counters/schema | **PASS** | SBOM root `sable@0.9.0-alpha.1`, **139 components / 140 nodes**, 263 edges, 0 dangling, 140/140 reachable, 139/139 licenses; CycloneDX 1.5 schema → **0 errors**. Docs: 35 Windows / 36 Unix, 11 unit, 115 ACVP, 14 lab, 139/140 SBOM |
| 18 | SBOM determinism | **PASS** | Two generations + committed file are byte-identical: SHA-256 `1ea3e4236923f194389d76434eec59474ea97a77773aaee4ba42ce018fd447fc` |
| 19 | Reproduction | **PASS** | `python scripts/check_reproducible.py --offline` exits 0 in the default environment; both builds `01d5ba8ab2bd259578e447f7f6b0b5377d8c8de0d7914e462e5083aa822b5ae4`, **1,370,624 bytes** |
| 20 | GitHub releases | **PASS (v0.9 not yet published — limitation)** | The API has **8** releases (v0.1.0-alpha.1…v0.8.0-alpha.1); the titles are `Sable vX (Character) — ALPHA (unaudited)`, and the bodies are identical to the local TR release notes. The v0.9 release does not exist yet |
| 21 | Language/links (before report) | **PASS** | 80 `.md` = **40 complete pairs**, 80/80 switches correct; of 520 relative links, 4 missing, only the TR+EN v0.9 report links |
| 22 | Links after this report is added | **FAIL (low–medium, pre-release)** | 81 `.md`, 40 complete pairs + 1 unpaired TR report; 520 relative links, 2 remaining missing: `RELEASE_NOTES_v0.9.0-alpha.1.en.md:78,122` → `lab/docs/research/independent-verification-v0.9.en.md` (§5.4) |

**Overall:** The `verify --json` and `identity --json` fields are correct, the JSON is valid/escape-safe and is written only on success; the human output is unchanged. Five targets compile, including the verify fuzz target. The Bubbles naming, version/lock/SBOM, counters, GitHub releases, and replication are correct. I found no critical or medium-high-severity code defect. Remaining work: the EN v0.9 report and low-severity test-coverage clarifications.

## 2. JSON outputs

### 2.1 `verify --json`

`VerifyArgs` (`src/main.rs:145-157`) carries `input`, `from: Option<PathBuf>`, and `json: bool`; `run` dispatches via `Command::Verify(args) => cmd_verify(args)`. `cmd_verify` (`:673-720`) first runs `verify_signature`, returning `Err` on error; then, if `--from` was given, it reads `read_signer_public_file` and returns an error if `expected.fingerprint() != signer.fingerprint()`. Only after this, if `args.json` is true, `src/main.rs:699-708` writes these fields:

- `format_version`: `SIGNED_FORMAT_VERSION` = **2** (number). Since `verify_signature` only accepts v2, this is always 2 on success.
- `signature_verified`: **true** (literal; this code is reached only after `verify_signature` + `--from` checks pass successfully).
- `signer_fingerprint_hex`: `signer.fingerprint_hex()` — the lowercase hex of the `SignerPublic` SHA-256 fingerprint.
- `signer_pinned`: `expected.is_some()` — **true** if `--from` was given and matched, **false** if absent. A `--from` mismatch/read error returns an error before reaching this point.

The JSON commas/lines are correct; the output is a single object + a trailing newline. Because the JSON branch does `return Ok(())`, human output is printed only on the `json == false` path. In this branch there is no state that produces `signature_verified: false`; a failed verification returns an error without writing JSON. This is the intentional contract (release notes §1).

**Error/stdout behavior:** In `cmd_verify`, there is no stdout write before the JSON or success `println!` lines. `File::open` errors, `verify_signature` errors (v1, corrupt/truncated data, invalid signature), `read_signer_public_file` errors, and `--from` fingerprint mismatches all return `Err`; `main` finishes with `eprintln!("hata: {e}")` and `ExitCode::FAILURE`. Therefore, on these paths stdout stays empty and the success JSON does not leak. Code review confirms this; there is no direct `--json` error-scenario test (§4).

### 2.2 `identity --json`

The `Identity` command (`src/main.rs:66-76`) now carries `json: bool` alongside `key`; `cmd_identity(key, json)` (`:722-750`) first reads the file and tries signer text starting with `SIGNER_PUBLIC_TEXT_PREFIX`:

- **Signer:** If `SignerPublic::decode_text(&text)` succeeds and `json` is set, `{"kind":"signer","fingerprint_hex":"<64 hex>","size_bytes":1984}` is written (`:728-735`). `recipient_id_hex` **is not written** (a signer key has no recipient id).
- **Recipient:** If it is not a signer, it is parsed with `read_public_key_file(key)`; on success and when `json` is set, `{"kind":"recipient","recipient_id_hex":"<32 hex>","fingerprint_hex":"<64 hex>","size_bytes":1216}` is written (`:743-750`).

`SIGNER_PUBLIC_LEN` = 32 (Ed25519) + 1952 (ML-DSA-65 public key) = **1984**; `RECIPIENT_PUBLIC_LEN` = 32 (X25519) + 1184 (ML-KEM-768 encapsulation key) = **1216**. The tests also verify these values. The string fields are `fingerprint_hex()`/`recipient_id_hex()` (`hex::encode`, lowercase) and constant `kind` values; there is no other user-controlled text. File opening/UTF-8 reading/SignerPublic::decode_text/read_public_key_file errors all return before the JSON `println!` calls; errors go to stderr with `ExitCode::FAILURE`, and stdout is empty. The human-readable `cmd_identity` branches (`json == false`) remain identical line by line.

### 2.3 Escaping safety and maintenance note

In both commands JSON is hand-concatenated; however, all string values are `hex::encode` output (only `[0-9a-f]`) or constant `"recipient"`/`"signer"` literals; numbers are constant `usize`/`u16`; booleans are literals. User data containing quotes, backslashes, control characters, Unicode separators, etc. cannot enter JSON; there is no injection risk. If a new string field is added in the future, remember that manual concatenation is fragile (serde_json exists only as a dev-dependency; no runtime dependency was added).

## 3. Human output and existing behavior

`git diff src/main.rs` only adds the `--json` fields, `run` dispatch, JSON blocks, and the `cmd_identity` parameter. The existing `println!` human outputs on the `json == false` paths of `cmd_verify` and `cmd_identity` are unchanged; existing human-output CLI assertions continue to pass. The new `--json` options were added to the `identity` and `verify` commands; existing command behavior is unchanged, and the help/example line can be considered merely extended with the relevant options. There are no new normal/dev dependencies: the `Cargo.toml` and lock diff is only `0.9.0-alpha.1`.

## 4. Tests

Root `build.ps1 test --offline --locked --quiet`: 11 unit, 5 ACVP, 4 CLI, 2 robustness, 9 roundtrip, 3 signing, 1 doc → **35/35**, exit 0. Clippy `-DenyWarnings` and fmt exit 0; lab 14/14, clippy/fmt exit 0; Linux target `cargo check --all-targets` exit 0; `cargo deny check` exit 0 (only 12 duplicate warnings).

`tests/cli.rs` additions (all in existing test functions; no new function):

- `cli_keygen_encrypt_decrypt_inspect_workflow`: recipient `identity --json` → `kind=="recipient"`, `size_bytes==1216`, `recipient_id_hex` 32 lowercase hex characters, `fingerprint_hex` 64 lowercase hex characters (`:143-163`).
- `cli_signed_container_verify_from_and_tamper`: signer `identity --json` → `kind=="signer"`, `size_bytes==1984`, `fingerprint_hex` 64 lowercase hex characters (`:518-535`); `verify --json` unpinned → `format_version==2`, `signature_verified==true`, `signer_pinned==false`, fingerprint same as the value in the signer JSON (`:588-600`); `verify --json --from` → `signature_verified==true`, `signer_pinned==true`, same fingerprint (`:614-628`).
- Because the existing tests parse with `serde_json::from_slice`, invalid JSON, extra stdout, or a wrong type is caught. The total test count is unchanged: four test functions in the CLI, 35 Windows / 36 Unix across the root, 11 unit.

**Coverage note:** For `verify --json`, whether stdout stays empty/no-JSON in error scenarios such as a wrong `--from`, unsigned v1, or tampered/truncated file; and for `identity --json`, whether JSON does not leak on an invalid/missing file, are not directly asserted (the existing error tests run without `--json`). Code review confirms that JSON is written only after success; however, regression tests for this contract should be added. Also, the signer JSON test does not assert the **absence** of the `recipient_id_hex` field; the code never writes this field in the signer branch.

## 5. Fuzz, naming, SBOM, documentation

### 5.1 Fuzz target

`fuzz/fuzz_targets/verify.rs`: `#![no_main]`, `libfuzzer_sys::fuzz_target!(|data: &[u8]| { let _ = sable::container::verify_signature(&mut &data[..]); });` — it calls the correct API with random bytes. `fuzz/Cargo.toml` adds the new `[[bin]] name="verify"`, `path="fuzz_targets/verify.rs"`, `test=false`, `doc=false`, `bench=false`; `fuzz/Cargo.lock` only changed `sable`'s version to `0.9.0-alpha.1`. The heading and loop of `.github/workflows/fuzz.yml` run the five targets (`inspect decrypt public_keys identity verify`); `fuzz/README.md` and `fuzz/README.tr.md` contain the lists and the `cargo +nightly fuzz run verify` command. **Verification:** With `C:\msys64\mingw64\bin` on PATH, `TEMP=TMP=target\tmp`, and `CARGO_TARGET_DIR=target\fuzz-check`, `cargo check --manifest-path fuzz/Cargo.toml --offline --bins` **exit 0** (1 s, g++ 16.2.0). This is only `cargo check`; linking/running the libFuzzer runtime was not tried on Windows GNU (a known limitation), and the GitHub fuzz smoke was not observed here.

### 5.2 Naming and documentation

**Bubbles** is a character from *The Powerpuff Girls* (Cartoon Network); real and popular (knowledge-based assessment, no web verification performed). The README.md/.tr.md status line + "Machine-readable outputs"/JSON paragraphs + release-note links + Release names table; CHANGELOG(.en) v0.9 heading; ROADMAP(.en) status line, the v0.9 "Completed" and "Ongoing v0.9" sections; the current version lines in SECURITY(.en), ARCHITECTURE(.en), THREAT_MODEL(.en); and RELEASE_NOTES v0.9 TR/EN H1 say **v0.9.0-alpha.1 (Bubbles)**. The old v0.1–v0.8 names and tags are preserved; the documentation states that the aliases are fan choices and that no partnership/endorsement by Cartoon Network/Warner Bros. Discovery is implied.

The GitHub API has **8 releases**, v0.1.0-alpha.1…v0.8.0-alpha.1; the titles are in the form `Sable vX (Character) — ALPHA (unaudited)`, all are prerelease and not draft; the bodies match the local Turkish release notes exactly with normalized line endings. **The v0.9.0-alpha.1 release has not yet been created** (this is a limit of this review; it will be added at the release step).

Document counters: 35 Windows / 36 Unix, 11 unit, 115 ACVP, 14 lab, 139/140 SBOM; consistent with release notes `:103` and the related documents. The claims "v0.9 does not change the wire format/encryption/existing human-readable outputs", "no new runtime dependency", "JSON only on success", the field lists, v1 rejection, the `--from` ownership warning, the AEAD-invalidity warning, and the five fuzz targets are consistent with the code/docs. README (`README.md:60-66`, `.tr.md:59-65`) lists the verify/identity JSON fields correctly; README does not explicitly state that signer lacks the `recipient_id_hex` field, but the example JSON in the release notes lacks the field and the code does not write it either.

### 5.3 SBOM and version

`Cargo.toml:3`, root `Cargo.lock`, `fuzz/Cargo.lock` → `sable 0.9.0-alpha.1`; both `cargo metadata --offline --locked` runs exit 0; Cargo.lock differences are version only. SBOM: CycloneDX 1.5, root `pkg:cargo/sable@0.9.0-alpha.1`, **139 components / 140 nodes**, 263 edges, 0 dangling, 140/140 reachable, 139/139 licenses; `serialNumber=urn:uuid:824abfc2-1a81-5a3c-b29f-e7a628a62821`, no metadata timestamp; official CycloneDX 1.5 schema + jsonschema 4.26.0 → **0 errors**. Two generations + committed file are byte-identical: SHA-256 `1ea3e4236923f194389d76434eec59474ea97a77773aaee4ba42ce018fd447fc`. There are no new normal/dev dependencies.

### 5.4 Links

At the start of the review: 80 `.md` = **40 complete pairs**, 80/80 switches correct; of 520 relative links, 4 were missing: `RELEASE_NOTES_v0.9.0-alpha.1.md:79,122` → TR report and `RELEASE_NOTES_v0.9.0-alpha.1.en.md:78,122` → EN report. When this TR report was created, the TR targets resolved. **Final state: 81 `.md`, 40 complete pairs + 1 unpaired TR report, 520 relative links, 2 missing** — the `lab/docs/research/independent-verification-v0.9.en.md` target in `RELEASE_NOTES_v0.9.0-alpha.1.en.md:78,122` does not exist. The EN counterpart (with a language switch) should be added, and then an English switcher should be put in this TR report (**82 `.md` / 41 pairs**). There is no actual wrong-language link; the remaining candidates in the automated scan are the intentional bilingual link lists in the release notes.

## 6. Reproduction

`python scripts/check_reproducible.py --offline` in the default environment (the script uses `pwsh -NoProfile -File scripts/build.ps1` on Windows) **exit 0** (26 s):

```text
target\repro-a\release\sable.exe  sha256=01d5ba8ab2bd259578e447f7f6b0b5377d8c8de0d7914e462e5083aa822b5ae4  bytes=1370624
target\repro-b\release\sable.exe  sha256=01d5ba8ab2bd259578e447f7f6b0b5377d8c8de0d7914e462e5083aa822b5ae4  bytes=1370624
reproducibility check OK: two release builds are byte-identical
```

Both builds are byte-identical. The hash differs from v0.8 (`01d5ba…`, 1,370,624 bytes) — expected because `src/main.rs` changed. The check is limited to the same machine/toolchain; the CI `reproducible` job was not run here; long fuzz/SMT runs were not performed.

## 7. Findings (in order of severity)

1. **[Low–medium — pre-release] Missing EN v0.9 verification report.** `RELEASE_NOTES_v0.9.0-alpha.1.en.md:78,122` → `lab/docs/research/independent-verification-v0.9.en.md` is broken; final state is 81 `.md`, 40 complete pairs + 1 unpaired TR report, 520 relative links, 2 missing. The EN report should be added with a switcher, then an EN switcher should be placed in the TR report (82 `.md`/41 pairs).
2. **[Low — test coverage] `--json` error paths and the absence of the signer field are not directly tested.** The success JSONs are well tested at field/format level; however, for `verify --json` wrong `--from`/unsigned/tampered/truncated file, and for `identity --json` invalid or missing file, it is not asserted that stdout stays empty. The signer JSON test also does not check that `recipient_id_hex` is not written. Code review shows the correct behavior (§2.1-2.2); tests are recommended for these contracts.
3. **[Low — maintenance risk] JSON is hand-concatenated.** All current string fields are hex or constant literals, so escaping is safe; however, adding a new free-form string field would make manual `println!` concatenation fragile. A shared/small JSON writing helper or use of serde (at the cost of a runtime dependency) could be considered in the future.

**Remaining risks:** ALPHA and no independent audit; `verify --json` validates only the signature transcript — it provides no AEAD validity, content decryptability, key ownership, freshness, or revocation (`signature_verified: true` is not a security/ownership approval); `identity --json` only reads a public key file and does not prove its owner; the v0.9 GitHub release has not yet been published (8 releases v0.1–v0.8 were verified); the EN v0.9 report is pending. Reproduction is a controlled same-environment check; CI runs were not observed here; fuzz targets were only compiled with `cargo check`, libFuzzer smoke was not run here; there is no comprehensive side-channel/fuzzing work; passing tests/ACVP/SBOM is not a security proof.

**Conclusion:** v0.9's focus, the two JSON outputs, are produced with the correct fields, as valid JSON, and only on success; all string fields are hex/constant, so there is no injection; existing human-readable outputs are preserved. The verify fuzz target is correct and five targets compile. The Bubbles naming, version/lock/SBOM, test/ACVP counters, GitHub release titles/bodies, and the byte-identity of the two release builds were verified. There is no critical or medium-high-severity code defect; the remaining items are the EN report and low-severity test/maintenance notes.

---

## Addendum — fix verification (2026-12-20, 15:56–15:57 +03:00)

**Status:** `main`, `HEAD = 8b160e6`; the fixes are in the uncommitted working tree. In this addendum only this report file was changed. The first-round sections above record the time of the initial review; the current state is as follows.

| Previous finding | Verification of the final state | Result |
|---|---|---|
| §7.2 It was not directly tested that stdout stays empty on `--json` error paths | Added to `tests/cli.rs`: `verify --json` wrong `--from` (bob.sigpub) → `assert_failed` + `out.stdout.is_empty()`; `verify --json` unsigned v1 → `assert_failed` + stdout empty; `verify --json` tampered signature → `assert_failed` + stdout empty. `identity --json` corrupt public key file (`bad_pub`) → `assert_failed` + stdout empty. All run the real sable process. | **PASS** |
| §7.2 The signer JSON test did not assert the absence of the `recipient_id_hex` field | To the signer `identity --json` block in `tests/cli.rs`, the assertion `signer_identity_json.get("recipient_id_hex").is_none()` was added. In the code, the signer branch still writes only `kind`, `fingerprint_hex`, `size_bytes`. | **PASS** |
| §7.2 Test count / new function | The code (`src/main.rs`) did not change this round; only `tests/cli.rs` assertions were added. There are still **4 test functions** in the CLI; there is no new function. Totals **35 Windows / 36 Unix**, **11 unit** are unchanged. | **PASS** |

**Rerun:** `.\scripts\build.ps1 test --offline --locked --quiet` → 11 unit + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **35/35**, exit 0; clippy `-DenyWarnings` exit 0; `cargo fmt --check` exit 0. All new test assertions passed. The counters in the documentation (35/36, 11 unit, 115 ACVP, 14 lab, 139/140 SBOM) are unchanged and consistent.

**Link status:** The English language switch has been added to the TR report → language switches are **81/81** correct. At the time of review (15:56:57), `independent-verification-v0.9.en.md` had not yet been created; therefore, in 81 `.md` files, **3 of 521 relative links are missing**: `RELEASE_NOTES_v0.9.0-alpha.1.en.md:78,122` (EN report links) and the TR report's English switcher. When the EN report is added, these three links will resolve; the expected final state is **82 `.md` / 41 complete pairs / 522 relative links / 0 missing**. This is a continuation of the first-round "EN report pending" item; it is not a new issue.

**Latest update (15:57:14):** `independent-verification-v0.9.en.md` was created at 15:57:09 (it links back to the TR report). The final scan: **82 `.md`, 41 complete pairs, 522 relative links, 0 missing.** The wait for the EN report has also ended.

**Remaining state:** The first-round test-coverage finding was closed for the basic `--json` error contracts (wrong `--from`, unsigned, tampered, corrupt recipient key) and the absence of the signer field. A small variant gap remains: for `verify --json`, an assertion that stdout is empty on truncated/corrupt frame and trailing-data errors, and for `identity --json`, the corrupt **signer** file variant, are not additionally tested; because the code returns through the same early-`Err` path without writing JSON, the risk is low. The maintenance risk of hand-concatenated JSON (if a new free-form string field is added) and the known ALPHA/side-channel/environment limits remain. **There is no open significant code issue; the EN v0.9 report has also arrived, and no work remains open.**
