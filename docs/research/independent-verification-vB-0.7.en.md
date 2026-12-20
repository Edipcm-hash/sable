# Sable vB-0.7 Beta (Ed) — Independent Verification Report

> [Türkçe](independent-verification-vB-0.7.md) | **English**

- **Date:** 2026-12-21, 00:48–00:56 (+03:00)
- **Main repository:** `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = 342960bc7f0bb9149bed5e0e79ecbe368ecb65a4` (`release prep: Sable vB-0.7 Beta (Ed) - two new DudeCT probes, side-channel note and Lab byte-codec test`); the working tree is clean, and the commit has not yet been pushed/tagged.
- **Lab repository:** `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = dd116173d5f5ba1c8d934d346060d5a2885584a7` (`vB-0.7 Beta (Ed) - byte-codec regression test and beta notes`); GitHub `main` has the same SHA, public/pushed.
- **Scope:** Only this new report file was created; no other file was changed. No long fuzz/SMT/side-channel campaign was run. CI runs could not be observed here. vB-0.7 tag/release/assets do not exist yet.

## 1. PASS/FAIL table

| # | Check | Result | Evidence |
|---:|---|---|---|
| 1 | Baseline and repositories | PASS | Main `342960b`, clean, not pushed/tagged; Lab `dd11617`, clean, remote `main` the same; no vB-0.7 release |
| 2 | Root tests (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 12 unit + 5 ACVP + 4 CLI + 1 known_answer + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **37/37**, exit 0 |
| 3 | Doc tests | **PASS** | `cargo test --doc --offline --locked --quiet`: 1/1, exit 0 |
| 4 | Clippy + fmt | **PASS** | `clippy --all-targets -DenyWarnings` exit 0; `cargo fmt --check` exit 0; `cargo check --example timing_probe` exit 0 |
| 5 | Linux target + cargo deny | **PASS** | Linux `cargo check --all-targets --offline` exit 0; `cargo deny check`: advisories/bans/licenses/sources ok, only 12 duplicate warnings |
| 6 | Test Me smoke | **PASS** | With the `sable 0.7.0-beta.1` release binary: **PASS: 43 checks in 0.1s**, exit 0; no temporary folder remained |
| 7 | Reproduction | **PASS (controlled environment)** | `check_reproducible.py --offline` exit 0; both builds `27f5406fb5f8322cb2e36b5a13cd11b7b4b012f252aaa9c1f4851e2bc6762107`, **1,375,744 bytes** |
| 8 | Version / lock / metadata / dependency | **PASS** | Cargo.toml + root Cargo.lock + fuzz/Cargo.lock → `0.7.0-beta.1`; root + fuzz metadata `--offline --locked` exit 0; six fuzz bins (`decrypt, identity, inspect, public_keys, valid_mutations, verify`); no new normal/dev dependencies |
| 9 | SBOM generation and schema | **PASS** | Committed + new generation are byte-identical: SHA-256 `f427af090b6c8591a6d756126d44cd8aece3eda28408800adcb17aeec8133d0f`; root `sable@0.7.0-beta.1`, **139 components / 140 nodes**; `validate_sbom.py --schema target/bom-1.5.schema.json` exit 0, 0 errors |
| 10 | Python scripts | **PASS** | `python -m py_compile scripts/*.py` (5 scripts) exit 0 |
| 11 | New AES-GCM probe | **PASS** | `cargo run --release --offline --example timing_probe -- --filter aes256gcm` exit 0; `aes256gcm_tag_valid_vs_invalid` ran. Fixed key `[0x42;32]`, nonce `[0x11;12]`, AAD `sable/timing-probe/aead`, fixed 64 B ciphertext; valid tag with `invalid[0] ^= 0x01` has the same length; `black_box(result.is_ok())` is present |
| 12 | New Ed25519 probe | **PASS** | `--filter ed25519` exit 0; `ed25519_verify_valid_vs_invalid` ran. Fixed `[0x24;32]` signing key/message; valid signature with `invalid_bytes[0] ^= 0x01` has the same 64 B; `verify_strict(black_box(message), black_box(&signature))` + `black_box(ok)` are present |
| 13 | Existing two probes | **PASS** | `--filter x25519` and `--filter mlkem` exit 0, `x25519_scalar_bit3` and `mlkem_decapsulation_valid_vs_invalid` ran; the probe list has four entries |
| 14 | Independent probe observations | **PASS (noisy/single machine)** | AES three new runs: t `+16.80 · +16.25 · +6.04`, tau `0.119 · 0.115 · 0.043`, n ~0.020M. Ed25519: t `+87.82 · +88.87 · +86.90`, tau `0.81–0.92`, n ~0.009–0.012M. Same direction/magnitude class as the document values; exact numbers differ (noise and seed), an expected variation |
| 15 | `docs/SIDE_CHANNEL.md/.en.md` | **PASS (minor doc notes §3)** | Four-probe table, four correct filter commands, three runs each of t/tau/n values, "not proof", "public data, not secret key", not run in CI, and power/EM/cache out of scope are explicitly stated; no exaggerated claims |
| 16 | Memory scope | **PASS** | No `src/` file changed in the vB-0.7 commit; no new locking claim. SIDE_CHANNEL `.md:55-66` / `.en.md:55-66`: `LockedBuffer` 64 KiB, `LockedKey` 4 KiB usable, locking best-effort; long-lived Identity/signing, Argon2id, shared_x/shared_ml/ikm and dependency copies are not locked; code/docs are consistent |
| 17 | README(.tr) | **PASS** | vB-0.7 Beta (Ed), Lab **18 tests**, four DudeCT probes, SIDE_CHANNEL link, release-notes link, release names; test snapshot vB-0.7; binary in the image is 1,375,744 B |
| 18 | CHANGELOG / ROADMAP / security docs | **PASS (minor old wording §3.2)** | CHANGELOG `[vB-0.7 Beta] (Ed)`; ROADMAP vB-0.7 row + Completed + Ongoing side-channel item with four probes; SECURITY/ARCHITECTURE/THREAT_MODEL headings/version vB-0.7; `docs/SIDE_CHANNEL` TR/EN pair; the Bloo→Ed change and old names are preserved |
| 19 | Release-notes folders | **PASS** | Main `release-notes/` has **34 files** = 32 notes (16 versions × TR/EN) + 2 indexes; the index has **16 rows**; vB-0.7 TR/EN and the index row exist. Lab `release-notes/` has **16 files** = 14 notes (7 beta × TR/EN) + 2 indexes; the index has **7 rows** |
| 20 | Main link scan (before report) | **PASS/FAIL (expected)** | **74 `.md`**, 37 complete pairs, 74/74 switches, **798 relative links**, **6 missing** — all are not-yet-written vB-0.7 report links: README EN/TR (2) + vB-0.7 TR/EN notes (4) |
| 21 | Main links after this report | **FAIL (low–medium, awaiting EN report)** | **75 `.md`**, 37 complete pairs + 1 unpaired TR report; 798 relative links, the remaining **3 missing**: `README.md:188`, `release-notes/RELEASE_NOTES_vB-0.7-beta.en.md:93,144` → EN report |
| 22 | Visuals | **PASS (with one low note §3.3)** | `test-summary-vB-0.7.{en,tr}.png`, `fuzz-targets-vB-0.7.{en,tr}.png` exist and are linked from README; the container SVG/PNG has a vB-0.7 badge; the EN test image has the correct Ed, 21 Dec 2026, 37/38, 43, 115, **18/18 Lab**, `1,375,744 B`; the fuzz map has six targets |
| 23 | GitHub release status | **PASS (release limitation)** | Main repo has **15 releases** (v0.1–v0.9 + vB-0.1–vB-0.6); 15 bodies exactly match the current TR notes; the vB-0.6 release has 4 assets, the others 0; no vB-0.7. Lab has six beta releases vB-0.1–vB-0.6 |
| 24 | Lab vB-0.7 | **PASS** | `sl128` **0.2.2**; **7 library + 11 integration = 18/18**; Python **9/9**; fmt/clippy exit 0; links **72 md / 258 relative links / 0 missing**; the new `byte_codecs_roundtrip_and_use_little_endian_words` is correct; README(.en) vB-0.7 (Ed), 18 tests, release-notes link; `main` `dd11617`, GitHub public/pushed |
| 25 | Supply-chain CI is not broken | **PASS (static; no CI run)** | `ci.yml` is valid YAML; the previous SBOM schema/packaging steps and `--allow-untagged` are preserved; on a clean tree `package_release.py --tag ci --allow-untagged` exit 0, `working_tree_dirty=false`, `tag_commit_verified=false`; `--tag ci` (without allow) exit 1. The `windows-test` job and MSVC/GNU scope note remain |

## 2. Side-channel probes — technical review

### 2.1 AES-256-GCM probe

`examples/timing_probe.rs:87-115` `aes256gcm_tag_valid_vs_invalid`: `Aes256Gcm::new_from_slice(&[0x42u8; 32])` fixed key; nonce `[0x11;12]`, AAD `sable/timing-probe/aead`, 64 B constant `sealed`; a valid tag is generated with `encrypt_in_place_detached`. `invalid = tag; invalid[0] ^= 0x01;` changes only the first bit of the first tag byte; both classes have a 16 B tag and the same ciphertext/nonce/AAD/key. 20,000 inputs are pre-generated with a class label; each iteration runs `decrypt_in_place_detached` on `sealed.clone()`; `black_box(result.is_ok())` is present. This compares the verification path of a valid/invalid **public** tag; it is not a difference in secret key/message. The code is correct, and only the target variable (tag) differs.

### 2.2 Ed25519 probe

`examples/timing_probe.rs:121-148` `ed25519_verify_valid_vs_invalid`: `EdSigningKey::from_bytes(&[0x24u8; 32])`, fixed message `sable/timing-probe/ed25519`; `signing.sign(message)` gives a valid signature; `invalid_bytes = valid.to_bytes(); invalid_bytes[0] ^= 0x01;` changes only the first bit of the first signature byte; `EdSignature::from_bytes` uses the same 64 B length. `verifying.verify_strict(black_box(message), black_box(&signature))`; `black_box(ok)`. Same key/message, only the signature bit differs; valid/invalid public data. The code is correct.

### 2.3 Execution and honesty

Four probes in `ctbench_main!`: `x25519_scalar_bit3`, `mlkem_decapsulation_valid_vs_invalid`, `aes256gcm_tag_valid_vs_invalid`, `ed25519_verify_valid_vs_invalid`. The release example compiled; the two new probes and the two existing probes ran with exit 0 for all four filters in total. `SIDE_CHANNEL.md/.en.md` give the four probes' classes, the correct commands (`--filter aes256gcm`, `--filter ed25519`), and the t/tau/n values of three runs each in tables; the statements "not proof", "cannot be used for a constant-time claim", "public data / not a secret key", "does not run in CI", power/EM/cache/speculative execution out of scope, and no independent expert review are explicit. The tone is not overclaiming; it honestly says the Ed25519 difference may be tied to the verification-result error path/invalid-signature decoding, and that the AES-GCM t values vary between runs. In my independent runs AES t was `+16.80/+16.25/+6.04` (tau `0.119/0.115/0.043`, n ~0.020M), Ed25519 t was `+87.82/+88.87/+86.90` (tau `0.81–0.92`, n ~0.009–0.012M); the large effect for Ed and the fluctuating t for AES have the same character; the exact numbers in the document are reasonable as an observation from a different session. This is limited to a single machine/compiler/seed/noise.

## 3. Findings (in order of severity)

### 3.1 LOW — The filter name in the `examples/timing_probe.rs` module comment is wrong: `--filter aead`

The top comment at `examples/timing_probe.rs:6` says `cargo run --release --example timing_probe -- --filter aead`; however, the ctbench function is named `aes256gcm_tag_valid_vs_invalid`, and `--filter` matches that name. Actual test: `--filter aead` → **`running 0 benches`**, exit 0; `--filter aes256gcm` → the relevant probe runs. `SIDE_CHANNEL.md/.en.md` and README use the correct filter (`aes256gcm`); only the source file's run comment is misleading. Fix: change the command in the top comment to `--filter aes256gcm`. (Low, documentation/example usage error; the code's measurement is correct.)

