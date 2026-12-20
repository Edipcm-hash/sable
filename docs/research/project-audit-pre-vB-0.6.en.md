# Sable — Project Health Audit Before vB-0.6

> [Türkçe](project-audit-pre-vB-0.6.md) | **English**

- **Audit snapshot:** Main repository `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = 9d56e539ceeef7671d1958f4cdfb83fd238f419d` (`docs: refresh container visual and add vB-0.5 Beta test graphics`; the documentation/visual commit after the vB-0.5 Beta release commit `dff553d`). Lab repository `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = 6a9793c980c0559c4e2e6fcdfe204784df1dc16c` (vB-0.5 Beta).
- **Date:** 2026-12-21, 00:24–00:29 (+03:00). Only this new report file was created; no other file was modified, and nothing was written to the Lab repository.
- **Snapshot/drift note:** Main tests were taken on the clean `9d56e53` working tree, and Lab tests on `6a9793c`. While the audit was ongoing, the lead began vB-0.6 (Bloo) preparation in parallel: the main working tree later became dirty, and Lab `main` became `c2a4558` (`vB-0.6 Beta (Bloo)`). This report is for the requested **9d56e53 / 6a9793c baseline**; vB-0.6 changes are out of scope. Later line numbers are relative to the `git show 9d56e53:<file>` baseline.

## 1. PASS/FAIL table

