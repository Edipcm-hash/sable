# Sable v0.8.0-alpha.1 — Independent Verification Report (v0.8 round)

> [Türkçe](independent-verification-v0.8.md) | **English**

- **Date:** 2026-12-20, 15:41–15:47 (+03:00)
- **Branch / commit:** `main`; `HEAD = b45dc367604a49ff9f6a892af45578ec19c7590c` (`release: Sable v0.7.0-alpha.1 (Steven Universe) - inspect --json and release nicknames`). v0.8 changes are in the uncommitted working tree.
- **Status:** 20 tracked files are modified; new: `RELEASE_NOTES_v0.8.0-alpha.1.{md,en.md}`. `src/container.rs` adds the new `verify_signature`; `src/main.rs` adds the new `verify` command; `tests/cli.rs` and `tests/signing.rs` add verification assertions; `Cargo.toml`/`Cargo.lock`/`fuzz/Cargo.lock` changed only the version; `sbom.cdx.json` and the documentation were updated for version 0.8 / Jake the Dog. There are no new dependencies.
- **Method:** Read-only inspection, code/data review, tests/lint, generating the SBOM twice into temporary files, two actual release builds, and checking titles/bodies via the GitHub releases API. Only this report was created; build outputs are under `target/`, and the temporary SBOM files were deleted. Passing tests is not a security proof.

## 1. PASS/FAIL table