### 3.2 LOW — `docs/THREAT_MODEL.md` T7 still says only two probes / a single run

In `docs/THREAT_MODEL.md:73` and `docs/THREAT_MODEL.en.md:75`, the T7 "detailed error leak/oracle" row's tail says: "Only exploratory DudeCT probes exist (**X25519 and ML-KEM; single run**); there is no comprehensive side-channel review or constant-time proof." In vB-0.7 there are now **four** probes (including `aes256gcm_tag_valid_vs_invalid` and `ed25519_verify_valid_vs_invalid`), and three local runs each are documented for the two new probes (`SIDE_CHANNEL`, README, release notes). This line of the threat model has not been updated; it should be corrected to "four exploratory probes, the two new probes three times each locally, single machine; not proof". This is a documentation inconsistency between the threat model and the new SIDE_CHANNEL narrative; it is not a code bug.

### 3.3 LOW — The vB-0.7 test snapshot image says "CI results / 0 broken relative links" while CI and reports do not exist yet

`docs/assets/test-summary-vB-0.7.en.png` (and the TR image) shows `links — 0 broken relative links` and `test PASS ...` under "RELEASE GATES / vB-0.7 · CI results"; the top line says "what the published tree passed". Yet commit `342960b` was not pushed/tagged, there is no CI run, and because the vB-0.7 verification reports did not exist yet, the main scan had **6 missing links** (`README.md:188`, `README.tr.md:189`, vB-0.7 TR/EN notes; with this report the TR side closed, leaving 3 missing for EN). The numerical values in the image (37/38, 43, 115, 18/18, 1,375,744 B) are correct; however, the phrases "CI results / 0 broken links / published tree" do not match the current state. It should be updated after CI and both reports are complete, or labeled "expected gates / pre-publication snapshot".