| # | Check | Result | Evidence |
|---:|---|---|---|
| 1 | Baseline and scope | PASS (limitation note §7) | Main `9d56e53` (docs/visual commit after the vB-0.5 tag), Lab `6a9793c`; during the audit the lead moved to vB-0.6 preparation, drift is noted at the end of the report |
| 2 | Root tests, doc tests | **PASS** | `build.ps1 test --offline --locked --quiet`: **37/37** Windows (12 unit + 5 ACVP + 4 CLI + 1 known_answer + 2 robustness + 9 roundtrip + 3 signing + 1 doc), exit 0; `cargo test --doc --offline --locked`: 1/1, exit 0 |
| 3 | Clippy + fmt | **PASS** | `clippy --all-targets -DenyWarnings` exit 0; `cargo fmt --check` exit 0 |
| 4 | Build for the Linux target | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 5 | `cargo deny check` | **PASS** | advisories/bans/licenses/sources ok; only 12 `duplicate` warnings; `deny.toml` has allowed licenses/registry policy |
| 6 | Test Me smoke | **PASS** | With the `sable 0.5.0-beta.1` release binary: **PASS: 43 checks in 0.1s**, exit 0; no temporary folder remained |
| 7 | Reproduction | **PASS (controlled environment)** | `scripts/check_reproducible.py --offline` exit 0; both builds `8d93ea4f12410e5e2280e95ad93d0cc48ef50e1d27837c1a395e5a1ee9fec910`, **1,372,160 bytes** |
| 8 | SBOM generation, currency, schema | **PASS (local)** | Two separate generations + committed `sbom.cdx.json` are byte-identical: SHA-256 `b63aca5bc28422750fc08c97152aad114630cf030bb1c44bcf53aac8e6da0466`; official CycloneDX 1.5 schema + jsonschema: **0 errors** |
| 9 | SBOM content | **PASS** | root `pkg:cargo/sable@0.5.0-beta.1`, **139 components / 140 nodes**, 263 edges, 0 dangling, 140/140 reachable, 139/139 licenses; deterministic `serialNumber` |
| 10 | Metadata/lock | **PASS** | `Cargo.toml`, root `Cargo.lock`, `fuzz/Cargo.lock` → `0.5.0-beta.1`; root + fuzz `cargo metadata --offline --locked` exit 0; no new dependencies |
| 11 | Python script compilation | **PASS** | `python -m py_compile scripts/check_reproducible.py scripts/generate_sbom.py scripts/test_me.py` exit 0 (build.ps1 is PowerShell, so it is not included in the Python compilation) |
| 12 | Release-notes integrity | **PASS** | No `RELEASE_NOTES_*` at the main root; `release-notes/` has **30 files** = 28 notes (v0.1–v0.9 + vB-0.1–vB-0.5, TR/EN) + 2 indexes; the index has **14 versions**; Lab `release-notes/` has **12 files** = 10 notes (vB-0.1–vB-0.5 TR/EN) + 2 indexes |
| 13 | Main link/language check | **PASS** | Baseline **64 `.md`**, 32 complete pairs, **64/64 switches**, **656 relative links**, **0 missing**; link edits in the migrated old notes are only `../` prefixes; after this report **65 `.md`**, 32 complete pairs + 1 unpaired TR report, **656 links / 0 missing** |
| 14 | Visuals | **PASS** | Under `docs/assets/` there are `sable-container-v2.{en,tr}.svg/.png`, `test-summary-vB-0.5.{en,tr}.png`, and `fuzz-targets-vB-0.5.{en,tr}.png`; README image links resolve; the test/fuzz images are explicitly stated to be snapshots |
| 15 | GitHub release body/tag consistency | **PASS** | Main repo has **14 releases** (v0.1–v0.9 + vB-0.1–vB-0.5); titles are preserved, all 14 bodies exactly match the current migrated TR notes; all are `prerelease=true`; Lab has 5 beta releases including vB-0.5 |
| 16 | Release artifact/checksum/provenance/signature | **FAIL — MEDIUM** | All 14 main GitHub releases have asset count **0**; Lab releases also have no assets. No tracked `*.sha256/checksum/provenance/.sig/.asc/.intoto/attestation` file exists in the repo; CI uploads only the SBOM artifact (`.github/workflows/ci.yml:49-53`) and publishes no binary/checksum; `check_reproducible.py:64-76` only prints the two hashes and does not pin the expected hash. There is no signed release/attestation |
| 17 | CI SBOM schema validation | **FAIL — MEDIUM** | `.github/workflows/ci.yml:43-53` generates the SBOM, compares it with the commit, and uploads the artifact; there is no schema/jsonschema/content validation step. In the local audit the schema gave 0 errors, but CI will not catch a future invalid-SBOM regression |
| 18 | Windows CI coverage | **FAIL — LOW–MEDIUM** | `ci.yml:13,56,67,76` and `fuzz.yml:10` use only `ubuntu-latest`; the Windows build, `scripts/build.ps1`, Windows's 37 tests, and Windows-specific file/permission behavior are not in automated CI. This audit verified locally on Windows; CI has no such assurance |
| 19 | Third-party action/cargo-fuzz pinning | **FAIL — LOW (hardening)** | CI/audit use tags such as `actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2`, `rustsec/audit-check@v2.0.0`, and `EmbarkStudios/cargo-deny-action@v2.1.5`; there is no commit SHA pinning. `fuzz.yml:29` `cargo install cargo-fuzz --locked` does not fix the version. Supply-chain hardening is recommended |
| 20 | README fuzz CI link | **FAIL — LOW (documentation)** | `README.md:151-153` and `README.tr.md:151-154` link to `.github/workflows/ci.yml` as the CI configuration immediately after the fuzz targets; the fuzz workflow is `.github/workflows/fuzz.yml` and is only `workflow_dispatch`. The reader goes to the wrong workflow |
| 21 | ROADMAP currency | **FAIL — LOW (documentation)** | `docs/ROADMAP.md:244-268` and `docs/ROADMAP.en.md:250-274` still have the heading "Ongoing vB-0.5 Beta"; item 3 lists the fuzz targets only as `inspect, decrypt, public_keys, identity, verify`, missing `valid_mutations`, added in vB-0.5. After the vB-0.5 release this section should be moved to the vB-0.6 backlog/updated |
| 22 | `--force` error path | **FAIL — LOW–MEDIUM (data-loss risk)** | `src/main.rs:391-405`: if an output already exists and `--force` is given, `commit_temp` first does `fs::remove_file(out)`, then `tmp.persist(out)`. If `persist`/rename fails (e.g. Windows file lock, AV, disk error), the old output is deleted and the new output is not written. Without `--force` the output is preserved; successful `--force` behavior is as expected |
| 23 | Static code/security review | **PASS (review; not a guarantee)** | `#![forbid(unsafe_code)]` at the top of `src/lib.rs` and `src/main.rs`; panic/verification/error paths were scanned in `src/container.rs`, `identity.rs`, `signing.rs`, `mem.rs`, and `main.rs`; no new critical/high-severity code defect was found. `allow`/`unwrap`/`expect` are limited in production paths (internal-invariant `expect`s) |
| 24 | Main+root secret-material scope | **PASS (with documented limits)** | Short-lived CEK/KEK use `LockedKey`; in identity opening plaintext is `Zeroizing` → `LockedBuffer`; `shared_x/shared_ml/ikm` are `Zeroizing` and unlocked. Long-lived `Identity`/signing keys, Argon2id memory, password `String` copies, and Windows ACL/DPAPI/HSM are out of scope; these are known and documented limits since vB-0.3 |
| 25 | Lab vB-0.5 | **PASS** | Baseline `6a9793c`: `sl128` **0.2.2**; 7 library + 9 integration = **16/16**; Python **9/9**; fmt/clippy exit 0; links **68 md / 230 links / 0 missing**; `decrypt_block_reduced_with_schedule` is correct and `rounds <= ROUNDS` is preserved; the test covers 64 blocks × 10 round values |
| 26 | License | **FAIL — LOW (legal/productization, explicitly documented)** | `README.md:255-258` / `README.tr.md:257-260`: no license has been selected, all rights reserved; there is no `license` field in `Cargo.toml`. This is not a technical bug; a decision should be made before vB-0.6/v1.0 for public distribution, commercial use, and long-term use |

