# Sable v0.3.0-alpha.1 — Independent Verification Report (v0.3 round)

> [Türkçe](independent-verification-v0.3.md) | **English**

- **Date:** 2026-12-20, 02:37–02:42 (+03:00)
- **Branch / commit:** `main`; `HEAD = 37ff1fe9e02fc081fdf2fb167ab00409e41cfcfd` (`docs: simplify README, add English/Turkish versions and remove process meta`). v0.3 changes are in the uncommitted working tree.
- **Status:** 9 tracked files are modified (`CHANGELOG.md`, `Cargo.lock`, `Cargo.toml`, `README.md`, `README.tr.md`, `SECURITY.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `docs/THREAT_MODEL.md`); new files: `.github/workflows/{ci,fuzz}.yml`, `fuzz/` (Cargo.toml, Cargo.lock, README, 3 targets), `tests/acvp.rs`, `tests/robustness.rs`, `tests/vectors/` (2 JSON + README), `RELEASE_NOTES_v0.3.0-alpha.1.md`. The release notes were created at 02:37:38; the results below refer to the state between 02:39–02:42. `src/` and `scripts/` did not change this round.
- **Method:** Only reading, code/data review, and running tests/lint; also read-only verification of the ACVP source from GitHub. Only this report file was created. Passing tests is not a security proof.

## 1. PASS/FAIL table

| # | Check | Result | Evidence |
|---:|---|---|---|
| 1 | Branch/commit and working-tree determination | PASS | `main`, `37ff1fe`, changes uncommitted |
| 2 | Root tests (31 expected) | **PASS** | `.\scripts\build.ps1 test --offline --quiet`: 7 unit + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **31/31**, exit 0 |
| 3 | Root clippy + fmt | **PASS** | `.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings` exit 0; `cargo fmt --check` exit 0 |
| 4 | Lab tests (14 expected) + clippy + fmt | **PASS** | 7 library + 7 integration = **14/14**; `cargo clippy --offline --all-targets --quiet -- -D warnings` exit 0; `cargo fmt --check` exit 0 |
| 5 | ACVP case counts | **PASS** | ML-KEM-768: 25 keyGen + 25 encapsulation + 10 decapsulation = **60**; ML-DSA-65: 25 keyGen + 15 sigGen + 15 sigVer = **55**; total **115** |
| 6 | ACVP source and filters | **PASS** | GitHub commit and raw files verified; local SHA-256 hashes match the README; selected groups are exactly equal to upstream groups (§2) |
| 7 | Meaningfulness of ACVP tests | **PASS** (one coverage gap) | Assertions compare real outputs/accept–reject results; ML-DSA keyGen does not compare the vector's `sk` (§2.3) |
| 8 | Meaningfulness of `tests/robustness.rs` | **PASS** | A panic would fail the test harness; 1500 mutations + 600 random inputs + 2000 malformed text strings; errors are swallowed, but panics are not (§3) |
| 9 | Source review of fuzz targets | PASS (static) | The 3 targets' API usage and `#![no_main]`/`fuzz_target!` structure look correct; they were not compiled or run in this environment (§4) |
| 10 | Currency of `fuzz/Cargo.lock` | **FAIL (low)** | The lockfile has `sable 0.2.0-alpha.1`; root `Cargo.toml` has 0.3.0-alpha.1. `cargo metadata --manifest-path fuzz/Cargo.toml --offline --locked` exit 101 (§4.1) |
| 11 | CI workflows and audit permission | PASS (minor hardening note) | YAML is valid; the `rustsec/audit-check@v2.0.0` README requests `checks: write`, which the workflow has; `checks: write` is granted to the whole workflow (§4.2) |
| 12 | Cargo.lock changes | **PASS** | `ml-kem 0.2.3` is the same version, only the `deterministic` feature is enabled; `serde_json 1.0.157` is a dev-dependency, plus new `itoa`, `memchr`, `zmij`; no other crypto package was added (§5) |
| 13 | Version and documentation consistency | PASS (two minor omissions) | `Cargo.toml` 0.3.0-alpha.1; README/README.tr/SECURITY/ARCHITECTURE/ROADMAP/THREAT_MODEL/CHANGELOG/RELEASE_NOTES describe v0.3; the READMEs do not list the v0.3 notes, and ROADMAP is still 🚧 (§6) |
| 14 | Relative links | **PASS** | After this report is added, 30 Markdown files, **136 relative links, 0 missing** (§6) |

**Overall:** The tests, ACVP case counts, vector sources/filters, and CI definitions are largely correct and meaningful. I found no critical or medium-high-severity code/vector bug. The remaining findings are low severity: the stale `fuzz/Cargo.lock`, the unused `sk` field in ACVP keyGen, workflow permissions broader than necessary, and two minor documentation omissions.

## 2. ACVP vectors: source, filters, and tests

### 2.1 Source verification

`tests/vectors/README.md:5-13` gives the source as `usnistgov/ACVP-Server`, commit `c719d09ba78c58c8a2083f0967c23fafb2e088bc`, as five `internalProjection.json` files under `gen-val/json-files/`. Independent check:

- This commit SHA exists in the GitHub API: `c719d09ba78c58c8a2083f0967c23fafb2e088bc`, message `RELEASE/v1.1.0.44` (commit date in the API is 2026-12-01).
- The five upstream files were downloaded from the same commit via `raw.githubusercontent.com` (read-only, in memory). The SHA-256 hashes of the local files are identical to the values in the README:
  - `ml_kem_768_acvp.json` (518.514 B): `eaaf65503cb9f3cadb2b860072cc263dd1eb81a895c22c590ae57b2b746bdefa`
  - `ml_dsa_65_acvp.json` (1.114.139 B): `dac4e08bf3b7762b2bd2abbf33e756bf7d96d52fa1b791f22a60e826ce8d0a59`
- SHA-256 hashes of the upstream source files (for information): `ML-KEM-keyGen-FIPS203/internalProjection.json` `1708c2d5…a56d713`; `ML-KEM-encapDecap-FIPS203/internalProjection.json` `42d4cf08…e75f055`; `ML-DSA-keyGen-FIPS204/internalProjection.json` `d4f2771f…b8ac9c8c`; `ML-DSA-sigGen-FIPS204/internalProjection.json` `ba88872c…6b0d3b6`; `ML-DSA-sigVer-FIPS204/internalProjection.json` `4854f792…5fe9173a`.

### 2.2 Filter verification

At the top level, the local JSONs carry `source`, `commit`, `retrieved`, `note`, and `sections` instead of the original fields; the `testGroups` records were taken from upstream **exactly**, with the following selections. Python dict equality gave `local_group == upstream_group` for all five groups:

- ML-KEM `keyGen`: upstream tgId 2, `parameterSet=ML-KEM-768`, 25 tests (only 768 of the upstream 512/768/1024 groups).
- ML-KEM `encapDecap`: tgId 2 (`encapsulation`, 25 tests) and tgId 5 (`decapsulation`, 10 tests) — belonging to 768; the `decapsulationKeyCheck`/`encapsulationKeyCheck` groups are excluded.
- ML-DSA `keyGen`: tgId 2, `ML-DSA-65`, 25 tests.
- ML-DSA `sigGen`: tgId 3, `ML-DSA-65`, `signatureInterface=external`, `preHash=pure`, `deterministic=true`, 15 tests. Pre-hash, internal-interface, randomized, and other parameter sets are excluded.
- ML-DSA `sigVer`: tgId 3, `ML-DSA-65`, `external`, `pure`, 15 tests. The same upstream group has 3 `testPassed=true` and 12 `false`: 3 valid; the malformed-signature reasons are `modified signature - hint/commitment/z` (3 each) and `modified message` (3). The KEM decap group has 5 valid + 5 `modified ciphertext`.

So the README statement "only the relevant parameter sets; original testGroups records otherwise unchanged" is correct; the filters select the intended sets exactly. The vectors genuinely come from the official ACVP-Server commit; the 115 cases counted by the tests match the test counts in the JSON.

### 2.3 What does `tests/acvp.rs` check?

All five tests contain real assertions and passed (total 0.32 s):

1. `ml_kem_768_keygen_matches_nist_acvp` (`acvp.rs:42-70`): for each vector, compares the `dk` and `ek` bytes produced from `d,z` with `MlKem768::generate_deterministic` against the expected values; 25 cases are counted. Meaningful.
2. `ml_kem_768_encapsulation_and_decapsulation_match_nist_acvp` (`:72-132`): for encapsulation, runs deterministic `encapsulate_deterministic` with the vector's `ek` and `m` and compares ciphertext `c` and shared secret `k` (25). For decapsulation, calls `decapsulate` with the vector's `dk` and `c` and compares `k` (10; 5 valid + 5 malformed ciphertexts). If `decapsulate` returned `Err` for malformed ciphertexts, `.unwrap()` would fail the test; a wrong implicit-rejection secret would also fail the `k` comparison. So implicit rejection is genuinely tested. Minor note: the `testPassed` field is not separately asserted in this test; verification relies on the expected `k` equality.
3. `ml_dsa_65_keygen_matches_nist_acvp` (`:134-163`): compares the encoding of the verification key produced from the vector's `seed` with `SigningKey::<MlDsa65>::from_seed` against `pk`; 25 cases. **Coverage note:** the vectors also contain an `sk` field (the test keys include `sk`), but this test compares `signing_key.to_bytes()` with the input `seed`, not with the vector's `sk` (`:153-158`). So `pk` is checked correctly; equality of the expanded secret key with the ACVP expected encoding is not checked in this test.
4. `ml_dsa_65_siggen_matches_nist_acvp` (`:165-210`): takes only `external/pure/deterministic=true` groups; constructs `ExpandedSigningKey::from_expanded` from the vector's expanded `sk` (for testing, deprecated allow); verifies `pk`; compares the signature from `sign_deterministic(message, context)` with the vector's `signature` and also verifies it with `verify_with_context`. 15 cases. Meaningful, and covers the context as well.
5. `ml_dsa_65_sigver_matches_nist_acvp` (`:212-247`): computes `actually_valid` from the vector's `pk`, `signature`, `message`, and `context` and compares it with `testPassed`; 15 cases, 3 of them valid. A meaningful accept/reject test.

**Assessment:** The ACVP tests are real and meaningful; however, they directly test the `ml-kem 0.2.3` and `ml-dsa 0.1.3` dependencies, not Sable's own container/signature combiner. RELEASE_NOTES `:31-34` and README correctly limit this to "implementation verification; not full ACVP/FIPS certification". The tests are not Sable's own deterministic KAT.

## 3. `tests/robustness.rs`

There are two tests: `random_and_mutated_inputs_never_panic` and `malformed_public_key_text_never_panics`. The first generates a valid v2 container with `Identity::generate()` + `encrypt_signed`; it applies `mutate` 1500 times with a deterministic SplitMix64 (`Rng`, fixed seed): bit flips, truncation, insertion, deletion, slice copying, changing 4 bytes, and emptying (`:39-80`). Each mutation is passed to `inspect` and `decrypt_with_info` (`:95-104`). Then 600 random inputs of 0–599 bytes are passed to the same functions (`:106-111`). The second test passes 2000 random strings to `RecipientPublic::decode_text` and `SignerPublic::decode_text`, as well as random bytes of specific lengths to `from_bytes`/`decode_text` (`:114-135`). Total time 8.25 s.

The tests do not use `catch_unwind`; however, if a function panics, the Rust test harness marks the test as failed, so panics really are caught. Swallowing errors (`Result::Err`) is consistent with the intended "no panic" criterion. The tests are a deterministic and fast regression safety net; they are not coverage-guided, and much of the input space may result in early `Format`/`Authentication` returns. They are not a substitute for the `fuzz/` targets; the documentation says so too. Minor code note: `input.clear()` under the comment "Ensure the input itself remains untouched" at `:102-103` is not an assertion; it only clears the local buffer (not a functional bug).

## 4. Fuzz targets and CI workflows

### 4.1 Targets and `fuzz/Cargo.lock`

All three targets are structurally correct: `inspect` calls `sable::inspect` with `&mut cursor`; `decrypt` generates an identity once with `OnceLock<Identity>` and calls `decrypt_with_info` over `std::io::sink()`; `public_keys` calls `from_bytes` for `RecipientPublic`/`SignerPublic` and, if the input is UTF-8, `decode_text`. `fuzz/Cargo.toml` defines the targets as `[[bin]]`, with `libfuzzer-sys = "=0.4.7"` and `sable = { path = ".." }`. `fuzz/.gitignore` excludes corpus/artifacts/coverage/target. **The fuzz targets were not compiled/run in this environment** (known Windows GNU + libfuzzer-sys linking limitation; nightly/cargo-fuzz was not run this round either); only static review was done. `fuzz/Cargo.lock` contains `libfuzzer-sys 0.4.7` and `sable-fuzz` records.

**Finding (low): `fuzz/Cargo.lock` is stale.** The `sable` package in `fuzz/Cargo.lock` still says `version = "0.2.0-alpha.1"`; root `Cargo.toml` is `0.3.0-alpha.1`. `cargo metadata --manifest-path fuzz/Cargo.toml --offline --locked` and `cargo tree --manifest-path fuzz/Cargo.toml --offline --locked` both exited 101, saying "cannot update the lock file ... because --locked was passed". A normal `cargo +nightly fuzz run` (not locked) can update the lockfile in CI when the network is available; however, `--locked`/offline use or an expectation of a clean tree breaks. Before release, `fuzz/Cargo.lock` should be regenerated with the root version and committed. (Root `Cargo.lock` is not affected by this issue.)

### 4.2 Workflows

- The `.github/workflows/ci.yml` YAML is valid (parsed with PyYAML 6.0.5). On Ubuntu it installs stable Rust + rustfmt/clippy; the steps are fmt, clippy `-D warnings`, `cargo test --all-targets`, `cargo test --doc`, lab fmt/clippy/tests, and `cargo build --release`. `cargo test --all-targets` also covers the ACVP and robustness tests; the doc test is run separately. The `rustsec/audit-check@v2.0.0` README (v2.0.0 tag) lists the granular permissions `checks: write` (to create a check) and `issues: write` (for issues only on scheduled runs); at workflow top level there is `contents: read` + `checks: write`, and the token is supplied as `secrets.GITHUB_TOKEN`. This is sufficient to create a check; on fork PRs the GitHub token cannot write checks, and the action README says it falls back to stdout. The actual GitHub result of this first CI run was not observed here.
- **Hardening note (low):** The `checks: write` permission is granted to the entire workflow (including the test job); for least privilege it should be moved to only the `audit` job. Also, `rustsec/audit-check@v2.0.0` is pinned to a tag (not a SHA); SHA pinning could be considered for the supply chain.
- The `.github/workflows/fuzz.yml` YAML is valid; it is manual via `workflow_dispatch`, with `contents: read`, nightly on Ubuntu + `cargo install cargo-fuzz --locked`, then `cargo +nightly fuzz run "$target" -- -max_total_time=... -max_len=1048576 -rss_limit_mb=4096` for the three targets. The argument formats look compatible with libFuzzer/cargo-fuzz; the path is the `fuzz` crate in the root repository. Linking is expected to work on Ubuntu, but **the workflow was not run in this environment**; the first run was not verified. Fuzz smoke is not an automatic push/PR trigger, only manual.

## 5. Cargo.lock changes and offline build

`Cargo.toml`: version 0.3.0-alpha.1; `ml-kem = { version = "0.2.3", features = ["zeroize", "deterministic"] }`; `[dev-dependencies] serde_json = "1.0"`. `cargo tree --offline -e features -i ml-kem` shows `deterministic`, `zeroize`, `std`, and `default` among the enabled features; the package version has not changed. The `Cargo.lock` diff consists only of: the `sable` version, adding `serde_json` to `sable`'s dependency list, and new records for `serde_json 1.0.157` + `itoa 1.0.19` + `memchr 2.8.4` + `zmij 1.0.23`. These are the expected additions for JSON parsing in tests; there is no new cryptographic dependency. `cargo test --offline --quiet` exited 0 with all root tests; the offline tests pass. The fuzz lockfile exception is in §4.1.

## 6. Documentation consistency and links

- Version: `Cargo.toml` and `Cargo.lock` are 0.3.0-alpha.1; `RELEASE_NOTES_v0.3.0-alpha.1.md`, the top section of `CHANGELOG.md`, `README.md`, `README.tr.md`, `SECURITY.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, and `docs/THREAT_MODEL.md` all mention v0.3.
- Test counts: README/README.tr say "31 production tests"; CHANGELOG `:38-39`, ARCHITECTURE `:201-202`, and RELEASE_NOTES `:85` give the correct distribution (7+5+4+2+9+3+1). The lab figure of 14 tests is correct. `tests/acvp.rs` has 5 tests and `tests/robustness.rs` has 2.
- ACVP claims: RELEASE_NOTES `:12-34` explicitly says the tests check only the `ml-kem`/`ml-dsa` dependencies and are not FIPS 140-3/ACVP certification. README `:100-108` preserves the distinction between "official NIST ACVP vector tests" and "not a security proof or a FIPS certification". `SECURITY.md` says there is no "official full ACVP validation, comprehensive fuzzing campaign, or side-channel measurement"; consistent.
- Minor omission (low): the Documents section of `README.md:117` and `README.tr.md:118` lists only the `RELEASE_NOTES_v0.2.0-alpha.1.md` link; the existing `RELEASE_NOTES_v0.3.0-alpha.1.md` is not in the list (the file exists and the links are intact). `docs/ROADMAP.md:12` still shows the v0.3.0-alpha.1 row as 🚧; if the release notes/CHANGELOG present it as released, it should be made ✅ at release time or clarified as "pre-release".

**Link scan:** Before this report was created there were 29 Markdown files and 136 relative links; the only missing one was the link in `RELEASE_NOTES_v0.3.0-alpha.1.md` to this report (`lab/docs/research/independent-verification-v0.3.md`). Final scan after the report was created: **30 Markdown files, 136 relative links, 0 missing**. Code blocks/inline code were excluded; HTTP(S) links were not counted. All links resolve, including the new `fuzz/README.md`, `tests/vectors/README.md`, `RELEASE_NOTES_v0.3.0-alpha.1.md`, workflow, and `README.tr.md` links.

## 7. Remaining risks and recommendations

- **Low — fuzz lockfile:** Regenerate `fuzz/Cargo.lock` with root 0.3.0-alpha.1 and commit it; otherwise `--locked` fuzz/package commands are broken and CI may modify the lockfile.
- **Low — ACVP keyGen coverage:** `tests/acvp.rs:147-158` does not compare the vector's `sk` field in ML-DSA keyGen; it has only the `pk` and seed round-trip checks. If possible, the `sk` encoding should also be compared with the expected value (or a note should be added to the documentation that this is intentionally out of scope).
- **Low — CI permissions:** `checks: write` should be given only to the `audit` job; `rustsec/audit-check` should be pinned to a SHA. The first Ubuntu run of the fuzz smoke workflow could not be verified in this environment; it should be run once via `workflow_dispatch` and the result checked.
- **Low — documentation:** Add the v0.3 release notes to the READMEs' Documents list; align the v0.3 status in ROADMAP with the release status.
- **Test coverage:** `tests/robustness.rs` is a deterministic regression net, not a fuzz campaign. The fuzz targets were only read this round; compilation/linking/execution could not be independently verified (known Windows GNU/libFuzzer limitation). The ACVP tests validate upstream primitives; coverage for Sable's own protocol/signature transcript relies on the roundtrip/signing tests in previous versions.
- **Unchanged risks:** v0.3 introduces no new user features; the alpha risks from previous reports still apply (no independent audit, optional signature, no PKI/revocation/freshness, partial output at the library level, no side-channel/fuzzing campaign, SL-128 experimental). Passing ACVP vectors is not a security proof or a FIPS certificate.

**Conclusion:** The requested test/lint/KAT/link checks succeeded; the official source, filters, and case counts of the ACVP vectors were independently verified. The remaining issues found are the low-severity items above; apart from these, no new critical code or security bug was found.

---

## Addendum — verification of fixes (2026-12-20, 02:40–02:41 +03:00)

**Status:** Branch `main`, `HEAD = 37ff1fe`; no new commit, the fixes are in the uncommitted working tree. Only this report file was changed.

| Previous low finding | Verification of the fix | Result |
|---|---|---|
| §4.1 `fuzz/Cargo.lock` is stale | The `sable` entry in the lockfile is now `version = "0.3.0-alpha.1"`. `fuzz/Cargo.toml:11` says `libfuzzer-sys = "0.4"`; the lockfile and `cargo tree --offline --locked` resolve to `libfuzzer-sys v0.4.7`. `cargo metadata --manifest-path fuzz/Cargo.toml --offline --locked` **exit 0**; `cargo tree --manifest-path fuzz/Cargo.toml --offline --locked --depth 1` also exits 0 and shows `sable-fuzz → libfuzzer-sys 0.4.7, sable 0.3.0-alpha.1`. | **PASS** |
| §2.3 ML-DSA keyGen `sk` field | `tests/acvp.rs:159-166`: under `#[allow(deprecated)]`, the expanded secret key produced by `signing_key.expanded_key().to_expanded()` is compared with the vector's `sk` field using `assert_eq!`; the `pk` and seed round-trip checks also remain. ACVP tests 5/5 passed. | **PASS** |
| §4.2 Scope of `checks: write` | `.github/workflows/ci.yml`: at workflow level there is only `contents: read`; the `audit` job additionally has `checks: write`; the `test` job no longer receives write permission. YAML is valid. | **PASS** |
| §6 README v0.3 release-note link | `README.md:117` and `README.tr.md:118` now also include the `RELEASE_NOTES_v0.3.0-alpha.1.md` link (the v0.2 link is preserved). | **PASS** |
| §6 ROADMAP status | `docs/ROADMAP.md:12`: the `v0.3.0-alpha.1` row is now ✅. | **PASS** |
| §3 robustness comment/`input.clear()` | `tests/robustness.rs:95-101`: the misleading comment and `input.clear()` have been removed; `let input = mutate(...)` and direct `inspect`/`decrypt_with_info` calls remain. | **PASS** |

**Checks rerun:** Root `.\scripts\build.ps1 test --offline --quiet` → 7 unit + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **31/31**, exit 0; `.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings` exit 0; `cargo fmt --check` exit 0. Lab `cargo test --offline --quiet` → 7 + 7 = **14/14**, exit 0; lab clippy `-D warnings` exit 0; lab `cargo fmt --check` exit 0. Link scan: 30 Markdown files, **138 relative links, 0 missing** (up from 136 to 138 with the two release-note links added to the READMEs).

**Remaining state:** All low-severity findings in the report have been closed; no new issue was found. The unchanged verification limitation: GitHub Actions workflows (CI and especially the manual fuzz smoke) were not run in this environment; the fuzz targets were only statically reviewed, and the local Windows-GNU libFuzzer linking limitation is explicitly stated in the documentation. `rustsec/audit-check@v2.0.0` is still pinned to a tag (not a SHA); this is an optional supply-chain hardening note, not a functional bug. The general alpha risks in the main report and the assessment that "passing ACVP/tests is not a security proof" remain fully valid.

---

## Addendum — RUSTSEC-2026-0620 (2026-12-20, 02:52 +03:00)

**Status:** `main`, `HEAD = dc139cd225152beda3d81251aeeafec1dcc1c1ea` (`fix(deps): upgrade dalek crates for RUSTSEC-2026-0620`). The working tree was clean at the start of this review; only this report file was changed.

**Dependency fix.** `Cargo.toml:21,30`: `ed25519-dalek 3.0.0`, `x25519-dalek 3.0.0`. There is a single `curve25519-dalek` record in `Cargo.lock`: **5.1.0** (checksum `94c1aa5a…fff516f`). `cargo tree --offline -i curve25519-dalek` shows only `curve25519-dalek v5.1.0`; its users are `ed25519-dalek v3.0.0` and `x25519-dalek v3.0.0` (both from `sable v0.3.0-alpha.1`). No 4.x/5.0 version remains in the tree. I checked the RustSec advisory (`RUSTSEC-2026-0620`, 2026-11-29) from its source: an AVX-512 backend scalar-multiplication bug; affected range 1.1.0–5.0.0, `patched = [">= 5.1.0"]`; X25519 x-only multiplication is unaffected, Ed25519 can be affected. The upgrade lands on the patched version.

**RNG/API compatibility.** `src/container.rs:397-400` (`wrap_cek_for_recipient`) and `src/identity.rs:254-257` (`generate_with_rng`), as well as `:277-280` (`generate_encryption_only_with_rng`), now use `rng.fill_bytes(&mut [u8;32]); StaticSecret::from(bytes); bytes.zeroize()`. `StaticSecret::random_from_rng` in the `x25519-dalek 3.0.0` source likewise fills 32 bytes and constructs `StaticSecret(bytes)` (clamping occurs later in DH multiplication); therefore RNG consumption and key meaning are equivalent. The `zeroize` feature is enabled, and `StaticSecret` is zeroized on drop. The wire format, KATs, and cryptographic outputs are unchanged; all tests passed.

**Documentation.** `CHANGELOG.md`, `RELEASE_NOTES_v0.3.0-alpha.1.md`, the READMEs (English/Turkish), `docs/ARCHITECTURE.md`, and `docs/THREAT_MODEL.md` correctly reflect the new versions (ed25519-dalek 3.0.0, x25519-dalek 3.0.0, curve25519-dalek 5.1.0) and the advisory.

**Rerun:** `.\scripts\build.ps1 test --offline --quiet` → 7 unit + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **31/31**, exit 0; `.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings` exit 0; `cargo fmt --check` exit 0. Link scan: 30 Markdown files, 138 relative links, 0 missing. Lab code did not change in this commit; the 14/14 result in the previous addendum remains valid. The successful GitHub CI (test + audit) and 10 s/target fuzz smoke results come from the main agent's report; they were not rerun in this environment (no long fuzzing was run).

**Conclusion:** The upgrade for RUSTSEC-2026-0620 resulted in the single targeted `curve25519-dalek 5.1.0` version; the RNG adaptation is equivalent to the old behavior and the tests are clean. There is no new finding related to this change; the general alpha risks and the verification limits in the earlier addenda remain valid.