| # | Check | Result | Evidence |
|---:|---|---|---|
| 1 | Branch/commit and working-tree determination | PASS | `main`, `b45dc36`, v0.8 changes uncommitted |
| 2 | Root tests (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 11 unit + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **35/35**, exit 0 |
| 3 | Root clippy + fmt | **PASS** | `-DenyWarnings` clippy exit 0; `cargo fmt --check` exit 0 |
| 4 | Lab tests + clippy + fmt | **PASS** | 7 library + 7 integration = **14/14**; clippy `-D warnings` exit 0; fmt exit 0 |
| 5 | Build for the Linux target | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 6 | `cargo deny check` | **PASS** | cargo-deny 0.22.3: `advisories ok, bans ok, licenses ok, sources ok`; only 12 `duplicate` warnings |
| 7 | v2 scope of `verify_signature` | **PASS** | `src/container.rs:957-1024`: v2 only; `SIGNATURE_DOMAIN || header.raw || each frame (5 B + ciphertext) || footer_prefix` is the same as encrypt/decrypt; both Ed25519 + ML-DSA-65 are verified with `verify_digest` (§2) |
| 8 | v1 / corrupt / truncated / extra-data behavior | **PASS** (there is a test-coverage note) | Valid v1 header → `Error::Signature`; invalid frame/length/flag/truncation/footer → `Format` or `Unsupported`; extra byte after footer → `Format`; the code performs the same checks as decrypt (§2.2) |
| 9 | Decryption/CEK/plaintext usage | **PASS** | `verify_signature` performs only `Header::read_from`, frame/header reads, SHA-512, and signature verification; there are no AES-GCM/CEK/HKDF/password/recipient-decryption calls. Memory per chunk is ≤ 65,552 bytes of ciphertext + a few fixed buffers; the total input is streamed |
| 10 | Skipping signature verification | **PASS** | There is no bypass branch: for v2 the mandatory footer is read, and `public.verify_digest(...)?` is called for both signatures; the result is returned via `?`, with `Ok(public)` only on success. `verify_digest` requires Ed25519 `verify_strict` followed by ML-DSA-65 `verify` success |
| 11 | Valid v2 signature but invalid AEAD | **PASS (natural behavior; documentation-clarity note)** | `verify` does not check the AEAD tag/recipient decryptability; a body encrypted to an unknown recipient key, or an AEAD-invalid body validly signed by the signer, also passes signature verification. The docs say "does not decrypt/does not request the recipient key"; explicitly stating that AEAD validity is not guaranteed would be an improvement (§2.3) |
| 12 | `sable verify` flow / output reliability | **PASS** | `src/main.rs:667-701`: opens the file and calls `verify_signature`; if `--from` is present, reads the key and compares the SHA-256 fingerprint; the success line is not written to stdout until all checks pass. On error, stdout stays empty and the error goes to stderr |
| 13 | `--from` / `read_signer_public_file` errors | **PASS** | `--from` mismatch: `imzalayan beklenen anahtar değil`; read/decode error: `imza açık anahtarı okunamadı (...)`; both do `return Err` before `println!`. Fingerprint comparison is `expected.fingerprint() != signer.fingerprint()` |
| 14 | CLI help/examples and new dependency | **PASS** | `after_help` now includes `sable verify belge.txt.sdr --from alice.sigpub` and `sable inspect belge.txt.sdr --json`; the `VerifyArgs` docs are correct. The `Cargo.toml`/lock diff is version only; there are no new normal/dev dependencies |
| 15 | Existing command behavior | **PASS** | `git diff src/main.rs`: only the verify import/variant/args/function and the `after_help` example line were added; existing command functions are unchanged. `src/container.rs` adds only `verify_signature`; decrypt/encrypt/inspect bodies are the same |
| 16 | Tests (CLI + signing) | **PASS** (there is a coverage note) | `tests/signing.rs:51,77`: multiple recipients and boundary lengths (0,1,1000,65535,65536,65537,131195): `verify_signature == signer_public`; v1 → `Error::Signature`. `tests/cli.rs:540-...`: valid, `--from` match, wrong signer, unsigned v1, tampered (§4) |
| 17 | New test function / count | **PASS** | No new test function was added; assertions were only added to the existing signing/CLI tests. Windows **35**, Unix **36**, **11 unit** are unchanged; 115 ACVP, 14 lab |
| 18 | Version/lock/SBOM | **PASS** | Cargo.toml, root+fuzz lock → `0.8.0-alpha.1`; both metadata runs with `--offline --locked` exit 0. SBOM root `sable@0.8.0-alpha.1`, **139 components / 140 nodes**, 263 edges, 0 dangling, 140/140 reachable, 139/139 licenses; schema **0 errors** |
| 19 | SBOM determinism | **PASS** | Two generations + committed file are byte-identical: SHA-256 `adb80b70a92e59df21242fcd2506d1020910687b24cd9478bd7135fc62c0f639` |
| 20 | Reproduction | **PASS** | `python scripts/check_reproducible.py --offline` exits 0 in the default environment; both builds `8f3137819f767f8be6c486408ed1d08226d15b5d29ac0f92f814b51a1574f74e`, **1,363,968 bytes** |
| 21 | Naming and documentation consistency | **PASS** | v0.8 → **Jake the Dog** (Adventure Time, a real/popular CN character) is consistent in README/tr, CHANGELOG, ROADMAP, SECURITY/ARCHITECTURE/THREAT_MODEL, and RELEASE_NOTES tr/en; the v0.1–v0.7 names are preserved (§5) |
| 22 | GitHub releases | **PASS (v0.8 not yet published — limitation)** | The API has **7** releases (v0.1.0-alpha.1…v0.7.0-alpha.1); the titles are `Sable vX (Character) — ALPHA (unaudited)` and the bodies are identical to the local TR release notes; the v0.8 release does not exist yet |
| 23 | Language/links (before report) | **PASS** | 76 `.md` = **38 complete pairs**, 76/76 switches correct; of 482 relative links, 4 missing, only the TR+EN v0.8 report links |
| 24 | Links after this report is added | **FAIL (low–medium, pre-release)** | 77 `.md`, 38 complete pairs + 1 unpaired TR report; 482 relative links, 2 remaining missing: `RELEASE_NOTES_v0.8.0-alpha.1.en.md:69,114` → `lab/docs/research/independent-verification-v0.8.en.md` (§5.3) |

**Overall:** The transcript coverage and verification integrity of `verify_signature` are correct; v1/corrupt/truncated/extra-data behavior is consistent with decrypt and was verified by code review; the CLI success output is written only after all checks. Aliases, version/lock/SBOM, and reproduction are consistent. I found no critical or medium-high-severity code defect. Remaining work: adding the EN v0.8 report and low-severity documentation/test clarifications.

## 2. Review of `verify_signature`

### 2.1 Transcript and signature verification

`src/container.rs:957`: `pub fn verify_signature<R: Read>(input: &mut R) -> Result<SignerPublic>`. `Header::read_from` validates the entire fixed header, magic/version/suite/chunk_size/reserved byte/recipient count, and recipient entries. Immediately after, if the version is not `SIGNED_FORMAT_VERSION`, it returns `Error::Signature("v1 imzasız konteynerde doğrulanacak imza yok")`.

The SHA-512 hasher receives, in order, `SIGNATURE_DOMAIN` (`b"sable/v2/signature"`), `header.raw`, the 5-byte frame read for each chunk (`ct_len` little-endian u32 + `final_flag`) and the ciphertext, and finally the `footer_prefix` returned by `read_signature_footer` (`:968-969,1004-1011`). This is exactly the same as `encrypt_inner`'s `sign_hasher` updates (`encrypt`: `ct_len_bytes`, `final_byte`, `ciphertext`, `signature_footer_prefix`). `footer_prefix` contains the magic, footer version, signature suite, and embedded public key. The call `public.verify_digest(&digest, &signatures.ed25519, &signatures.ml_dsa)?` requires **both signatures**: `verify_digest` first runs Ed25519 `verify_strict`, then ML-DSA-65 `verify`; if either fails it returns `Error::Signature`. On success it returns `Ok(public)`. There is no `if`, `unwrap_or`, fallback path, or path that calls only one algorithm and skips signature verification.

A v1 header gives `Error::Signature`; an unsupported version/suite/chunk_size gives `Error::Unsupported` from `Header::read_from`; format errors give `Error::Format`; I/O errors give `Error::Io`. This is consistent with the error types in release notes §2.

### 2.2 Frame/truncation checks and memory

`verify_signature` applies the same rules as the decrypt loop: for each chunk, 5 bytes `read_exact` (EOF → `Format("şifreli gövde beklenmedik şekilde kesilmiş")`); `final_flag > 1` → `Format`; `ct_len < TAG_LEN (16)` or `ct_len > CHUNK_SIZE + TAG_LEN (65,552)` → `Format`; `!is_final && plaintext_len != 65,536` → `Format`; if the ciphertext `read_exact` is truncated → `Format("şifreli parça beklenmedik şekilde kesilmiş")`. When `is_final` is seen, the footer is read; if the footer is missing/truncated, `read_signature_footer` gives `Format("imza alanı eksik veya kesilmiş (v2 imzalı konteyner)")`; magic/version/suite errors give `Format`/`Unsupported`; if the public-key encoding is corrupt, `Signature`. After footer verification, one more byte is read with `input.read(&mut extra)`; if the returned value is not 0 → `Format("son parçadan sonra fazladan veri var")`. These checks are the same as the rules in `decrypt_with_info` (`:864-940`).

`counter` is used only for `u32` overflow protection: after each non-final chunk `checked_add(1)`, and if exhausted `Format("parça sayacı tükendi; dosya çok büyük")`; the same limit as decrypt/encrypt. There is no separate fixed limit on the total file size; input is read as a stream. Memory: per chunk at most a 65,552-byte ciphertext `Vec` + a 5-byte frame + the hasher; the entire file is not loaded into memory. Signature verification (Ed25519 + ML-DSA-65) is done once, only after the final chunk. This is the expected linear workload for verification without decryption; arbitrary/very large files are in the same class as decryption in terms of disk/CPU consumption.

### 2.3 AEAD-invalid but validly signed file

`verify_signature` does not check the AES-256-GCM tag, does not decrypt the recipient key, and does not derive HKDF/CEK; it validates only the header/frame/footer structure and the signature. Therefore:

- A v2 file encrypted to an unknown recipient key (one you cannot decrypt) but validly signed **verifies** — this is the intended behavior; the signature says "this key signed this ciphertext", not "you can open this ciphertext".
- A body that the signer deliberately validly signed, but whose AEAD tag is corrupt, or which is formally valid but encrypted with the wrong key, also **verifies**. The signature proves the integrity of the signed bytes; it does not prove that encryption is correct/decryptable.

Release notes `:37-40` (TR) / `:37-40` (EN) say "does not decrypt, does not request the recipient identity file, does not open the encrypted content; proves that the key in the footer signed the container"; README `:50-53` / TR `:48-51` also note that verification does not prove key ownership. This does not misdescribe the behavior; however, the sentence "a valid signature does not imply AEAD validity/decryptability" is not explicitly in the documentation. It is recommended as a low-severity documentation clarification.

## 3. Review of the `sable verify` CLI

`src/main.rs:145-151` `VerifyArgs { input, from: Option<PathBuf> }`; `:667-701` `cmd_verify`: opens the file (error `konteyner açılamadı (...)`), calls `verify_signature` via a `BufReader`; an error is returned as `gönderen imzası doğrulanamadı: {e}`. If `--from` is present, the expected `.sigpub` is read with `read_signer_public_file` (error `imza açık anahtarı okunamadı (...)`); if `expected.fingerprint() != signer.fingerprint()`, it returns the error `imzalayan beklenen anahtar değil`. Because all of this occurs **before** the success `println!` lines, on a wrong/missing `--from`, invalid file, v1, or corrupt signature no success text is written to stdout; the error goes to stderr via the main `CliError` path. On success, stdout has: the verified line, the SHA-256 signature fingerprint, and, if `--from` was given, "Beklenen imza anahtarıyla eşleşiyor.", otherwise the trusted-channel verification/`--from` warning. Fingerprint comparison is done via `SignerPublic::fingerprint` (SHA-256); a collision is practically impossible.

`after_help` (`src/main.rs:43`) includes the verify example and the `inspect --json` example; the `VerifyArgs` docs explain input/from. The new command `sable verify <dosya> [--from <sigpub>]` is consistent with the release notes and README. The `src/main.rs` and `src/container.rs` diffs do not touch existing command bodies; only the `after_help` example text gained the verify and inspect --json lines (a help-text change, not a behavior change). There are no new normal/dev dependencies; the `Cargo.lock`/`fuzz/Cargo.lock` diff is only the `sable` version.

## 4. Tests

Root `build.ps1 test --offline --locked --quiet`: 11 unit, 5 ACVP, 4 CLI, 2 robustness, 9 roundtrip, 3 signing, 1 doc → **35/35** exit 0. Clippy `-DenyWarnings` and fmt exit 0. Lab 14/14; clippy/fmt exit 0. Linux target `cargo check --all-targets` exit 0. `cargo deny check` exit 0 (only 12 duplicate warnings).

`tests/signing.rs`: in `signed_roundtrip_boundaries_and_signer_info`, for every container in the boundary-length list, `verify_signature(&mut &container[..]).unwrap() == signer_public` (`:51`); in `unsigned_container_has_no_signer`, for v1, `matches!(..., Err(Error::Signature(_)))` (`:77`). This covers multiple recipients (2) and the 0/1/1000/65535/65536/65537/131195-byte boundaries. No new test function was added; the test count is unchanged.

`tests/cli.rs` (added within the existing `cli_signed_container_verify_from_and_tamper`): `verify` (fingerprint + trusted-channel warning), `verify --from` (match), wrong `--from` key (stderr `imzalayan beklenen anahtar değil`), unsigned v1 (`imzasız`), tampered signature (`gönderen imzası doğrulanamadı`) — all are checked with exit/output assertions (`:540,548,635,674,700`). **Coverage note:** for verify there are no direct CLI assertions for a truncated footer, truncated chunk, invalid `final_flag`/length, or extra data after the footer; these paths were found identical to decrypt by code review, but adding them would be useful for automated regression. The existing "truncated footer" CLI test runs only `decrypt`; the release-notes phrase "corrupt signature/truncated footer rejection" at `:78-79` / EN `:79-80` is somewhat broad in this respect for the `verify` tests.

## 5. Version, naming, SBOM, and documentation

### 5.1 Naming

**Jake the Dog** is a real and popular Cartoon Network character from *Adventure Time*; the other release names (Finn the Human, Samurai Jack, Dexter, Gumball Watterson, Garnet, Ben Tennyson, Steven Universe) are preserved and real. The README.md/.tr.md status line, release-note links, and Release names table; the CHANGELOG/.en `.8` heading; the ROADMAP/.en status table + "Completed" heading; the current version lines in SECURITY/ARCHITECTURE/THREAT_MODEL; and the RELEASE_NOTES v0.8 TR/EN H1 say **v0.8.0-alpha.1 (Jake the Dog)**. The old v0.1–v0.7 headings/names are unchanged; the README and v0.8 release notes state that the aliases are fan choices and that no partnership/endorsement by Cartoon Network/Warner Bros. Discovery is implied. The GitHub API has **7 releases**, v0.1.0-alpha.1…v0.7.0-alpha.1; the titles are `Sable vX (Character) — ALPHA (unaudited)` and the bodies exactly match the local Turkish release notes. The v0.8 release has not yet been created (this is a review scope limit; it will be added at the release step).

### 5.2 SBOM, version, and release-notes claims

`Cargo.toml:3`, root `Cargo.lock`, `fuzz/Cargo.lock` → `sable 0.8.0-alpha.1`; both `cargo metadata --offline --locked` runs exit 0; the lock diffs are version only. SBOM: CycloneDX 1.5, root `pkg:cargo/sable@0.8.0-alpha.1`, **139 components / 140 nodes**, 263 edges, 0 dangling, 140/140 reachable, 139/139 licenses; `serialNumber=urn:uuid:cc1db8d3-df72-5c19-8697-f072d5a541cf`, no timestamp; official `bom-1.5.schema.json` + jsonschema 4.26.0 → **0 errors**. Two generations + committed file are byte-identical: SHA-256 `adb80b70a92e59df21242fcd2506d1020910687b24cd9478bd7135fc62c0f639`. There are no new normal/dev dependencies.

Release-notes claims: 35 Windows / 36 Unix, 11 unit, 115 ACVP, 14 lab, 139/140 SBOM were verified; "existing command behavior did not change" is true in the sense that the existing command bodies did not change (the help example text was updated for the new command); "no new runtime dependency" is true; what verification does and does not do, v1 rejection, the `--from` ownership warning, error types, fingerprint output, and the JSON/inspect caveats (README and release notes) are consistent with the code/docs. Apart from the AEAD-invalidity clarity in §2.3, the documentation claims are not wrong.

### 5.3 Links

At the start of the review: 76 `.md` = **38 complete pairs**, 76/76 switches correct; of 482 relative links, 4 were missing: `RELEASE_NOTES_v0.8.0-alpha.1.md:68,112` → TR report and `RELEASE_NOTES_v0.8.0-alpha.1.en.md:69,114` → EN report. When this TR report was created, the TR targets resolved. **Final state: 77 `.md`, 38 complete pairs + 1 unpaired TR report, 482 relative links, 2 missing** — the `lab/docs/research/independent-verification-v0.8.en.md` target in `RELEASE_NOTES_v0.8.0-alpha.1.en.md:69,114` does not exist. The EN counterpart (with a language switch) should be added, and then an English switcher should be put in this TR report (**78 `.md` / 39 pairs**). There is no actual wrong-language link; the remaining candidates in the automated scan are the intentional bilingual link lists in the release notes.

## 6. Reproduction

`python scripts/check_reproducible.py --offline` in the default environment (the script uses `pwsh -NoProfile -File scripts/build.ps1` on Windows) **exit 0** (26 s):

```text
target\repro-a\release\sable.exe  sha256=8f3137819f767f8be6c486408ed1d08226d15b5d29ac0f92f814b51a1574f74e  bytes=1363968
target\repro-b\release\sable.exe  sha256=8f3137819f767f8be6c486408ed1d08226d15b5d29ac0f92f814b51a1574f74e  bytes=1363968
reproducibility check OK: two release builds are byte-identical
```

The hash differs from v0.7 (`8f3137…`, 1,363,968 bytes) — expected because `src/container.rs`/`src/main.rs` changed. Both builds are byte-identical. The check is limited to the same machine/toolchain; the CI `reproducible` job was not run in this environment; long fuzz/SMT runs were not performed.

## 7. Findings (in order of severity)

1. **[Low–medium — pre-release] Missing EN v0.8 verification report.** `RELEASE_NOTES_v0.8.0-alpha.1.en.md:69,114` → `lab/docs/research/independent-verification-v0.8.en.md` is broken; final state is 77 `.md`, 38 complete pairs + 1 unpaired TR report, 482 relative links, 2 missing. The EN report should be added with a switcher, then an EN switcher should be placed in the TR report (78 `.md`/39 pairs).
2. **[Low — documentation clarity] It is not explicitly stated that an AEAD-invalid but validly signed file can pass verify.** `src/container.rs:957-1024` does not perform AES-GCM/CEK/recipient decryption; a body encrypted to an unknown recipient key, or an AEAD-invalid body validly signed by the signer, also verifies. Release notes `:37-40` and README `:50-53` give the correct framing by saying "does not decrypt / does not request the recipient key / proves the key signed the container"; the sentence "a valid signature does not imply AEAD validity or decryptability" should be added. This is not a code bug; it is natural and correct design behavior.
3. **[Low — test coverage] Verify's rejection of corrupt/truncated frames and extra data is not directly tested.** The CLI tests for verify cover only a valid signature, `--from` match/mismatch, v1, and a tampered signature; a tampered file is signature corruption, not a truncated footer/chunk/invalid `final_flag`/length/extra bytes. These paths were found identical to decrypt by code review (`src/container.rs:977-1014`), but regression tests should be added; the release-notes "truncated footer rejection" gives the impression that a test was added, which is broad in this respect.
4. **[Low — maintenance risk] The transcript-construction logic is written separately in `encrypt_inner`, `decrypt_with_info`, and `verify_signature`.** Currently all three use the same byte order (verified by code comparison), but if the format changes in the future and one is not updated, signature verification could silently break; extracting it into a common transcript helper is recommended.

**Remaining risks:** ALPHA and no independent audit; `verify_signature` validates only the signature/footer format and provides no AEAD/decryptability/key ownership/freshness/revocation guarantee; without `--from`, ownership of the signing key is not proven; the v0.8 GitHub release has not yet been published (7 releases v0.1–v0.7 were verified); the EN v0.8 report is pending. Reproduction is a controlled same-environment check; CI runs were not observed here; there is no comprehensive fuzz/SMT/side-channel work; passing tests/ACVP/SBOM is not a security proof.

**Conclusion:** v0.8's focus, signature verification without decryption, is correctly constructed: the transcript is the same as encrypt/decrypt, both signatures are mandatory, v1 rejection and invalid-frame checks are consistent with decrypt, plaintext/CEK are not used, and the CLI writes success only after all verifications. Naming, version/lock/SBOM, documentation counters, and the byte-identity of the two release builds were verified. There is no critical or medium-high-severity code defect; the remaining items are the low-severity documentation/test/maintenance notes above and the EN report.

---

## Addendum — fix verification (2026-12-20, 15:46–15:47 +03:00)

**Status:** `main`, `HEAD = b45dc36`; the fixes are in the uncommitted working tree. In this addendum only this report file was changed. The first-round sections above record the time of the initial review; the current state is as follows.

| Previous finding | Verification of the final state | Result |
|---|---|---|
| §7.2 It was not explicitly stated that an AEAD-invalid/undecryptable file could also verify | `README.md:54-55` and `README.tr.md:52-54`: "A valid signature does not mean that the AEAD tag is valid or that the content is decryptable; verify checks only the signature transcript." The same sentence is also in `RELEASE_NOTES_v0.8.0-alpha.1.md:41-42` and `.en.md:41-42`. Behavior did not change: `verify_signature` checks only the signature transcript; it does not perform AEAD/recipient decryption. | **PASS** |
| §7.4 The transcript start was written separately in three places | `src/container.rs:125-131` adds the new `new_signature_hasher(header_raw: &[u8]) -> Sha512` (`SIGNATURE_DOMAIN` + `header_raw`). Usage: `:631` `encrypt_inner`, `:863` `decrypt_with_info`, `:968` `verify_signature`. `SIGNATURE_DOMAIN` is now updated only inside the helper (`:129`); all three paths use the same initial hasher. The transcript byte order is unchanged; tests and the release build confirm this. | **PASS** |
| §7.3 For verify, a truncated footer/chunk, extra data, and an invalid flag/length were not directly tested | `tests/cli.rs` was extended inside the existing `cli_signed_container_verify_from_and_tamper`: truncated footer (`verify` → "gönderen imzası doğrulanamadı"), 1 byte after the footer ("fazladan veri"), first chunk length 0 ("uzunluğu geçersiz"), `final_flag=2` ("son-parça bayrağı geçersiz"), and the body of the first chunk truncated to 8 bytes ("şifreli parça"). All four run the real `sable verify` process and check the error message/stderr. No new test function was added; CLI still has four test functions, and the totals **35/36** and **11 unit** are unchanged. | **PASS** |

**Rerun:** `.\scripts\build.ps1 test --offline --locked --quiet` → 11 unit + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doc = **35/35**, exit 0; clippy `-DenyWarnings` exit 0; `cargo fmt --check` exit 0. All new tests passed. The release-notes/README counters (35/36, 11 unit, 115 ACVP, 14 lab, 139/140 SBOM) are unchanged and consistent.

**Link status:** The English language switch has been added to the TR report → language switches are **77/77** correct. At the time of review (15:46:37), `independent-verification-v0.8.en.md` had not yet been created; therefore, in 77 `.md` files, **3 of 483 relative links are missing**: `RELEASE_NOTES_v0.8.0-alpha.1.en.md:69,114` (EN report links) and the TR report's English switcher. When the EN report is added, these three links will resolve; the expected final state is **78 `.md` / 39 complete pairs / 484 relative links / 0 missing**. This is a continuation of the first-round "EN report pending" item; it is not a new issue.

**Remaining state:** All of the four low-severity findings from the first round (AEAD documentation clarity, transcript helper, verify corrupt-frame tests; excluding the EN report) have been closed. The only open item is the arrival of the requested EN v0.8 report. Unchanged limits: `verify` validates only the signature/footer format; it provides no AEAD/decryptability/key ownership/freshness/revocation guarantee; the v0.8 GitHub release has not yet been published; reproduction is a controlled same-environment check, CI runs were not observed here; there is no long fuzz/SMT/side-channel work, and passing tests is not a security proof.