## 2. Findings by severity and evidence

### 2.1 MEDIUM — No release artifact, checksum, provenance, or signature

Evidence: in the GitHub API all 14/14 main-repo releases have `assets=[]`, and Lab releases have no assets either; `git ls-files` found no tracked checksum/provenance/signature/attestation file; `.github/workflows/ci.yml:49-53` uploads only the SBOM; `scripts/check_reproducible.py:52-76` prints the SHA-256 of two local builds and checks their equality, but does not pin the hash in a manifest to be published. The current documentation honestly acknowledges this by saying "no signed release" (`docs/ROADMAP.md:266-268`). However, vB-0.5 is a published beta; for vB-0.6 at least:

- publishing a per-version binary and SHA-256 checksum file as release assets (Windows + Linux, other targets if any);
- tying checksum/provenance to the SBOM and the tag commit SHA;
- adding a signature/attestation with sigstore/cosign or GPG if possible;
- pinning the `check_reproducible.py` hash in the release notes/checksum manifest

is recommended. This is the missing link connecting the artifact users download to the local reproduction check and the SBOM. **It is the most important supply-chain gap that must be closed before release.**

### 2.2 MEDIUM — No SBOM schema validation in CI

`.github/workflows/ci.yml:43-53` order: generate SBOM → `git diff --exit-code` against the committed one → upload the SBOM artifact. There is no schema validation. In this audit the same SBOM was validated with the CycloneDX 1.5 schema and `jsonschema`: **0 errors**; 139 components/140 nodes, 263 edges, 0 dangling, and every component has a license. So the current output is valid, but CI would approve a future invalid SBOM (missing field, wrong type, unknown version) just because it is "the same as the commit". A validation step using `jsonschema` + the official CycloneDX 1.5 schema URI should be added to CI. For CI without network access, the schema file can be pinned in the repo.

### 2.3 LOW–MEDIUM — `--force` output writing is not atomic

`src/main.rs:391-405`:

```text
if out.exists() {
    if !force { return Err(...); }
    fs::remove_file(out)?;
}
tmp.persist(out).map_err(...)?;
```

`cmd_encrypt` (`:496`) and `cmd_decrypt` (`:593`) use the same `commit_temp`. Without `--force`, preserving an existing output is correct; however, with `--force`, the old file is deleted before persist. Especially on Windows, a persist error such as antivirus/file lock/disk-full makes the user lose both the old output and the new output. Suggestion: replace the temp file atomically in the same directory (`persist`/rename; platform-dependent `ReplaceFileW`/appropriate library), or if unsupported, move the old file to a temporary backup and restore it if persist fails. This is a low–medium error-path finding that does not affect the normal flow; `THREAT_MODEL` already tells the user that old content will be lost with `--force`, but the risk here is additional data loss after a failed write.

### 2.4 LOW–MEDIUM — No Windows CI coverage

