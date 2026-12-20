# Sable vB-0.2 Beta (Rigby) — Independent Verification Report

> [Türkçe](independent-verification-vB-0.2.md) | **English**

- **Date:** 2026-12-20, 18:36–18:43 (+03:00)
- **Main repository:** `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = 616b4d26063f171178d27685a176edcf64c52bae` (`release: Sable vB-0.1 Beta (Mordecai) - in-place AEAD optimization and independent Sable Lab`). vB-0.2 changes are in the uncommitted working tree.
- **Lab repository:** `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = 7e333ac67948f631e16c568c2e11124abd162009` (`vB-0.2 Beta (Rigby) - SL-128 block throughput example and beta notes`); the working tree is clean, and it is public and pushed on GitHub.
- **Out of scope:** Only this new report file was created; no other file, including in the Lab repository, was changed. Long fuzz/SMT runs were not performed.

## 1. PASS/FAIL table

| # | Check | Result | Evidence |
|---:|---|---|---|
| 1 | Main repository initial state | PASS | `main`, `616b4d2`; vB-0.2 changes uncommitted |
| 2 | Root tests (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 11 unit + 5 ACVP + 4 CLI + 1 deterministic KAT + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **36/36**, exit 0 |
| 3 | Clippy + fmt | **PASS** | `-DenyWarnings` clippy exit 0; `cargo fmt --check` exit 0 |
| 4 | Build for the Linux target | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 5 | `cargo deny check` | **PASS** | cargo-deny 0.22.3: `advisories ok, bans ok, licenses ok, sources ok`; only 12 duplicate warnings |
| 6 | KAT RNG determinism | **PASS** | `tests/known_answer.rs:26-66`: standard SplitMix64, fixed seeds, `next_u64`/`next_u32`/`fill_bytes` reproducible; `CryptoRng` is only a test fixture. The test was run twice in debug + once in release: each time 1 passed, exit 0 |
| 7 | Are the golden SHA-256s binding? | **PASS** | `check_kat` (`:72-75`) does `assert_eq!(digest, expected, ...)`; it is called at `:96,120,138` for three fixed digests — an assertion, not a print. The constants are the same as in the release notes |
| 8 | Is the deterministic chain really used? | **PASS** | `:79-90`: `Identity::generate_with_rng(IDENTITY_SEED)` + `encrypt_with_rng(ENCRYPT_SEED)`; `:105-120` boundary input `ENCRYPT_SEED ^ 1`; `:128-138` `encrypt_signed_with_rng(SIGN_SEED)`; all randomness comes from the supplied RNG (otherwise the golden would not match) |
| 9 | Additional checks | **PASS** | unsigned small: `inspect` version=1, 1 recipient, recipient_id match + `decrypt` roundtrip; boundary: `inspect` version=1 + roundtrip; signed: `inspect` version=2 + `verify_signature` signer_public match + roundtrip |
| 10 | KAT sizes and digests | **PASS** (there is a documentation-label error) | The three SHA-256 constants are correct; actual container sizes 1,297 / 66,814 / 6,662 B (calculation in §2.2). However, the release notes say "small (32 bytes)"; the actual small plaintext is 41 bytes (§6.2) |
| 11 | ACVP and security warning | **PASS** | `tests/acvp.rs` unchanged, 115 cases; the release notes `:29-30` explicitly say the KATs do not replace ACVP, and `:77` says they are not a security proof |
| 12 | Are there no new dependencies? | **PASS** | The Cargo.toml/Cargo.lock/fuzz lock diff is version only; `sha2`, `hex`, `rand` already exist; `tests/known_answer.rs` uses only existing crates |
| 13 | Test count / documentation currency | **PASS** (except the KAT label) | **1 test** in tests/known_answer.rs; Windows 36, Unix 37, 11 unit; README(.tr):144, ARCHITECTURE(.en):206/215, ROADMAP(.en):185/190, CHANGELOG(.en):20, RELEASE_NOTES(.en):56/57 all say 36/37 + 1 deterministic KAT |
| 14 | Lab repository version/public/push | **PASS** | Lab `main` `7e333ac…`, remote `main` the same; repo `private=false`; local working tree clean; README(.en) `Sable Lab vB-0.2 Beta (Rigby)`, vB-0.2 release-notes links |
| 15 | Lab throughput example | **PASS** | `cargo run --release --offline --example throughput -- 100000` twice, exit 0: encrypt 12.70 / 12.64 MiB/s, decrypt 12.65 / 12.56 MiB/s (100,000 blocks). `encrypt_block`/`decrypt_block` call `expand_key(key)` on every call; the "including key-schedule expansion" claim is correct (§4) |
| 16 | Lab test/ci/link | **PASS** | Lab `sl128`: fmt/clippy exit 0; tests 7+7=**14/14**; Python reference **9/9**; `check_links.py` **60 md / 168 relative links / 0 missing**. The Lab CI workflow includes fmt/clippy/test/Python/links |
| 17 | Lab tag/release limitation | **LIMIT** | GitHub Lab `tags` and `releases` contain only `vB-0.1-beta`; `vB-0.2-beta` does not exist yet (it will be created at the release step) |
| 18 | Version/lock/metadata | **PASS** | Cargo.toml, root Cargo.lock, fuzz/Cargo.lock → `0.2.0-beta.1`; root+fuzz metadata with `--offline --locked` exit 0; Cargo.lock differences are version only |
| 19 | SBOM | **PASS** | CycloneDX 1.5, root `pkg:cargo/sable@0.2.0-beta.1`, **139 components / 140 nodes**, 263 edges, 0 dangling, 140/140 reachable, 139/139 licenses; schema **0 errors**; deterministic (§5.2) |
| 20 | Reproduction | **PASS** | `python scripts/check_reproducible.py --offline` exits 0 in the default environment; both builds `9bcc479a9d862958dd522f2fe9bcbbd1ccdf6e5bd190644d00ee7545f45b6d56`, **1,370,624 bytes** |
| 21 | Naming and documentation consistency | **PASS** | **Rigby** (*Regular Show*) is a real/popular Cartoon Network character; README(.tr) status/links/Release names, CHANGELOG `[vB-0.2 Beta] (Rigby)`, ROADMAP status + Completed + Ongoing, current versions in SECURITY/ARCHITECTURE/THREAT_MODEL, and RELEASE_NOTES vB-0.2 TR/EN H1s are consistent; the v0.1–v0.9 and vB-0.1 names are preserved |
| 22 | GitHub releases (main) | **PASS** | The API has 10 releases: v0.1.0-alpha.1…v0.9.0-alpha.1 + `vB-0.1-beta`; the titles are `Sable vX (Character) — ALPHA (unaudited)` and `Sable vB-0.1 Beta (Mordecai) — BETA (unaudited)`; the bodies match the current local TR notes exactly; Lab links are sable-lab HTTPS. The vB-0.2 release does not exist yet |
| 23 | Main `.md` links (before report) | **PASS** | 42 `.md` = 21 complete pairs, 42/42 switches correct, **390 relative links**, 4 missing, only the TR+EN vB-0.2 report links |
| 24 | Links after this report is added | **FAIL (low–medium, pre-release)** | 43 `.md`, 21 complete pairs + 1 unpaired TR report; 390 relative links, the remaining 2 missing: `RELEASE_NOTES_vB-0.2-beta.en.md:65,104` → `docs/research/independent-verification-vB-0.2.en.md` |

**Overall:** The deterministic KAT is genuinely deterministic, and the golden digests are bound by hard assertions in the test; the tests, SBOM, version, and Lab throughput are correct. The only concrete documentation error is the "small (32 bytes)" label in the release notes (actual 41 bytes); the EN vB-0.2 report does not exist yet. I found no critical or medium-high-severity code/cryptographic defect.

## 2. Deterministic KAT review

### 2.1 RNG and determinism

`tests/known_answer.rs:15-17` defines three fixed seeds: `IDENTITY_SEED = 0x0123_4567_89AB_CDEF`, `ENCRYPT_SEED = 0x0F1E_2D3C_4B5A_6978`, `SIGN_SEED = 0xA5A5_5A5A_1234_5678`. `SplitMix64` (`:26-66`): `state = state.wrapping_add(0x9E37_79B9_7F4A_7C15)`, followed by the standard two multiply/xor-shift mixes; `next_u32` returns the lower 32 bits of `next_u64`, and `fill_bytes` fills 8-byte chunks with `to_le_bytes()` (`chunk.copy_from_slice(&bytes[..chunk.len()])`), while `try_fill_bytes` does the same and returns `Ok(())`. The algorithm is reproducible and platform-independent (little-endian is explicit); the `CryptoRng` marker is used only in the test for this deterministic fixture and does not leak into the library. Using the lower half in `next_u32` does not violate the `RngCore` contract.

The test `:79-138`: generates the identity with `Identity::generate_with_rng(&mut id_rng)`, unsigned containers with `encrypt_with_rng(..., &mut enc_rng)` (for boundary `ENCRYPT_SEED ^ 0x1`), and the signed small container with `encrypt_signed_with_rng(..., signer, &mut sign_rng)`. All fixed seeds are supplied separately; the file ID, nonce, CEK, and KEM/signature randomness come from the supplied RNG (otherwise the same SHA-256s would not result). The test was run twice in debug and once in release; all three showed `running 1 test` → `1 passed`, exit 0. There are no new dependencies: only `rand`, `sha2`, `hex` (existing).

### 2.2 Golden digests and sizes

`UNSIGNED_SMALL_SHA256`, `UNSIGNED_BOUNDARY_SHA256`, `SIGNED_SMALL_SHA256` (`:19-24`), respectively:

- `1a2354eb35b1bf0ed586a4906ebfcd8d76da8e993fb7cb4f6b73d8cb4c9b3159` — unsigned small, container **1,297 B**
- `55a86069390223fa1382e76450eeb32981882e87fe0b97e1c118c6b2c2ce64b6` — unsigned 64 KiB+1 boundary, container **66,814 B**
- `efbe30716b4ec224906d716a96836210c8ab91baa128b7fbdb918e3933be80b9` — signed small, container **6,662 B**

`check_kat` (`:72-75`) compares the digest from `digest_hex(bytes)` (SHA-256, `hex::encode`) with the expected constant using `assert_eq!`; on failure, it panics with `"{label}: deterministic container changed"`. The three calls are at `:96,120,138`. So the test does not just print; the pinned digest is binding. Additional `inspect`/`decrypt`/`verify_signature` checks (§1 row 9) are present.

**Size calculation:** the `small` string at `tests/known_answer.rs:85` is `b"sable-vB-0.2 deterministic container KAT\n"` and is **41 bytes** (not 32). Header = 39 + 1×1196 = 1235; unsigned small: 1235 + 5 + (41+16) = **1297**; signed: 1297 + 5365 = **6662**; boundary (65537 bytes = 65536 chunk + 1): 1235 + (5+65536+16) + (5+1+16) = **66814**. The release-notes container sizes (1,297 / 66,814 / 6,662 B) are correct and consistent with this calculation; only the `(32 bytes)` phrase is wrong and should be **`(41 bytes)`** (two lines each in the TR and EN tables).

### 2.3 Scope and warnings

The KATs are deterministic regression vectors for Sable's container/frame/AEAD/identity-signature path; the 115 ML-KEM-768/ML-DSA-65 vectors in `tests/acvp.rs` remain separate. Release notes `:29-30` say "does not replace the ACVP tests", and `:77-78` say "not a security proof or official ACVP certification"; README/ARCHITECTURE also describe them as deterministic regression tests. The KAT test is limited to three fixed cases and does not cover all possible lengths (this task runs alongside the existing roundtrip/robustness tests). The deterministic failure message clearly reports a container change; it has good regression value.

## 3. Tests

`build.ps1 test --offline --locked --quiet`: 11 unit, 5 ACVP, 4 CLI, **1 known_answer**, 2 robustness, 9 roundtrip, 3 signing, 1 doc → **36/36** Windows, exit 0. Clippy `-DenyWarnings` and fmt exit 0. Linux target `cargo check --all-targets` exit 0. `tests/known_answer.rs` contains one test; the new test changes Windows from 35→36 and Unix from 36→37 (including the Unix-specific permission test). README(.tr):144, ARCHITECTURE(.en):206/215, ROADMAP(.en):185/190, CHANGELOG(.en):20, and RELEASE_NOTES vB-0.2 `:56` are consistent with these 36/37 and 11 unit counts; 115 ACVP and Lab 14/14 are also preserved. The test also passed with `--release`; because it runs against the same constants, there is no debug/release difference.

## 4. Sable Lab vB-0.2

Lab repository: `main` HEAD **`7e333ac67948f631e16c568c2e11124abd162009`** ("vB-0.2 Beta (Rigby) - SL-128 block throughput example and beta notes"); local working tree clean; GitHub API `private=false`, remote `main` SHA is the same as this HEAD. README(.en) `Sable Lab vB-0.2 Beta (Rigby) — independent research repository`, links to vB-0.2 release notes; main repo link `https://github.com/Edipcm-hash/sable`; Lab has its own `RELEASE_NOTES_vB-0.2-beta.{md,en.md}` files. The 0.2.0 `sl128` version/design and KATs in Lab are unchanged; the only new item is `sl128/examples/throughput.rs` (+ README/release notes).

**Throughput example:** `cargo run --release --offline --example throughput -- 100000` (twice) → `encrypt 12.70 MiB/s, decrypt 12.65 MiB/s` and `encrypt 12.64 MiB/s, decrypt 12.56 MiB/s`, `100000 blocks`, exit 0. Source: a 32-byte fixed key (`key_from_bytes`), a 128-bit block, loops of `encrypt_block(black_box(input), &key)` / `decrypt_block(black_box(cipher), &key)` (`:25-45`), each iteration modifies the first word with `i as u32`, XORs the first output word into an accumulator, and after the loop does `black_box(accumulator)`; timing is measured with `Instant::now`/`elapsed` and MiB/s is printed from `bytes = blocks × 16` (`:47-51`). `encrypt_block` (`sl128/src/lib.rs:194-196`) and `decrypt_block` (`:199-207`) call `expand_key(key)` on every call; so **key-schedule expansion is included on every block call** — the "includes key schedule per call" statement in the output is correct. There is no file I/O; the measurement is a "relative research smoke" and not a security/production performance claim (release notes §1). This is an honest example with stated limits; it is not an official benchmark.

**Lab checks:** fmt exit 0, clippy exit 0, `cargo test --locked --offline` **7+7=14/14**, Python reference **9/9**, `scripts/check_links.py` **60 md / 168 relative links / 0 missing**. The Lab CI workflow contains fmt, clippy, test, Python reference, and link check; the actual GitHub Actions run was not observed in this environment. GitHub Lab has only the `vB-0.1-beta` tag/release (**1 tag, 1 release**); `vB-0.2-beta` has not yet been created — a release-step limitation. Lab's `vB-0.2-beta` release-notes link `https://github.com/Edipcm-hash/sable/releases/tag/vB-0.2-beta` is also 404 until the main vB-0.2 release is published.

## 5. Version, naming, SBOM, and GitHub

### 5.1 Version and naming

`Cargo.toml`, root `Cargo.lock`, `fuzz/Cargo.lock` → `0.2.0-beta.1`; `Cargo.toml` description `(beta)`; `cargo check`/metadata succeed; no new dependencies. **Rigby** is a real/popular Cartoon Network character from *Regular Show* (knowledge-based assessment). README(.tr) status line `vB-0.2 Beta (Rigby)`, README release names table vB-0.2 → Rigby; CHANGELOG(.en) `[vB-0.2 Beta] (Rigby)`; ROADMAP(.en) status line + "Completed" + "Ongoing vB-0.2 Beta"; SECURITY(.en)/ARCHITECTURE(.en)/THREAT_MODEL(.en) current version; RELEASE_NOTES vB-0.2 TR/EN H1s are consistent. The v0.1–v0.9 and vB-0.1 names/tags are preserved; the documentation states that no endorsement is implied. The test counts 36/37, 11 unit, 115 ACVP, Lab 14/14 match the documentation. The KATs and the three digests/sizes are correct in the release notes; the only exception is the "(32 bytes)" label.

### 5.2 SBOM and reproducibility

SBOM: CycloneDX 1.5, root `pkg:cargo/sable@0.2.0-beta.1`, **139 components / 140 nodes**, 263 edges, 0 dangling, 140/140 reachable, 139/139 licenses; `serialNumber=urn:uuid:5f5653f0-894a-56d6-8001-3caa70242640`, no timestamp; official CycloneDX 1.5 schema + jsonschema 4.26.0 → **0 errors**. Two generations + committed file are byte-identical: SHA-256 `9b6c9232bef1aad1a41cc4ac653c894497d3926cb341d0a9c85a589c0410a2c9`. There are no new normal/dev dependencies. `scripts/check_reproducible.py --offline` exits 0 in the default environment; both builds `9bcc479a9d862958dd522f2fe9bcbbd1ccdf6e5bd190644d00ee7545f45b6d56`, **1,370,624 bytes**, byte-identical.

### 5.3 GitHub releases

The main GitHub API has **10 releases**: v0.1.0-alpha.1…v0.9.0-alpha.1 (titles `Sable vX (Character) — ALPHA (unaudited)`) and `vB-0.1-beta` (`Sable vB-0.1 Beta (Mordecai) — BETA (unaudited)`). All ten bodies are **exactly equal** to the current local TR `RELEASE_NOTES_vX.md` with normalized line endings; Lab links are sable-lab HTTPS URLs. **vB-0.2-beta** tag/release does not yet exist in the main repo; nor does it exist in Lab — this is a release-step limitation. Titles/bodies are correct/current for v0.1–v0.9 and vB-0.1.

## 6. Findings (in order of severity)

1. **[Low–medium — pre-release] Missing EN vB-0.2 verification report.** Final state: 43 `.md`, 21 complete pairs + 1 unpaired TR report, 390 relative links, **2 missing** — `RELEASE_NOTES_vB-0.2-beta.en.md:65,104` → `docs/research/independent-verification-vB-0.2.en.md`. The EN report should be added with a language switch, then an EN switcher should be put in the TR report; when EN is added, the expected state is **44 `.md` / 22 complete pairs / 391 relative links / 0 missing**.
2. **[Low — documentation/label] The release-notes KAT table says the small plaintext is "32 bytes/32 bayt"; it is actually 41 bytes.** The string at `tests/known_answer.rs:85` is `b"sable-vB-0.2 deterministic container KAT\n"` = **41 B**; `RELEASE_NOTES_vB-0.2-beta.md:23,25` and `.en.md:23,25` say "32 bayt/32 bytes". The container sizes 1,297/6,662 B and the digests are correct (consistent with the calculation for a 41 B plaintext); only the label should be fixed. The test does not separately assert the size; because the golden SHA-256 binds all bytes, a size change would still fail the test.

**Remaining risks:** The KATs cover only three fixed cases; they do not cover all lengths, do not replace ACVP, and are not a security proof; SplitMix64 is only a test fixture, not a production RNG. BETA/no independent audit; `verify` validates only the signature transcript (not AEAD/decryptability/ownership); `inspect` does not verify signatures; Lab `sl128` is experimental and makes no security claim; Lab throughput is a single-machine/noisy smoke measurement, not an official benchmark. The Lab GitHub Actions run and main CI runs were not observed here; main/Lab `vB-0.2-beta` tags/releases are at the release step; **vB-0.2 tags/releases do not exist yet**; reproducibility is a controlled same-environment check; there is no long fuzz/SMT/side-channel work; passing tests/ACVP/SBOM is not a security proof.

**Conclusion:** vB-0.2's focus, the deterministic KAT test, is correct, genuinely deterministic, and hard-bound by golden SHA-256s; the test passed in two debug + one release run. The unsigned/signed/boundary sizes and additional checks are correct; ACVP remains separate. The Lab vB-0.2 throughput example works and really includes key-schedule expansion; Lab tests/Python/links are green. Version/lock/SBOM/reproduction and GitHub titles/bodies are consistent. The only concrete findings are the "32 bytes" label in the release notes and the not-yet-added EN report; there is no critical or medium-high-severity code/cryptographic defect.

---

## Addendum — fix verification (2026-12-20, 18:39–18:40 +03:00)

**Status:** Main repo `main`, `HEAD = 616b4d2`; the fixes are in the uncommitted working tree. In this addendum only this report file was changed; the Lab repository was not touched. The first-round sections above record the time of the initial review; the current state is as follows.

| Previous finding | Verification of the final state | Result |
|---|---|---|
| §6.2 The KAT table wrote "32 bayt/32 bytes" for the small plaintext | `RELEASE_NOTES_vB-0.2-beta.md:23,25` now say **"küçük (41 bayt)"**; `.en.md:23,25` now say **"small (41 bytes)"**. The container sizes (1,297 / 66,814 / 6,662 B) and the three SHA-256 constants are unchanged; the boundary case on line 24 is also correct. The 41-byte length of the `tests/known_answer.rs:85` string is consistent with the calculation and test pass. | **PASS** |

**Verification scope:** Only the text label in two Markdown files was changed; Rust code, tests, dependencies, and SBOM did not change. Therefore the tests were not rerun; the first-round **36/36** Windows tests, two debug + one release KAT runs, 14/14 Lab tests, Python 9/9, the link scan, and reproduction results remain valid. No other "32 bayt/32 bytes" phrase remains in the `RELEASE_NOTES` tables.

**Link status:** The English language switch has been added to the TR report → language switches are **43/43** correct. At the time of review (18:39:54), `docs/research/independent-verification-vB-0.2.en.md` had not yet been created; therefore, in 43 `.md` files, **3 of 391 relative links are missing**: `RELEASE_NOTES_vB-0.2-beta.en.md:65,104` (EN report links) and the TR report's English switcher. When the EN report is added, these three links will resolve; the expected final state is **44 `.md` / 22 complete pairs / 392 relative links / 0 missing**. This is a continuation of the first-round "EN report pending" item; it is not a new issue.

**Remaining state:** The only concrete documentation finding from the first round (the 32-byte label) was closed; there is no code/cryptographic change. The only open item is the arrival of the requested EN vB-0.2 report. Unchanged limits: the main vB-0.2 and Lab vB-0.2 tags/releases have not yet been published; Lab/main CI runs were not observed here; the KATs cover only three fixed cases and are not a security proof; SplitMix64 is only a test fixture; Lab `sl128` is experimental; there is no long fuzz/SMT/side-channel campaign.
