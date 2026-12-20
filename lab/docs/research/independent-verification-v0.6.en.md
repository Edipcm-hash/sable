# Sable v0.6.0-alpha.1 — Independent Verification Report (v0.6 round)

> [Türkçe](independent-verification-v0.6.md) | **English**

- **Date:** 2026-12-20, 14:33–14:38 (+03:00)
- **Branch / commit:** `main`; `HEAD = 89f30c93b01c88f6c681dfda541ab224b57fd1ff` (`release: Sable v0.5.0-alpha.1 - locked buffers, cargo-deny and timing probes`). v0.6 changes are in the uncommitted working tree.
- **Status:** 22 tracked files are modified; new: `scripts/check_reproducible.py`, `fuzz/fuzz_targets/identity.rs`, `RELEASE_NOTES_v0.6.0-alpha.1.{md,en.md}`. `src/identity.rs` adds the new public parser; `Cargo.toml`/`Cargo.lock`/`fuzz/Cargo.lock` changed only the version; the documentation, `sbom.cdx.json`, `.github/workflows/{ci,fuzz}.yml`, and `fuzz/` were updated.
- **Method:** Read-only inspection, detailed code review, tests/lint, `cargo check` (Linux target and fuzz), two actual release builds, and generating the SBOM twice into temporary files. Only this report was created; test/build outputs are under `target/` (gitignored). The temporary SBOM files were deleted. Passing tests is not a security proof.

## 1. PASS/FAIL table