All four `ci.yml` jobs use `ubuntu-latest`; `fuzz.yml` is also Ubuntu. `README`/release notes say there are **37** tests on Windows and **38** on Unix, and that Windows GNU needs `scripts/build.ps1`; this audit verified locally on Windows. But the Windows-specific `build.ps1` PATH/TEMP logic, `cfg(windows)` file-path/permission behavior, and the 37-test set do not run in CI. If Windows is to remain a claimed supported platform, add a `windows-latest` job or at least a `build.ps1 test --offline --locked` step; if that cannot be added, the support matrix and the manual-verification limit should be stated clearly in README.

### 2.5 LOW — README fuzz CI link points to the wrong workflow

Baseline `README.md:150-153`, after describing the fuzz targets, links to `.github/workflows/ci.yml` as the CI configuration. The fuzz targets are not in `ci.yml`, but in `.github/workflows/fuzz.yml` (only `workflow_dispatch`); `ci.yml` contains only the normal test/audit/deny/reproducible jobs. `README.tr.md:150-154` has the same problem. The link should point to `fuzz.yml`, or to both workflows in the form "CI: ci.yml; fuzz: fuzz.yml". This is a low-severity documentation bug that takes the reader to the wrong maintenance file.

### 2.6 LOW — The "Ongoing" vB-0.5 section and missing target list in ROADMAP

`docs/ROADMAP.md:244-268` (EN `:250-274`) still stands with the heading "Ongoing vB-0.5 Beta — performance, side channel, memory and supply chain" after the vB-0.5 release; item 3 lists the fuzz targets by five names (`inspect, decrypt, public_keys, identity, verify`) and omits `valid_mutations`, added in vB-0.5. If this section does not move the remaining work to the vB-0.6 backlog, at least its heading should be "vB-0.6 plan" and the target list should contain six targets; otherwise the document contradicts the actual project state. (The "five targets" in the vB-0.4 notes is historically correct; the problem here is the ongoing-work list in the current ROADMAP.)

### 2.7 LOW — Supply-chain hardening: actions are not pinned to a commit SHA, and the cargo-fuzz version can drift

`ci.yml`/`fuzz.yml` use third-party actions with tags such as `@v4`, `@v2`, `@v2.0.0`, `@v2.1.5`, and `@stable`; mutable tags are a classic CI supply-chain risk. `fuzz.yml:29` `cargo install cargo-fuzz --locked` does not specify a version; a newly released cargo-fuzz behavior could affect the fuzz smoke. In-repo dependencies are pinned by `Cargo.lock`; pinning commit SHAs and tool versions for CI tools too is recommended. The current `cargo deny`/RustSec policy covers source-code dependencies, not CI actions.

### 2.8 LOW / documented — No license selected

`README.md:255-258` and `README.tr.md:257-260` say "No license has been selected yet / Henüz lisans seçilmedi; all rights reserved". There is no `license` in `Cargo.toml`, and `publish = false`. This is not a security code bug and is stated clearly in the documentation; however, license uncertainty is a legal obstacle for a public repository, the SBOM, and possible corporate use. Before vB-0.6/v1.0, the license choice and a `LICENSE` file, plus adding a license to the SBOM root component, should be considered.

## 3. Code and security review — what is right, what is limited

- `src/lib.rs` and `src/main.rs` have `#![forbid(unsafe_code)]` at the top. I scanned the fingerprint/verification/error paths in `src/container.rs`, `identity.rs`, `signing.rs`, `mem.rs`, and `main.rs`; I found no `unwrap`/`expect`/panic path reachable from user input in production code. The `expect` at `container.rs:711,932` relies only on the internal contract that it is `Some` in signed/v2 mode; the `mem.rs` assert is for a fixed-size bound.
- `verify_signature` validates only the Ed25519 + ML-DSA-65 signature transcript; it provides no AEAD/decryptability/ownership/freshness guarantee. `inspect` only parses the header and does not verify signatures. `decrypt_with_info` verifies the v2 signature during decryption; if `--from` is given, the CLI compares it with the expected `SignerPublic` after AES-GCM/decryption completes and moves the temporary file to permanent output only on success. This behavior is consistent with the documentation.
- The hybrid combiner `derive_kek` (`container.rs:359-392`) binds both shared secrets, the ephemeral X25519 public key, the ML-KEM ciphertext, the recipient's two public keys, and `file_id` into HKDF-SHA-256; it has a `was_contributory` check. I found no new cryptographic weakness; this is not an external cryptographic audit.
- Secret hygiene: `LockedKey`/`LockedBuffer`, `Zeroizing` for `shared_x`/`shared_ml`/`ikm`, short-lived locked buffers for CEK/KEK, and plaintext `Zeroizing` → `LockedBuffer` in identity opening are correct. There is no full guarantee for long-lived `Identity`/signing keys, the Argon2id memory area, OS copies, and copies of password `Zeroizing<String>`; `LockedKey` zeroizes only the usable payload, and alignment padding carries no secret. Windows ACL/DPAPI/TPM/HSM and constant-time behavior are out of scope. These are known and documented limits since vB-0.3/vB-0.5.
- `deny.toml` rejects wildcards and restricts the allowed registry; `cargo deny check` gave only 12 duplicate warnings. Duplicates are not errors, but they grow the dependency tree; the policy rationale/future deduplication should be monitored.