### 3.4 Information note — sample-count label

In the `SIDE_CHANNEL.md` table, the "Örnek/Samples" column says 20,000 for all four probes; however, the DudeCT `n` values in the same document's measurement table are ~0.020M for AES and ~0.007–0.008M for Ed25519 (my runs ~0.009–0.012M). This is not a contradiction: 20,000 is the pre-generated input pool, while `n` is the effective sample count DudeCT used in the measurement; still, to avoid confusing the reader, the column header could be clarified as "generated inputs/planned inputs". A low-priority clarity note; not a measurement claim.

## 4. Version, documentation, and visual consistency

- **Ed** (*Ed, Edd n Eddy*) is a real/popular Cartoon Network character. README(.tr) vB-0.7 Beta (Ed), 18 Lab tests, four DudeCT probes, `docs/SIDE_CHANNEL` link, release-notes link, and release names table; CHANGELOG `[vB-0.7 Beta] (Ed)`; ROADMAP vB-0.7 row + Completed + Ongoing side-channel item; SECURITY/ARCHITECTURE/THREAT_MODEL vB-0.7 headings; the v0.1–v0.9 + vB-0.1–vB-0.6 names are preserved.
- `docs/SIDE_CHANNEL.md` and `.en.md` are new and have the same structure in both languages; README(.tr) counts four probes; the release notes correctly count the four probes, memory scope, Lab 18 tests, CI scope, and the BETA/not-proof limits. I found no serious typo/wrong wording in the release notes; the sentence "vB-0.7 yayınına ... eklenir" is grammatically correct in the sense "to the release" and does not falsely tell the reader the assets have already been added (they are added with the release).
- Main `release-notes/` has 34 files/16 rows, Lab 16 files/7 rows. Links before the report: **74 md/37 complete pairs/798 relative links/6 missing**, all belonging to the vB-0.7 report; after this TR report, 75 md, 37 complete pairs + 1 unpaired TR, 798 links, 3 missing for EN. No broken links before the report/in other old versions.
- Visuals: the vB-0.7 `test-summary` and `fuzz-targets` PNGs exist; README links work; the container SVG/PNG has a vB-0.7 badge; the test image correctly shows Ed, 21 Dec 2026, 37/38, 43, 115, 18/18, and 1,375,744 B. The only low note is the pre-state "CI results/0 broken links" wording in §3.3.
- GitHub: main repo has 15 releases (v0.1–v0.9 + vB-0.1–vB-0.6); all 15 bodies exactly match the current TR notes; titles are preserved; the vB-0.6 release has 4 assets (SBOM, manifest, checksum, zip), the other 14 have no assets; there is no vB-0.7 release/tag. Lab has six beta releases vB-0.1–vB-0.6, no vB-0.7. Tag + packaging + asset upload are at the release step; a CI run is awaited.