| # | Check | Result | Evidence |
|---:|---|---|---|
| 1 | Branch/commit and working-tree determination | PASS | `main`, `89f30c9`, v0.6 changes uncommitted |
| 2 | Root tests (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 10 unit + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **34/34**, exit 0 |
| 3 | Root clippy + fmt | **PASS** | `-DenyWarnings` clippy exit 0; `cargo fmt --check` exit 0 |
| 4 | Lab tests + clippy + fmt | **PASS** | 7 library + 7 integration = **14/14**; clippy `-D warnings` exit 0; fmt exit 0 |
| 5 | Build for the Linux target | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 6 | `cargo deny check` | **PASS** | cargo-deny 0.22.3: `advisories ok, bans ok, licenses ok, sources ok`, exit 0; only 12 `duplicate` warnings |
| 7 | `inspect_identity_header` behavior | **PASS** | Length/magic/version/KDF/AEAD/parameter logic is correct; at ≥50 bytes it runs the same code as `inspect_identity_file`; extra bytes are ignored (§2) |
| 8 | Documentation of the new public API | PASS (there is a test-coverage note) | `src/identity.rs:708-712` doc is sufficient; `src/lib.rs` has `pub mod identity` access; there is no direct unit test (§2.4) |
| 9 | Fuzz `identity` target + binary definition | **PASS** | `fuzz/fuzz_targets/identity.rs` calls `inspect_identity_header(data)`; `fuzz/Cargo.toml` has `[[bin]] name="identity"`, `test/doc/bench=false` |
| 10 | Compilation of fuzz targets | **PASS** | With `TEMP/TMP=target\tmp` and `C:\msys64\mingw64\bin` added to `PATH`, `cargo check --manifest-path fuzz/Cargo.toml --offline --bins` exit 0 (6.9 s, g++ 16.2.0) |
| 11 | Fuzz workflow/README consistency | **PASS** | The `fuzz.yml` loop is `inspect decrypt public_keys identity`; the EN/TR READMEs list the four targets and the commands |
| 12 | Code review of the reproducible script | **PASS** | Two separate clean `target/repro-a,b` directories; remap added to RUSTFLAGS; SOURCE_DATE_EPOCH=0; `--locked`; the `--offline` option; correct binary name; hash comparison and exit 1 (§3) |
| 13 | Reproduction run | **PASS** | After preparing the environment, exit 0; both builds `daf93e73301c5a5972dec98c230880c32737c4ed1ba539b3813318832df63ac8`, **1,347,072 bytes** — exactly matching the supplied hash/size |
| 14 | Windows GNU prerequisite of the reproduction command | **FAIL (low, tooling/documentation)** | Plain `python scripts/check_reproducible.py --offline` in this shell exited 1 with `dlltool.exe: program not found`; it passed with `build.ps1`'s PATH/TEMP preparation (§3.1) |
| 15 | CI `reproducible` job | PASS (static) | `ci.yml:84-96`: checkout, stable Rust, rust-cache, `python3 scripts/check_reproducible.py`; not yet run in CI |
| 16 | The 4 CI jobs (test, audit, deny, reproducible) | PASS (static) | Four jobs are defined; `rust-version: "1.87"` was added to `deny`; permissions are top-level `contents: read` |
| 17 | SBOM format/schema | **PASS** | CycloneDX 1.5, official `bom-1.5.schema.json` + jsonschema 4.26.0 → 0 errors |
| 18 | SBOM counts/determinism | **PASS** | Root `sable@0.6.0-alpha.1`; 139 components, 140 nodes, 263 edges, 0 dangling, 140/140 reachable, 139/139 licenses. Two generations + committed file are byte-identical: SHA-256 `f5fe81ff4d0030caf8ca5cb1a2a8b9559a4dd6dd6fbfbd8573fcf8d3f517d726`; no new dependencies |
| 19 | Version/lock consistency | **PASS** | `Cargo.toml:3`, root `Cargo.lock`, `fuzz/Cargo.lock` → `0.6.0-alpha.1`; root+fuzz `cargo metadata --offline --locked` exit 0; Cargo.lock diff is version only |
| 20 | Documentation consistency | **PASS** | The docs agree on 0.6.0-alpha.1, 34/35 tests, 115 ACVP, 14 lab, 139/140 SBOM, 4 fuzz targets, and the reproducible job; v0.5 notes/reports are unchanged |
| 21 | Language switches (before report) | **PASS** | 68 `.md` = **34 complete pairs**; 68/68 switches are correct; there is no actual wrong-language link (the candidates are intentional paired lists in release notes) |
| 22 | Links after this report is added | **FAIL (low–medium, pre-release)** | 69 `.md`, 34 complete pairs + 1 unpaired TR report; 416 relative links, 2 remaining missing: `RELEASE_NOTES_v0.6.0-alpha.1.en.md:54,96` → `lab/docs/research/independent-verification-v0.6.en.md` (§4.2) |

**Overall:** The tests, Linux build, `cargo deny`, behavior of the new parser, compilation of the fuzz targets, the logic of the reproducible script and the actual result of two builds, and SBOM determinism were verified. I found no critical or medium-high-severity code defect. Remaining work: adding the EN v0.6 report, documenting/automating the Windows GNU prerequisite of the reproducible command, and adding direct tests for the new API.

## 2. Identity header parser and fuzz target

### 2.1 Code and behavior

`src/identity.rs:700-706` `inspect_identity_file`: opens the file, reads exactly 50 bytes with `read_exact`, and calls the new `inspect_identity_header(&head)`. For short files, the error still occurs during the `read_exact` stage as `Error::Io` (behavior preserved).

`src/identity.rs:708-741` `pub fn inspect_identity_header(head: &[u8]) -> Result<IdentityFileSummary>`:

- `head.len() < 50` → `Error::Format("kimlik dosyası başlığı 50 bayttan kısa")`; for lengths of 50 or more, `&head[..50]` is taken and **extra bytes are ignored** (explicitly stated in the doc).
- If the magic is not `SBLK`, `Format`; if the version is not 1/2, `Unsupported`; if KDF is not 1 / AEAD is not 1, `Unsupported`; `IdentityFileParams` is read little-endian and `params.validate()` is called (`m_cost` 8 MiB–256 MiB, `t_cost` 1–16, `p_cost` 1–8, `m_cost >= 8*p_cost`; violation `Format`).
- Return: `IdentityFileSummary { version, m_cost_kib, t_cost, p_cost }`; salt/nonce are not returned, and the encrypted secret/AEAD tag is not verified — the doc says this explicitly.
- Bytes beyond 50 are never accessed under any condition; the indices are compile-time constants; there is no panic path. Since `inspect_identity_file` runs the same code for all inputs ≥50 bytes, the behavior is equivalent; the only difference is that the raw API returns `Format` instead of `Io` for <50 bytes, and this conforms to the function's contract.

The public API is accessible as `sable::identity::inspect_identity_header` (`pub mod identity`); it is not in the root `pub use identity::{...}` list (`src/lib.rs:52-54`), but the release notes give the module path correctly. The doc comment is short but correct; it makes no security claim.

### 2.2 Test coverage (low finding)

There is **no direct unit/integration test** for the new API: in the tests under `tests/` and `src/identity.rs`, `inspect_identity_header` is called only indirectly through `inspect_identity_file`; the only direct caller is the fuzz target, and it ignores the result (`let _ = ...`). Thus short (<50) input, ignoring extra bytes, invalid magic/version/KDF/AEAD and parameter-range errors, the return fields, and equivalence with the file function are not pinned by automated tests; I verified these by code review, not by running them. Recommendation: 4–6 small unit tests for these scenarios. The fuzz target checks for the absence of panics; it does not assert the correct error type. Additionally, adding the new API to the root re-export could be considered for consistency (not a functional omission).

### 2.3 Fuzz target, build, and READMEs

`fuzz/fuzz_targets/identity.rs`: `#![no_main]`, `libfuzzer_sys::fuzz_target!(|data: &[u8]| { let _ = sable::identity::inspect_identity_header(data); });`. At the end of `fuzz/Cargo.toml`, `[[bin]] name="identity"`, `path="fuzz_targets/identity.rs"`, `test=false`, `doc=false`, `bench=false` were added. `fuzz/Cargo.lock` only changed `sable`'s version to `0.6.0-alpha.1`. The heading and loop of `.github/workflows/fuzz.yml` are now `for target in inspect decrypt public_keys identity;`; the EN/TR READMEs describe the four targets, the `cargo +nightly fuzz run identity` command, and the local Windows-GNU libFuzzer limitation.

**Verification:** With `C:\msys64\mingw64\bin` (g++ 16.2.0) in `PATH`, `TEMP=TMP=target\tmp`, and `CARGO_TARGET_DIR=target\fuzz-check`, `cargo check --manifest-path fuzz/Cargo.toml --offline --bins` **exit 0** (6.9 s; the four fuzz bins were compiled with the `sable-fuzz` package). This is only `cargo check`; linking/running the libFuzzer runtime was not tried on Windows GNU (a known limitation), and the GitHub fuzz smoke was not run in this environment. The `--offline` in the READMEs is not required; CI runs online.

## 3. Reproducible build

### 3.1 `scripts/check_reproducible.py`

Code review (`:23-43, 46-74`):

- `TARGET_DIRS = target/repro-a, target/repro-b`; in the loop, for each target it first runs `shutil.rmtree` (if present), then runs `cargo build --release --locked --target-dir <dir>` in a separate, clean target directory (plus `--offline` if supplied). The two builds do not share the same artifact directory; it really compiles from scratch twice. Because they share the same `CARGO_HOME`, toolchain, source, and environment, this is not "independent environment reproduction" but a controlled same-environment check; the docstring and release notes state this correctly.
- `env = os.environ.copy()`; `remap = "--remap-path-prefix=<ROOT>=/sable"`; if a `RUSTFLAGS` value exists, it is joined with a space (`prefix + remap`), and `SOURCE_DATE_EPOCH=0` is set. This prevents the checkout path from being embedded in the binary; it is meaningful within a single environment. (General Rust limitations apply, such as Cargo possibly preferring `CARGO_ENCODED_RUSTFLAGS` to RUSTFLAGS if it exists in the environment, or paths containing spaces in RUSTFLAGS — neither is present in this environment.)
- The binary name is `sable.exe` if `os.name == "nt"`, otherwise `sable`; the `target_dir/release/<ad>` path is correct. If the file is missing, `SystemExit`; if the SHA-256 hashes differ, it writes "FAILED" to stderr and does `return 1`; if equal, "OK" and `return 0`. A subprocess error with `check=True` raises `CalledProcessError` → nonzero exit. The error return is correct.
- For `target/repro-a` and `target/repro-b`, `git check-ignore -v` → `.gitignore:1:/target/`; within scope.

**Running it.** The first plain call, `python scripts/check_reproducible.py --offline`, in this shell gave **exit 1**: `error calling dlltool 'dlltool.exe': program not found` (while compiling getrandom/windows-sys). This stems from the environment preparation that `build.ps1` performs not being present in the script. When `.tools\bin` and the Android NDK LLVM bin (`llvm-dlltool.exe`) were added to `PATH`, and `TEMP/TMP=target\tmp` was set as in `scripts/build.ps1`, the script gave **exit 0** (25.9 s). Result:

```text
target\repro-a\release\sable.exe  sha256=daf93e73301c5a5972dec98c230880c32737c4ed1ba539b3813318832df63ac8  bytes=1347072
target\repro-b\release\sable.exe  sha256=daf93e73301c5a5972dec98c230880c32737c4ed1ba539b3813318832df63ac8  bytes=1347072
reproducibility check OK: two release builds are byte-identical
```

The hash and size are exactly the same as the supplied local result. **Low-severity tooling/documentation finding:** README `:129` and release notes `:20-23` give the command directly as `python scripts/check_reproducible.py`; in this Windows GNU environment, the command does not work without the dlltool/NDK PATH and TEMP setting. The script should perform its own PATH/TEMP preparation for this environment (inherit build.ps1's logic), or the prerequisite should be stated clearly in the README/release notes. Since CI is Ubuntu, it is not affected by this issue.

### 3.2 CI jobs

`ci.yml:84-96` `reproducible` job: `actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2`, `python3 scripts/check_reproducible.py` — correct; the script runs without `--offline` (CI has network access), with `--locked` inside. It has not yet run in CI; GitHub Actions was not observed in this environment. The cache may speed up the cargo/target parts other than `target/repro-*`, which the script deletes; the two builds still use separate clean directories.

There are **4 CI jobs** in total: `test` (fmt, clippy, production tests, doc, lab, release build, SBOM generation/diff/upload), `audit` (`rustsec/audit-check@v2.0.0`, with `checks: write` only in this job), `deny` (`EmbarkStudios/cargo-deny-action@v2.1.5`, `command: check`, with **`rust-version: "1.87"`** added — the v0.5 MSRV risk is eliminated), and `reproducible`. The top-level permission is `contents: read`; sufficient. `deny.toml` does not conflict with these new jobs: `cargo deny check` exit 0, with only 12 `duplicate` warnings (block-buffer, cpufeatures, crypto-common, digest, getrandom, hybrid-array, keccak, rand_core, sha2, syn, windows-link, windows-sys). The previous `license-not-encountered` warning is gone (Unlicense was removed from the allow-list).

## 4. SBOM, version, and documentation

### 4.1 SBOM and lock

`Cargo.toml:3`, root `Cargo.lock`, `fuzz/Cargo.lock` → `sable 0.6.0-alpha.1`; the lock differences are only the version line (`--locked` metadata exits 0 for root and fuzz). There are no new normal/dev dependencies; the release notes `:66-67` are correct. `sbom.cdx.json`: `bomFormat=CycloneDX`, `specVersion=1.5`, root `pkg:cargo/sable@0.6.0-alpha.1`, **139 components / 140 nodes**, 263 edges, 0 dangling, 140/140 reachable, 139/139 license expressions; `region 4.0.2`, `mach2 0.7.0`, and `dudect-bencher 0.7.0` are present; `serialNumber=urn:uuid:88c61655-e42d-502a-884e-39e30e281eb6`, no `metadata.timestamp`. Official CycloneDX 1.5 schema + jsonschema 4.26.0 → **0 errors**. The script's output was generated twice into temporary files; together with the committed file, all three are byte-identical: SHA-256 `f5fe81ff4d0030caf8ca5cb1a2a8b9559a4dd6dd6fbfbd8573fcf8d3f517d726`. The SBOM generation/diff/upload steps in CI are preserved.

### 4.2 Documentation, numbers, and links

README(.tr), SECURITY(.en), ARCHITECTURE(.en), THREAT_MODEL(.en), ROADMAP(.en), CHANGELOG(.en), and the v0.6 release notes(.en): version **0.6.0-alpha.1**, tests **34 Windows / 35 Unix (unchanged)**, **115 ACVP**, **14 lab**, **139/140 SBOM**, four fuzz targets (`inspect`, `decrypt`, `public_keys`, `identity`), and the `reproducible` job are consistent. All of the release-notes claims "1,347,072 bytes", "the two release builds are byte-identical", "no new normal/dev dependencies", and "the test count is unchanged" were verified. The v0.5 release notes and v0.5 verification reports were not changed this round (git status clean).

**At the start of the review:** 68 `.md` = **34 complete pairs**, 68/68 language switches correct; of 416 relative links, 4 were missing: 2 from the v0.6 release notes to the TR report (`RELEASE_NOTES_v0.6.0-alpha.1.md:57,99`) and 2 to the EN report (`RELEASE_NOTES_v0.6.0-alpha.1.en.md:54,96`). When this TR report was created, the TR targets resolved. **Final state: 69 `.md`, 34 complete pairs + 1 unpaired TR report, 416 relative links, 2 missing** — the `lab/docs/research/independent-verification-v0.6.en.md` target in `RELEASE_NOTES_v0.6.0-alpha.1.en.md:54,96` does not exist. Because of the constraint to create only the TR file, the EN report was not added; before release the EN counterpart (with a language switch) should be added, and then an English language switch should also be placed in this TR report (at which point there would be 70 `.md`/35 pairs). The pre-report count of 68 `.md`/34 pairs was consistent with the expected "68 md/416 links"; after the report, instead of 2, only the EN report's two links remained missing. The remaining candidates in the wrong-language link scan are only the intentional bilingual link lists in the release notes (e.g., README.md / README.tr.md together); there is no actual wrong-language link.

## 5. Findings (in order of severity)

1. **[Low–medium — pre-release] Missing EN v0.6 verification report.** `RELEASE_NOTES_v0.6.0-alpha.1.en.md:54,96` → `lab/docs/research/independent-verification-v0.6.en.md` is broken; final state is 69 md, 34 complete pairs + 1 unpaired TR report, 2 missing of 416 relative links. The EN report should be added with a switcher, then an EN language switch should be placed in the TR report.
2. **[Low — tooling/documentation] `check_reproducible.py` does not set up the Windows GNU environment prerequisites itself.** Plain `python scripts/check_reproducible.py --offline` in this shell exited 1 with `dlltool.exe: program not found`; with a `build.ps1`-like PATH (`.tools\bin` + NDK LLVM) and `TEMP/TMP=target\tmp`, it exited 0 and produced the expected hash. README `:129-131` and release notes `:20-23` give the command directly; a prerequisite note should be added or the script should perform `build.ps1`'s environment preparation. Ubuntu CI is unaffected.
3. **[Low — test coverage] There is no direct test for the new `inspect_identity_header`.** I verified its behavior by code review; unit/integration tests should be added for a short header, extra bytes, invalid magic/version/KDF/AEAD, parameter limits, and equivalence with `inspect_identity_file`. The fuzz target only checks for the absence of panics; it does not assert the correct error/return. Optional: add the new API to the root re-export list at `src/lib.rs:52-54`.
4. **[Low — scope note] The reproduction check is limited to the same environment:** the two builds use the same toolchain, `CARGO_HOME`, environment variables, and source tree; there is no guarantee across different machines/OS/compilers. The documentation says this correctly; nevertheless, the sentence "no reproducible build" remains historical in the old v0.3 section of ROADMAP, while the current section describes the controlled check. The CI `reproducible` job has not yet run in this environment.

**Remaining risks:** ALPHA and no independent audit; the reproducible check is controlled/same-environment, with no signed release; fuzz targets were only compiled with `cargo check`, libFuzzer smoke was not run here, and there is no comprehensive fuzzing campaign; the new parser is header-only and does not validate the file's total length/AEAD (by design; its name and doc say so); `inspect_identity_file` behavior is unchanged; cargo-deny only warns about duplicates; memory-locking/timing side-channel limits are as in v0.5; the Unix-specific permission test was not run on this Windows machine (the Linux target was verified with `cargo check`); the SL-128 laboratory is experimental.

**Conclusion:** Both focuses of v0.6 were verified: `inspect_identity_header` is a correct and safe header-only parser; the reproducible script really performs two release builds in two separate clean target directories and produces byte-identical results (`daf93e73…`, 1,347,072 bytes); four fuzz targets, including the `identity` target, compile with `cargo check`; SBOM/schema/determinism and the version documentation are consistent. There is no critical/medium-high-severity code defect. The remaining important work is adding the EN v0.6 report; the rest are low-severity tooling/documentation/test-coverage improvements.

---

## Addendum — fix verification (2026-12-20, 14:38–14:40 +03:00)

**Status:** `main`, `HEAD = 89f30c9`; the fixes are in the uncommitted working tree. In this addendum only this report file was changed. The first-round sections above record the time of the initial review; the current state is as follows.

| Previous finding | Verification of the final state | Result |
|---|---|---|
| §3.1 The reproduction command required a dlltool/TEMP prerequisite on Windows GNU | `scripts/check_reproducible.py:43-49` on Windows (`os.name == "nt"`) runs `cargo build --release --locked --target-dir ... [--offline]` through `pwsh`/`powershell -NoProfile -File scripts/build.ps1`; build.ps1 prepares the dlltool/NDK PATH and TEMP itself. With `dlltool` absent from the default PATH and `TEMP=D:\Temp`, plain `python scripts/check_reproducible.py --offline` gave **exit 0** (27.8 s); both outputs are byte-identical with hash `daf93e73301c5a5972dec98c230880c32737c4ed1ba539b3813318832df63ac8` and **1,347,072 bytes**. The Linux CI path (`os.name != "nt"`) remains directly cargo; the RUSTFLAGS/SOURCE_DATE_EPOCH environment variables are forwarded to the subprocess. | **PASS** |
| §5.3 No direct test existed for the new parser | `src/identity.rs` tests now include `inspect_identity_header_validates_structure_without_decrypting`: valid v2 header and return fields, 123 extra bytes ignored, 49-byte short input (`Format`), bad magic (`Format`), version 99 / bad KDF / bad AEAD (`Unsupported`), `m_cost=0` (`Format`). Only this test was run: **1 passed, 0 failed**, 10 tests filtered → total unit tests **11**. | **PASS** |
| §4.2 Test counts/documentation consistency | README.md/README.tr.md, docs/ARCHITECTURE(.en), CHANGELOG(.en), RELEASE_NOTES v0.6(.en), and the new v0.6 section of ROADMAP now say **Windows 35, Unix 36, 11 unit**; the 34/35 in the old v0.5 sections remained historical. The full test suite was not rerun (on request); the previous 34/34 plus the passing new unit test are consistent with the 35/36 count. | **PASS** |
| §5.1 EN v0.6 report and language switch were missing | The language switch pointing to the English report has been added to the TR report; `independent-verification-v0.6.en.md` was created during this review (14:39:15) and links back to the TR report. Final link scan: **70 `.md`, 35 complete pairs, 70/70 language switches, 418 relative links, 0 missing**. The report links in the EN release notes resolve. | **PASS** |

**Remaining state:** All low-severity findings from the first round have been closed; no new issue was found. Optional minor note: `inspect_identity_header` is still not in the `src/lib.rs:52-54` root re-export list (accessible via the module path; not a functional omission). Unchanged limits: reproduction is a controlled/same-environment check, and the CI `reproducible` job was not observed here; fuzz targets were only compiled with `cargo check`, libFuzzer smoke was not run here; the presence of tests/ACVP/SBOM is not a security proof, and alpha should not be used in production.