## 4. Tests, QA, and script assessment

- **Bridge tests:** All 37 Windows tests passed; there are 5 ACVP vector tests, 4 CLI, 2 robustness, 9 roundtrip, 3 signing, 1 known_answer, and 1 doc test. The `tests/known_answer.rs` constants are Sable-layer regression vectors (deterministic RNG: unsigned-small, unsigned-boundary, signed-small); official ACVP vectors are separately in `tests/acvp.rs`. The constants are documented as a regression net, not "independent KAT"; this is correct.
- **Robustness:** `tests/robustness.rs` calls `inspect`, `verify_signature`, and `decrypt_with_info` on mutated/random inputs; the 1500 mutation + 600 random + 2000 text loops are documented. This is a deterministic net, not a comprehensive libFuzzer campaign.
- **Fuzz:** `fuzz/Cargo.toml` (baseline) contains six `[[bin]]` targets (`inspect, decrypt, public_keys, identity, verify, valid_mutations`); `cargo metadata --no-deps` lists six targets; `fuzz/Cargo.lock` has sable `0.5.0-beta.1`; `scripts/test_me.py` gives 43 checks PASS. The `valid_mutations` source logic XORs the first `container.len()` bytes onto a valid signed fixture; empty input is safe; it does not use real secrets. Long/coverage-guided fuzz was not run in this audit.
- **Scripts:** `check_reproducible.py` compares two builds in the same checkout (controlled environment; not cross-machine evidence) and supports `--offline`; `generate_sbom.py` uses `cargo metadata --locked`, produces deterministically, and all 139 components have a license field; `test_me.py` has 43 smoke checks, synthetic data/temporary dir, and `--keep`/`--work-dir`/`--timeout`. `test_me.py` is a narrow smoke test; negative controls focus only on exit code/absence of success output, and stderr/JSON error schema/fingerprint length are out of scope; this is now explicitly stated in `docs/TEST_ME.md:36-38` and `.en.md:38-40`.
- **CI:** `ci.yml` includes fmt, clippy, production tests, doc tests, release build, Test Me, SBOM generate+diff+upload, audit-check, deny, and reproducible steps; `fuzz.yml` is a manual workflow_dispatch that runs six targets. Missing: no SBOM schema validation (§2.2), no release binary/checksum artifact (§2.1), no Windows job (§2.4), actions pinned by tag (§2.7).

## 5. Lab vB-0.5 (baseline 6a9793c)

- `sl128` Cargo/lock version **0.2.2**; `decrypt_block_reduced_with_schedule(cipher, &schedule, rounds)` is correctly defined, `decrypt_block_reduced` calls it, and the `rounds <= ROUNDS` assert is preserved. `reduced_decrypt_with_schedule_matches_one_shot` covers 64 random blocks × 10 round values `[0,1,2,3,4,7,8,16,31,32]`; it compares the scheduled/one-shot results with the original plaintext.
- Rust **16/16** (7 library + 9 integration), Python **9/9**, fmt/clippy exit 0, links **68 md / 230 relative links / 0 missing**. README(.en) vB-0.5 (Courage), 16 tests, release-notes link, and crate version are correct; `release-notes/` has 12 files (5 beta × TR/EN + 2 indexes); GitHub has five beta releases vB-0.1–vB-0.5.
- Lab `sl128` is experimental research code, makes no security claim, and is not recommended for production. The independent Lab repository has its own CI (fmt, clippy, test, Python reference, link check); the main Sable code does not depend on Lab. Lab also has no release artifact/checksum/provenance (lower priority for a research repo, but it should be considered in line with the vB-0.6 supply-chain policy).
- **Drift:** During the audit the lead moved Lab `main` to `c2a4558` (the `vB-0.6 Beta (Bloo)` commit); this section is the 6a9793c baseline, and c2a4558's new tests/release notes are outside the scope of this audit.