## 5. Lab vB-0.7

`byte_codecs_roundtrip_and_use_little_endian_words` (`sl128/tests/sl128.rs:398+`) compares the 16-byte block `[0x3322_1100, 0x7766_5544, 0xbbaa_9988, 0xffeeddcc]` with the expected little-endian words; it verifies that `block_to_bytes` returns the same bytes. For a 32-byte key, it checks that the `key_from_bytes` result has `key[0]` = the first 4 bytes LE and `key[7]` = bytes 28..32 LE, and that `key_to_bytes` returns the same bytes. The test is correct and really covers the LE layout + roundtrip; 7 library + 11 integration = **18/18** tests passed. Python reference **9/9**, fmt/clippy clean, links **72 md / 258 relative links / 0 missing**. README(.en) vB-0.7 (Ed), 18 tests, release-notes link are correct; `sl128` crate version **0.2.2** is unchanged; `git rev-parse HEAD` and GitHub `main` are `dd11617`; public/pushed. The Lab CI run was not observed here; Lab is still experimental research code with no security claim.

## 6. Supply-chain / release check

- `Cargo.toml`, root `Cargo.lock`, `fuzz/Cargo.lock` → `0.7.0-beta.1`; metadata `--offline --locked` root+fuzz exit 0; six fuzz bins; no new dependencies. SBOM `sable@0.7.0-beta.1`, 139/140, deterministic `f427af…`, `validate_sbom.py --schema` exit 0; reproducibility two builds `27f5406f…`, 1,375,744 B.
- In the vB-0.7 commit `src/` and `src/mem.rs` did not change (only examples/docs/version/SBOM); therefore there is no new locking claim, and the previous LockedBuffer/LockedKey scope and zeroize limits remain valid.
- `ci.yml` is valid; the SBOM generate/diff/schema steps, `jsonschema==4.23.0`, packaging smoke `--allow-untagged`, `sha256sum -c`, the `windows-test` job, and the MSVC/GNU scope note are preserved. On a clean tree `package_release.py --tag ci --allow-untagged` exit 0, `tag_commit_verified=false`, `working_tree_dirty=false`, binary `ab334928…`/1,375,744 B; `--tag ci` without flags exits 1 (no tag). CI runs were not observed.