## 6. Items to close for vB-0.6 and before release (in priority order)

1. **[P0 — supply chain] Release artifact + checksum + provenance + signature:** The releases published in vB-0.5 have no assets at all (§2.1). vB-0.6 should add the release binary (Windows + Linux), a SHA-256 manifest, the SBOM relationship, and a signed attestation if possible; the commit the release tag points to and the artifact hash should be verifiable in one place.
2. **[P1 — CI] SBOM schema validation:** Add validation with the official CycloneDX 1.5 schema to CI; the current SBOM gives 0 errors, but there is no regression gate (§2.2).
3. **[P1 — error path] Non-atomic `--force` output replacement:** `src/main.rs:391-405` deletes the old output before persist; close the data-loss window with platform-appropriate atomic replace/backup-restore (§2.3).
4. **[P1 — QA] A Windows CI job or an explicit platform matrix:** At least `build.ps1 test --offline --locked` should run automatically on Windows; otherwise README should state that Windows tests are local/manual only (§2.4).
5. **[P2 — documentation] The README fuzz CI link and the ROADMAP vB-0.5 "Ongoing" section** should be fixed (§2.5–2.6).
6. **[P2 — supply-chain hardening] Actions should be pinned to commit SHAs, and the cargo-fuzz version to a fixed release** (§2.7); the license choice and `LICENSE`/SBOM root license should be decided before v1.0 (§2.8).

## 7. Remaining risks and limitations

- This report is a **code review + executed local test/build audit**; it is not an independent external security audit. Expert review of the cryptographic design, a long/coverage-guided fuzz campaign, SMT/formal analysis, side-channel measurement, and a different-platform/compiler matrix were not performed.
- `verify_signature` validates only the signature transcript; it does not provide AEAD/decryptability/ownership/freshness, `inspect` does not verify signatures, and `decrypt_with_info` handles the signature together with AEAD/decryption; this is consistent with the documentation. Direct users of the library API bear responsibility for `--from`/pinning and for writing output permanently only after full verification.
- Known and documented limits: long-lived `Identity`/signing keys are not locked; there is no full zeroize guarantee for Argon2id memory/OS copies; `LockedKey` zeroizes only the usable payload; Windows ACL/DPAPI/TPM/HSM and constant-time behavior are out of scope; memory locking is best-effort; password strength is the user's responsibility (CLI minimum 8 characters, default Argon2id 19 MiB/t=2/p=1); there is no backup/recovery/key rotation.
- During vB-0.6 preparation the main worktree and Lab `main` changed (see the header drift note); this report cannot be claimed valid for new changes outside 9d56e53/6a9793c. vB-0.6 changes must be verified separately.
- CI runs were not observed in this environment; local Windows tests and a Linux-target `cargo check` were taken. GitHub API verified the existence of 14 releases and body matches; the asset count was 0. CI action external-service outages/third-party version drift and supply-chain violations are outside this audit.

**Conclusion:** In the vB-0.5 baseline, test/QA and documentation-link integrity are strong: 37/37 Windows tests, 43 Test Me, 16/16 Lab, SBOM generation/schema (local), and reproduction passed; 64/64 language switches and 656 relative links have no missing entries. I found no critical or high-severity cryptographic/production-code defect. For vB-0.6, the priorities to close are **missing release binary/checksum/provenance/signature (MEDIUM)**, **missing CI SBOM schema validation (MEDIUM)**, **non-atomic `--force` writing (LOW–MEDIUM)**, **Windows CI coverage (LOW–MEDIUM)**, followed by README/ROADMAP documentation fixes, CI tool pinning, and license selection. Since vB-0.5 is already released, these findings are not retroactive changes but recorded gaps for vB-0.6 and later.