## 7. Remaining risks

- BETA, no external independent audit; the SIDE_CHANNEL probes are exploratory; no long/multiple measurements, independent hardware, power/EM/cache/speculative execution, or expert review. DudeCT results are not a constant-time proof.
- vB-0.7 tag/release/asset upload has not been done yet; GitHub assets must be verified separately after the release step; CI runs are awaited.
- No code signing, signed checksum, or SLSA/build provenance; SHA256SUMS is only an integrity check. Actions are not pinned to commit SHAs, and the `cargo-fuzz` version is not fixed (#19); no license has been selected / no `LICENSE` (#26). No long fuzz/SMT; LockedKey zeroizes only the usable payload; long-lived Identity/signing keys, Argon2id memory, shared_x/shared_ml/ikm, and dependency copies are not locked; `verify` validates only the signature transcript; Lab `sl128` is non-production.
- This report is local code/test/measurement verification; it is not an independent external security audit. The reported new probe t values are limited to a single machine/seed/noise.

**Conclusion:** vB-0.7's two new DudeCT probes are correct in code and execution; the AES/Ed25519 public-data classes have the same length and fixed key/message/AAD, differing only in the tag/signature bit; all four probes run in the release. The `SIDE_CHANNEL` document honestly gives the numbers, limits, and the "not proof / public data" framing; my independent runs showed the same direction/magnitude class. Version 0.7.0-beta.1, SBOM `f427af…` 139/140 + schema 0 errors, repro `27f5406f…` / 1,375,744 B, Test Me 43, and Lab 18/18 passed; documentation/link/visual consistency is strong. The findings are low severity: the wrong `--filter aead` module comment (§3.1), THREAT_MODEL T7 left at only two probes/single run (§3.2), and the test-snapshot image's "CI results / 0 broken links / published tree" wording preceding the current state (§3.3); plus the §3.4 sample-count label clarity note. I found no critical or high-severity new code/cryptographic security defect.

---

## Addendum — fix verification (2026-12-21, 00:52 +03:00)

**Status:** Main repo `main` is still `HEAD = 342960b`; the fixes are in the uncommitted working tree. Lab `dd11617` is unchanged. In this addendum only this report file was changed; the EN vB-0.7 report has not arrived yet, and an EN switcher was added to the TR report.

| Previous low finding | Verification of the final state | Result |
|---|---|---|
| §3.1 `timing_probe.rs` module comment `--filter aead` | `examples/timing_probe.rs:6` is now `--filter aes256gcm`; consistent with the actual window name and SIDE_CHANNEL commands. In the previous round it was verified that `--filter aead` ran 0 benches and `--filter aes256gcm` ran the relevant probe; the change is only a comment. | **PASS** |
| §3.2 THREAT_MODEL T7 said only two probes / a single run | `docs/THREAT_MODEL.md:73` / `.en.md:75`: T7 now says **four** exploratory DudeCT probes (X25519, ML-KEM, AES-GCM tag, Ed25519 verification), that the two new ones had three local runs each in vB-0.7, that the difference is public data, and that it is not proof. Consistent with SIDE_CHANNEL/README. | **PASS** |
| §3.4 The SIDE_CHANNEL "Örnek/Samples" heading could be confused with DudeCT n | `docs/SIDE_CHANNEL.md:11` heading is now **"Girdi havuzu"**, `.en.md:11` **"Input pool"**; numerical values and the measurement `n` column are unchanged. The ambiguity is removed. | **PASS** |
| §3.3 Test snapshot images said "published tree / CI results / 0 broken links" | `docs/assets/test-summary-vB-0.7.en.png` and `.tr.png` were regenerated: "what the release candidate is checked for", "CI gate", "relative link check" (and their Turkish counterparts). The values are the same and correct: 37/38 Rust, 43 Test Me, 115 ACVP, 18/18 Lab, 1,375,744 B. I opened and verified both images. | **PASS** |

**Link status:** The TR report has an EN switcher; `docs/research/independent-verification-vB-0.7.en.md` does not exist yet. Expected state at review time: **75 `.md`**, 37 complete pairs + 1 unpaired TR report, **799 relative links**, **4 missing** — `README.md:188`, `release-notes/RELEASE_NOTES_vB-0.7-beta.en.md:93,144`, and the TR report's EN switcher. When the EN report arrives, the expected state is **76 `.md` / 38 complete pairs / 800 relative links / 0 missing**.

**Verification scope:** Rust code (except the `examples/` comment), CLI, tests, Lab, and SBOM did not change; the previous **37/37**, Test Me **43**, repro **27f5406f… / 1,375,744 B**, SBOM **f427af… 139/140 + schema 0 errors**, and Lab **18/18** results remain valid. The real vB-0.7 tag/release/asset upload and CI run await the release step; #19/#26 and other BETA limits are unchanged. There are no remaining significant findings.
