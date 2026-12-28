# Sable Roadmap

> [Türkçe](ROADMAP.md) | **English**

> Current status of Sable, completed work and pre-production requirements.
> Basis: FIPS 203 (ML-KEM), FIPS 204 (ML-DSA), FIPS 205 (SLH-DSA) and NIST IR 8547.
>
> **New:** Roadmap closure for v1.3–v2.6.0:
> [ROADMAP_NEXT.en.md](ROADMAP_NEXT.en.md).

## Status summary

| Stage | Status |
|---|---|
| v0.1.0 MVP (Finn the Human) | ✅ Hybrid KEM + AES-256-GCM file encryption, identity file, CLI, tests, documentation |
| v0.2.0-alpha.1 (Samurai Jack) | ✅ Hybrid sender signature (Ed25519 + ML-DSA-65), v2 container/identity, SL-128 v0.2 |
| **v0.3.0-alpha.1 (Dexter)** | ✅ **ACVP vector tests, robustness tests, fuzz targets, CI — 31 tests** |
| **v0.4.0-alpha.1 (Gumball Watterson)** | ✅ **Bilingual documentation, CycloneDX SBOM, Unix permission regression test** |
| **v0.5.0-alpha.1 (Garnet)** | ✅ **Short-lived locked buffers, cargo-deny policy, exploratory timing probe** |
| **v0.6.0-alpha.1 (Ben Tennyson)** | ✅ **Reproducible release check, identity-header fuzz target** |
| **v0.7.0-alpha.1 (Steven Universe)** | ✅ **`inspect --json`, character names for every release** |
| **v0.8.0-alpha.1 (Jake the Dog)** | ✅ **`sable verify`: v2 signature verification without decryption** |
| **v0.9.0-alpha.1 (Bubbles)** | ✅ **`verify --json`, `identity --json`, `verify` fuzz target** |
| **vB-0.1 Beta (Mordecai)** | ✅ **Beta train; in-place AEAD + buffer reuse; separate Sable Lab repository** |
| **vB-0.2 Beta (Rigby)** | ✅ **Deterministic container KATs; Sable Lab throughput example** |
| **vB-0.3 Beta (Darwin Watterson)** | ✅ **LockedKey for CEK/KEK memory locking; Lab scheduled-decrypt API** |
| **vB-0.4 Beta (Benson)** | ✅ **Test Me smoke (43 checks), v1.0 Stable Untested roadmap, release-notes folder** |
| **vB-0.5 Beta (Courage)** | ✅ **`valid_mutations` fuzz target; signature path in deterministic net; Lab reduced-round scheduled-decrypt API** |
| **vB-0.6 Beta (Bloo)** | ✅ **SBOM validation, release packaging/checksums, GitHub artifacts; Lab round-limit regression** |
| **vB-0.7 Beta (Ed)** | ✅ **Four DudeCT probes + side-channel note; memory-scope review; Lab byte-codec regression** |
| **vB-0.8 Beta (Edd)** | ✅ **JSON contract + compatibility matrix freeze candidates; Test Me v2; Lab key-schedule test** |
| **vB-0.9 Beta (Johnny Bravo)** | ✅ **Final beta/release candidate: no new features; CI action SHA pins + cargo-fuzz 0.13.2; release-candidate checklist; all regressions** |
| **v1.0 Stable Untested (Robin)** | ✅ **Frozen formats/API/JSON; locked-buffer throughput optimization; `--force`/key-writer/memory/package/SBOM hardening; final gate evidence** |
| **v1.1 Stable Untested (Blossom)** | ✅ **MIT/Apache-2.0 license; expanded locked memory/zeroize scope; SMT framing checks; multi-OS fuzz workflow; Test Me v3; new side-channel probes; no masking claim** |
| **v1.2 Format-Frozen, Unaudited (Buttercup — Security Update)** | ✅ **Security hardening: passphrase-file permission check + UTF-8 BOM, unsigned-encrypt warning, `decrypt --json`/`--require-signature`, constant-time comparisons, randomized backup names, ml-kem 0.3.8, independent primitive vectors, deny.toml hardening, SBOM hashes; Windows DACL checks; decrypt_checked; hedged ML-DSA** |
| **v1.3 Format-Frozen, Unaudited (Raven)** | ✅ **Delivery UX: `sable doctor` (JSON/passphrase-file), `sable quickstart` disposable signed flow, Test Me v4 (70 checks), delivery tests (65 Windows / 67 Unix), roadmap-next publication** |
| **v1.4 Format-Frozen, Unaudited (Starfire)** | ✅ **Trust & interop groundwork: local signer trust store (`trust add/list/check/remove`), `verify/decrypt --trusted`, fail-closed store parsing, Test Me v5 (86 checks), trust tests (67 Windows / 69 Unix)** |
| **v1.5 Format-Frozen, Unaudited (Cyborg)** | ✅ **Interop/decision groundwork: INTEROP note (age 1.4/RFC 9980/SAFE mapping, no direct compatibility), indicative BENCHMARK baseline, Test Me v6 (86 checks); KMS/GUI/parallel/bridge deferred** |
| **v1.6 Format-Frozen, Unaudited (Beast Boy — Decision Release)** | ✅ **Decision release: v3 deferred; v1/v2 frozen; visual refresh (test summary, fuzz map, container); CREDITS; maintenance mode; Test Me v7 (86)** |
| **v1.7 Format-Frozen, Unaudited (Aqualad — Maintenance Release)** | ✅ **Maintenance release: post-v1.6 CI/tooling/benchmark/docs; four platform packages; Test Me v8 (86); no wire/CLI/JSON change** |
| **v1.8 Format-Frozen, Unaudited (Kid Flash — Dependency Migration)** | ✅ **Dependency migration: rand 0.10, aes 0.9, aes-gcm 0.11, argon2 0.6, ghash 0.6, polyval 0.7; SBOM 130/131; Test Me v9 (86); no wire/CLI/JSON change** |
| **v1.9 Format-Frozen, Unaudited (Speedy — Verification & Prototype Release)** | ✅ **Verification/prototypes: bounded-memory & cold-cache checks, pqfe benchmark, GUI prototype, fuzz rerun, blocking Windows reproducibility fix; Test Me v10 (86); no wire/CLI/JSON change** |
| **v2.0 Beta / Experimental (Terra — Distribution & ASCII Armor Release)** | ✅ **Beta label, user-focused README, ASCII armor (`--armor`), installers/crate packaging prep, story/demo/thanks; Test Me v11 (86); formats may change** |
| **v2.1 Beta / Experimental (Bumblebee — SSH Classical Recipient Release)** | ✅ **SSH Ed25519 recipients (`-R`/`--ssh-key`), classical-only suite 2 (X25519; no ML-KEM), explicit security label; Test Me v11 (86); 71 Win / 73 Unix tests** |
| **v2.1.1 Beta / Experimental (Bumblebee — Windows ARM64 & dependency refresh)** | ✅ **`field-offset 0.3.8`, Windows ARM64, ARM64 `install.ps1`, binstall metadata, macOS Homebrew install verified** |
| **v2.2.0 Beta / Experimental (Nightwing — Parallel & age Interop Release)** | ✅ **parallel chunk streaming, `rekey`, native age v1 classical X25519 bridge, SLSA release attestation; 78 Win / 80 Unix tests** |
| **v2.3.0 Beta / Experimental (Blue Beetle — Key Management & Interoperability Release)** | ✅ **`passwd`, age scrypt/ssh-ed25519/armor, OpenPGP encrypt/decrypt/verify, TPM-sealed passphrase, escrow/recovery runbook; 93 Win / 96 Unix tests** |
| **v2.4.0 Beta / Experimental (Jericho — OpenPGP Signing & Provenance Release)** | ✅ **OpenPGP signing and signed+encrypted messages, build-time SLSA provenance for six CI-built package labels (7 ZIPs), refreshed demo; 97 Win / 99 Unix tests** |
| **v2.5.0 Beta / Experimental (Killer Frost — OpenPGP Symmetric Messages Release)** | ✅ **Password-based (symmetric) OpenPGP messages with optional signatures, GnuPG 2.4.9 interop in both directions, refreshed demo; 99 Win / 101 Unix tests** |
| **v2.6.0 Beta / Experimental (Zatanna — Threshold Recovery Release)** | ✅ **Offline N-of-K threshold recovery shares for the identity passphrase (Shamir over GF(256)), independent Python cross-check, no new dependencies; 106 Win / 108 Unix tests** |
| Sender signature (ML-DSA) | ✅ Hybrid Ed25519 + ML-DSA-65, v2 signature footer and `--sign`/`--from` flow |
| Official KAT/ACVP, fuzzing, side channel | 🚧 Partial NIST ACVP vector tests + fuzz targets exist; no side-channel measurement or comprehensive fuzzing |
| Independent security review / audit | ⬜ Mandatory before production |
| Production use | ⛔ Not yet |

## Completed — v0.1.0 (Finn the Human)

- [x] Scope: file encryption to the recipient public key; MVP limits documented
- [x] Hybrid KEM: X25519 + ML-KEM-768 (FIPS 203), combined with HKDF-SHA-256
- [x] AEAD: AES-256-GCM, 64 KiB chunked stream, header + counter + final flag in AAD
- [x] Multi-recipient wrapping; fresh ephemeral X25519 and ML-KEM encapsulation per recipient
- [x] Password-protected identity: Argon2id + AES-256-GCM (`.sdrk`), public key text (`.sdrpub`)
- [x] CLI: `keygen`, `identity`, `encrypt`, `decrypt`, `inspect`
- [x] Output via temporary file (rename on the normal path; delete first on the `--force` path); no output publication on failed decryption; overwrite protection
- [x] `zeroize` for secret material, `#![forbid(unsafe_code)]`
- [x] 18 tests: unit, integration (round-trip, boundary, corruption, wrong key), CLI process tests
- [x] Threat model, architecture, wire format, security policy

## Completed — v0.2.0-alpha.1 (Samurai Jack)

- [x] **Hybrid sender signature:** Ed25519 (RFC 8032) + ML-DSA-65 (FIPS 204). The two
      signatures are verified independently; if either is invalid, the file is rejected
      (`Error::Signature`).
- [x] **v2 signed container:** v2 header + 5365-byte signature footer (`SBSL`) after the
      final chunk. The signature transcript covers the header + all chunks + signing
      public keys with SHA-512. v1 unsigned containers remain readable.
- [x] **v2 identity + `.sigpub`:** In v2 the identity file carries Ed25519 and ML-DSA-65
      seeds (2496 B blob; 2562 B `.sdrk`); new `.sigpub` (1984 B) signing public key.
      `keygen` produces v2; v1 identities remain readable (no signing key).
- [x] **CLI:** `encrypt --sign <sdrk>` (signed v2), `decrypt --from <sigpub>` (enforces
      the expected sender), `identity <sigpub>`, `inspect` v2 information.
- [x] **Tests:** 7 unit + 9 integration + 3 signed container + 4 CLI + 1 doc =
      **24 tests**; clippy `-D warnings` and fmt clean. Signature/footer corruption and
      truncation tests.
- [x] **Documentation:** FORMAT v1/v2, ARCHITECTURE, THREAT_MODEL, README, CHANGELOG and
      `RELEASE_NOTES_v0.2.0-alpha.1.en.md` updated.
- [x] **Sable Lab SL-128 v0.2:** RC(4)=RC(39) repetition fixed; 68/68 constants unique;
      new KAT + v0.2 measurement note. The laboratory track is independent of and outside
      production.

## Completed — v0.3.0-alpha.1 (Dexter)

- [x] **NIST ACVP vector tests:** `tests/acvp.rs`; ML-KEM-768 keyGen, encapsulation,
      decapsulation (60 cases) and ML-DSA-65 keyGen, deterministic sigGen, sigVer
      (55 cases) filtered from official ACVP-Server commit `c719d09b` internal projection
      data. Total **115 cases**; source/summary: `tests/vectors/README.md`.
- [x] **Deterministic robustness tests:** `tests/robustness.rs`; no panics on random and
      mutated header/container bytes and malformed public key texts
      (1500 mutations + 600 random inputs + 2000 texts).
- [x] **Fuzz targets:** `inspect`, `decrypt`, `public_keys` under `fuzz/`
      (libFuzzer/cargo-fuzz); manual smoke workflow via `fuzz.yml`. A local campaign could
      not be run in this Windows-GNU environment due to the libfuzzer-sys/MinGW link
      limitation; comprehensive fuzzing remains open work.
- [x] **CI and source control:** `.github/workflows/ci.yml` (fmt, clippy, production + lab
      tests, release build, RustSec audit-check) and `.github/workflows/fuzz.yml`.
      SBOM, signed release and reproducible build are not yet present.
- [x] **Dependency test tooling:** `ml-kem` `deterministic` feature (KAT API only; does
      not change the runtime RNG path), `serde_json` dev dependency.
- [x] **Test count:** 7 unit + 5 ACVP + 4 CLI + 2 robustness + 9 end-to-end +
      3 signed container + 1 doc = **31 tests**; clippy `-D warnings`, fmt clean.

## Completed — v0.4.0-alpha.1 (Gumball Watterson)

- [x] **Bilingual documentation:** All Turkish/English document pairs and a language
      switch on every page. Coverage includes README, security/threat/architecture/format/
      roadmap, release notes, Lab and research/verification notes.
- [x] **SBOM:** `scripts/generate_sbom.py` generates a CycloneDX 1.5 SBOM from Cargo
      metadata; `sbom.cdx.json` is committed and uploaded by CI as an artifact.
- [x] **File-permission regression:** a test in `tests/roundtrip.rs` verifies `.sdrk`
      stays `0600` on Unix; Windows ACL hardening is still absent.
- [x] **Test count:** **31 on Windows, 32 on Unix** (one Unix-only permission test);
      cryptographic format, CLI and identity format are unchanged from v0.3.

## Completed — v0.5.0-alpha.1 (Garnet)

- [x] **Short-lived locked buffers:** `src/mem.rs` page-aligned 64 KiB `LockedBuffer`
      (`mlock`/`VirtualLock`, `region` crate); used for identity-secret serialization
      and chunk plaintext. If locking is refused, `zeroize` still applies. Long-lived
      key objects, Argon2id memory, core dumps and hibernation are out of scope.
- [x] **Supply-chain policy:** `deny.toml`; `cargo deny check` (RustSec advisories,
      license allow-list, bans, sources); a separate CI `deny` job
(`EmbarkStudios/cargo-deny-action` commit SHA pinned, v2.1.5; all actions were pinned to SHAs in vB-0.9).
- [x] **Side-channel starting point:** `examples/timing_probe.rs` exploratory DudeCT
      probes; X25519 scalar-bit and ML-KEM-768 valid/invalid ciphertext classes. One
      local run with limited samples; not a constant-time proof.
- [x] **Test count:** **34 on Windows, 35 on Unix** (10 unit; 3 are locked-buffer
      unit tests; the Unix-only file-permission test included). The timing probe is
      not an assertion test and is not counted.

## Completed — v0.6.0-alpha.1 (Ben Tennyson)

- [x] **Reproducible release check:** `scripts/check_reproducible.py` builds the release
      binary twice in separate target directories with `--remap-path-prefix` and
      `SOURCE_DATE_EPOCH=0`, then compares SHA-256; a separate CI `reproducible` job.
      This is a controlled same-environment check, not a cross-environment guarantee.
- [x] **Identity-header fuzz target:** public `inspect_identity_header(&[u8])` API
      (the file reader uses it) and `fuzz/fuzz_targets/identity.rs`; fuzz smoke now runs
      `inspect`, `decrypt`, `public_keys`, `identity`.
- [x] **Test count:** **35 on Windows, 36 on Unix** (11 unit; includes the new direct
      header-parser test). The new fuzz target is not an assertion unit test but is
      compiled and exercised by fuzz smoke.

## Completed — v0.7.0-alpha.1 (Steven Universe)

- [x] **`inspect --json`:** prints the password-free header summary as stable JSON
      (`version`, `suite`, `chunk_size`, `file_id_hex`, `recipients`,
      `signature_present`, `signature_verified: null`). Human output is preserved;
      no new runtime dependency. `signature_verified` is `null` because `inspect`
      does not verify the signature.
- [x] **Release names:** every release from v0.1 to v0.7 has a popular Cartoon Network
      character in parentheses (real characters; no official affiliation).
      GitHub release titles/bodies, release notes, changelog headings and roadmap
      tables were updated; existing tags were not changed.
- [x] **Test count:** **35 on Windows, 36 on Unix** (11 unit); CLI JSON assertions were
      added to existing tests.

## Completed — v0.8.0-alpha.1 (Jake the Dog)

- [x] **`sable verify`:** verifies a v2 container's Ed25519 + ML-DSA-65 signature
      without decryption or a passphrase/key. Validates header + all chunk frames +
      footer, prints the signer fingerprint, pins the expected signer with
      `--from <sigpub>`. Unsigned v1, corrupt, truncated or trailing-data containers
      are rejected.
- [x] **Library API:** `sable::container::verify_signature<R: Read>(&mut R) ->
      Result<SignerPublic>`; returns the embedded public key when the signature is valid.
- [x] **Test count:** **35 on Windows, 36 on Unix** (11 unit); verify assertions were
      added to existing CLI and signing tests.

## Completed — v0.9.0-alpha.1 (Bubbles)

- [x] **Automation JSON:** `sable verify <file> --json` prints `format_version`,
      `signature_verified: true`, `signer_fingerprint_hex`, `signer_pinned` on success;
      `sable identity <key> --json` prints `kind`, `fingerprint_hex`, `size_bytes` and
      `recipient_id_hex` for recipient keys. Failures go to stderr with no success
      JSON; human-readable output is preserved.
- [x] **Verify fuzz target:** `fuzz/fuzz_targets/verify.rs`; fuzz smoke now runs five
      targets (`inspect`, `decrypt`, `public_keys`, `identity`, `verify`).
- [x] **Release nickname:** v0.9.0-alpha.1 → **Bubbles** (The Powerpuff Girls).
- [x] **Test count:** **35 on Windows, 36 on Unix** (11 unit); JSON field assertions
      were added to existing CLI tests.

## Completed — vB-0.1 Beta (Mordecai)

- [x] **Beta version train:** Visible name `vB-0.1 Beta`; git tag `vB-0.1-beta`;
  Cargo version `0.1.0-beta.1`. Previous alpha tags are preserved historically.
- [x] **AEAD path optimisation:** chunk encryption uses `encrypt_in_place_detached`,
  decryption uses `decrypt_in_place_detached`; the ciphertext buffer is reused per
  chunk, and `verify_signature` also reuses its ciphertext buffer.
  `examples/transform_bench.rs` adds an in-memory throughput probe.
- [x] **Sable Lab separation:** `lab/` was removed from the main repository; it now
  lives in the independent [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab)
  repository with its own CI, README and `vB-0.1-beta` release notes; main CI no longer
  runs Lab tests; Lab `sl128` code is not linked to Sable production.
- [x] **Test count:** **35 on Windows, 36 on Unix** (11 unit); behavior is unchanged and
      the optimized paths are covered by existing tests.

## Completed — vB-0.2 Beta (Rigby)

- [x] **Deterministic container KATs:** `tests/known_answer.rs`; a fixed SplitMix64
      stream makes identity/keys/nonces/randomness reproducible and verifies SHA-256
      golden digests for a small unsigned container, a 64 KiB+1 boundary container and
      a small signed container.
- [x] **Lab vB-0.2:** `sl128/examples/throughput.rs` block throughput smoke example,
      new release notes and README updates in the `sable-lab` repository; published
      in sync with the `vB-0.2-beta` tag.
- [x] **Release nickname:** vB-0.2 Beta → **Rigby** (Regular Show). Previous
      names/tags are preserved.
- [x] **Test count:** **36 on Windows, 37 on Unix** (11 unit + 1 deterministic
      container KAT test).

## Completed — vB-0.3 Beta (Darwin Watterson)

- [x] **Memory hardening:** generic `LockedBytes<N>` locked-memory type; `LockedKey`
  (4 KiB usable payload, 16 KiB aligned allocation) holds transient CEK and KEK;
  the 64 KiB `LockedBuffer` remains for chunk plaintext/identity serialization. Drop
  zeroizes the usable payload before releasing the lock; alignment padding is unused
  and carries no secret; zeroization still applies if locking fails.
- [x] **Lab vB-0.3:** added `sl128::decrypt_block_with_schedule`; `decrypt_block` uses
  it. The throughput example compares one-shot and precomputed schedules; `sl128`
  crate version is 0.2.1 (SL-128 v0.2 design unchanged).
- [x] **Release nickname:** vB-0.3 Beta → **Darwin Watterson** (The Amazing World of Gumball).
  Previous names/tags are preserved.
- [x] **Test count:** **37 on Windows, 38 on Unix** (12 unit + 1 deterministic
  container KAT test).

## Completed — vB-0.4 Beta (Benson)

- [x] **Test Me:** `docs/TEST_ME.en.md` / `.md` L0–L7 evaluation roadmap;
  `scripts/test_me.py` a 43-check black-box smoke with synthetic data in a temporary
  folder (signed v2, 64 KiB boundary, JSON, negative paths, v1, output protection,
  identity).
- [x] **v1.0 Stable Untested roadmap:** `docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md` /
  `.md`; post-vB-0.9 scope, entry gate, release-day checklist, risks and stop
  conditions. "Stable" is the format/API discipline goal; "Untested" states that no
  independent external testing/audit has been done; not a security claim.
- [x] **Release notes in one folder:** all bilingual notes under `release-notes/`,
  index at `release-notes/README(.en).md`; root and documentation links updated. The
  same layout was applied to the Lab repository.
- [x] **Lab vB-0.4:** scheduled-decrypt regression test equivalence over 256 random
  blocks; Lab test count **15** (7 library + 8 integration); crate version 0.2.1 and
  SL-128 v0.2 design unchanged.
- [x] **Release nickname:** vB-0.4 Beta → **Benson** (Regular Show). Previous
  names/tags preserved.
- [x] **Test counts:** Sable Rust tests **37 on Windows, 38 on Unix** (unchanged;
  12 unit + 1 KAT); Test Me smoke **43 checks**; Lab **15/15**.

## Completed — vB-0.5 Beta (Courage)

- [x] **Fuzz depth:** new `fuzz/fuzz_targets/valid_mutations.rs` applies fuzz input as
  XOR mutations over a fixed valid signed v2 container and runs `inspect`,
  `verify_signature`, `decrypt_with_info`. The fuzz smoke workflow now has six
  targets: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`,
  `valid_mutations`. All targets were checked with `cargo check --bins` on Windows GNU.
- [x] **Deterministic robustness:** `tests/robustness.rs` mutation/random-input loops
  now also call `verify_signature`.
- [x] **Lab vB-0.5:** `decrypt_block_reduced_with_schedule` API; scheduled/one-shot
  equivalence regression test across 64 random blocks × 10 round values. Lab test
  count **16** (7 library + 9 integration); `sl128` version 0.2.2; SL-128 v0.2 design
  unchanged.
- [x] **Release nickname:** vB-0.5 Beta → **Courage** (Courage the Cowardly Dog).
  Previous names/tags preserved.
- [x] **Test counts:** Sable Rust tests **37 on Windows, 38 on Unix** (unchanged;
  12 unit + 1 KAT); Test Me **43 checks**; Lab **16/16**.

## Completed — vB-0.6 Beta (Bloo)

- [x] **SBOM validation:** new `scripts/validate_sbom.py` checks structural
  consistency (root Cargo version, unique `bom-ref`s, a dependency node for every
  component, no unknown target); optional `--schema` applies the official JSON Schema.
  Added to CI.
- [x] **Packaging/checksums:** new `scripts/package_release.py` produces a
  fixed-timestamp ZIP, `RELEASE_MANIFEST.json` and `sha256sum -c`-compatible
  `SHA256SUMS`. CI has a packaging smoke and `sha256sum -c`. New
  `docs/RELEASE_PROCESS.en.md`/`.md` documents the process and limits.
- [x] **GitHub assets:** the vB-0.6 release will include the Windows x86_64 GNU archive,
  `SHA256SUMS`, `RELEASE_MANIFEST.json` and `sbom.cdx.json`. There is **no code
  signing, signed checksum or SLSA provenance**.
- [x] **Project audit:** pre-vB-0.6 whole-project health audit recorded in
  `docs/research/project-audit-pre-vB-0.6.en.md`/`.md` and the verification report.
- [x] **Lab vB-0.6:** `reduced_decrypt_rejects_more_than_rounds` regression (round
  limit via `#[should_panic]`); Lab test count **17** (7 library + 10 integration);
  `sl128` version 0.2.2, SL-128 v0.2 design unchanged.
- [x] **Release nickname:** vB-0.6 Beta → **Bloo** (Foster's Home for Imaginary Friends).
  Previous names/tags preserved.
- [x] **Test counts:** Sable Rust tests **37 on Windows, 38 on Unix** (unchanged;
  12 unit + 1 KAT); Test Me **43 checks**; Lab **17/17**.

## Completed — vB-0.7 Beta (Ed)

- [x] **Side-channel scope:** `examples/timing_probe.rs` gained two exploratory DudeCT
  probes (`aes256gcm_tag_valid_vs_invalid`, `ed25519_verify_valid_vs_invalid`); four
  probes total. New `docs/SIDE_CHANNEL.en.md`/`.md` documents the probes, commands, t
  values from three local runs each, and uncertainty/not-proof limits.
- [x] **Memory-scope review:** no new locking claim; `LockedKey` CEK/KEK,
  `LockedBuffer` chunk plaintext/identity serialization and unlocked areas (long-lived
  keys, Argon2id, shared/IKM) explicitly documented.
- [x] **Lab vB-0.7:** `byte_codecs_roundtrip_and_use_little_endian_words` test; Lab
  test count **18** (7 library + 11 integration); `sl128` version 0.2.2 and SL-128
  v0.2 design unchanged.
- [x] **Release nickname:** vB-0.7 Beta → **Ed** (Ed, Edd n Eddy). Previous names/tags
  preserved.
- [x] **Test counts:** Sable Rust tests **37 on Windows, 38 on Unix** (unchanged;
  12 unit + 1 KAT); Test Me **43 checks**; Lab **18/18**.
- [x] **Release artifacts:** the vB-0.7 GitHub release will include the Windows x86_64
  GNU archive, SBOM, manifest and `SHA256SUMS`; no code signing/SLSA.

## Completed — vB-0.8 Beta (Edd)

- [x] **JSON contract:** `docs/JSON_CONTRACT.en.md`/`.md`; exact field sets, types, hex
  lengths and failure behavior for `inspect --json`, `verify --json`,
  `identity --json`.
- [x] **Compatibility matrix:** `docs/COMPATIBILITY.en.md`/`.md`; freeze candidate for
  container v1/v2, identity v1/v2, public-key text, CLI JSON contract and versioning.
- [x] **Contract test:** `tests/json_contract.rs` (exact key set, types, hex lengths,
  empty stdout on failure). Test count is now **38 on Windows, 39 on Unix**.
- [x] **Test Me v2:** `scripts/test_me.py`; 43 checks unchanged, exact JSON field
  sets/types/hex and failure stdout-empty/stderr-present contract added.
- [x] **Lab vB-0.8:** `key_schedule_is_deterministic_and_has_round_keys` test; test
  count **19** (7 library + 12 integration); `sl128` version 0.2.2 and SL-128 v0.2
  design unchanged.
- [x] **Release nickname:** vB-0.8 Beta → **Edd** ("Double D", Ed, Edd n Eddy).
  Previous names/tags preserved.
- [x] **Test counts:** Sable Rust tests **38 on Windows, 39 on Unix** (new JSON contract
  test); Test Me v2 **43 checks**; Lab **19/19**.
- [x] **Release artifacts:** the vB-0.8 GitHub release will include the Windows x86_64
  GNU archive, SBOM, manifest and `SHA256SUMS`; no code signing/SLSA.

## Completed — vB-0.9 Beta (Johnny Bravo) — final beta / release candidate

- [x] **No new features:** wire format, identity format, cryptographic construction,
  CLI JSON contract and Test Me v2 (43 checks) are the same as vB-0.8.
- [x] **Supply-chain hardening:** every GitHub Actions `uses:` line is pinned to a
  40-character commit SHA; `cargo-fuzz` is version-pinned to 0.13.2 (`--locked`). This
  closes the open action-pinning/cargo-fuzz-version risk.
- [x] **Release-candidate checklist:** new `docs/RELEASE_CHECKLIST.en.md`/`.md`;
  freeze scope, local verification, release-day steps, known limits and open v1.0 gates.
- [x] **Regressions:** Sable Rust tests **38 on Windows, 39 on Unix** (unchanged);
  Test Me v2 **43 checks**; ACVP **115 cases**; Lab **19/19** (7 library + 12
  integration), Python 9/9.
- [x] **Lab vB-0.9:** no new feature; `sl128` 0.2.2 and SL-128 v0.2 design unchanged;
  README/release notes updated for Johnny Bravo.
- [x] **Release nickname:** vB-0.9 Beta → **Johnny Bravo**. Previous names/tags preserved.
- [x] **Known limits frozen:** BETA/no independent audit; license not selected; no code
  signing/SLSA; only Windows x86_64 GNU artifact; no long fuzz, SMT, full side-channel/
  masking or external evaluation.
- [x] **Release artifacts:** the vB-0.9 GitHub release will include the Windows x86_64
  GNU archive, SBOM, manifest and `SHA256SUMS`; no code signing/SLSA.
- [ ] **v1.0 Stable Untested:** a separate release; it is not automatically published
  with this beta. Entry gate and open items are in
  `ROADMAP_v1.0_STABLE_UNTESTED.en.md`/`.md`.

## Ongoing vB-0.9 Beta — performance, side channels, memory and supply chain

Priority order:

1. [x] **Sender signature (P0) — completed in v0.2.0-alpha.1.** FIPS 204 ML-DSA-65 +
   Ed25519 hybrid signature; v2 header and footer, `--sign`/`--from`. Library: RustCrypto
   `ml-dsa 0.1.3` (not independently audited) + `ed25519-dalek 3.0.0`. Remaining:
   independent review and coverage/side-channel tests.
2. [x] **Official test vectors (P0) — partial.** NIST ACVP vectors for ML-KEM-768 and
   ML-DSA-65 (115 cases) added. Full ACVP certification, deterministic vectors for our own
   format and all FIPS 203/204 profiles are out of scope.
3. [x] **Fuzzing (P0) — targets added.** `inspect`, `decrypt`, `public_keys`,
   `identity`, `verify`, `valid_mutations`;
   deterministic robustness tests run in CI. A comprehensive libFuzzer campaign and a local
   Windows-GNU run remain open work.
4. [ ] **Side-channel measurement (P1) — starting point.** `examples/timing_probe.rs`
   contains four exploratory DudeCT probes; comprehensive measurement, masking and
   constant-time code review remain open. Constant-time claims must be based on measurement.
5. [ ] **Memory and filesystem hardening (P1) — partial.** Best-effort
   `VirtualLock`/`mlock` for short-lived buffers exists; long-lived key objects,
   Windows ACL/DPAPI/TPM/HSM, Argon2id memory and password-file permissions remain
   open. Unix `.sdrk` 0600 is already enforced and tested.
6. [x] **Supply chain and CI (P1) — partial.** `.github/workflows/ci.yml` and
   `fuzz.yml`, RustSec audit-check, CycloneDX SBOM generation, `cargo deny check` and
   a controlled reproducible-build check added. Signed release is still absent.
7. [x] **Usability (P2) — partial.** `inspect --json`, `verify --json`,
   `identity --json` and `sable verify` added; clearer error messages, large-file
   performance and other usability work may remain open.

Acceptance criteria: vB-0.9 Beta tests green; ACVP vector tests pass; fuzz targets compile;
CI green; documentation and security claims consistent with the threat model.

## Completed — v1.0 Stable Untested

- [x] **Freeze:** wire v1/v2, identity v1/v2, CLI commands and JSON contract frozen;
  no new feature; `docs/V1_RELEASE_CHECKLIST.en.md`/`.md` records the entry gate and
  remaining risks.
- [x] **Performance:** in-place AEAD in reusable locked buffers, no plaintext/ciphertext
  heap copies on the hot path, reused AAD and one-shot verify buffer. Controlled A/B
  (7 alternating process pairs, 1–32 MiB): encrypt +3.5–10.1%, decrypt +33.3–135.3%.
- [x] **Hardening:** `--force` rejects directory/symlink outputs; public key writers
  no-clobber; Argon2id working blocks explicitly zeroized; AES round keys via `zeroize`
  features; LF `SHA256SUMS` with single-read packaging; final-tag/version gate;
  SBOM reachability/type checks; reproducible bundle verification.
- [x] **Verification:** Sable Rust tests **38 Windows / 39 Unix** (unchanged count,
  stronger regressions); Test Me v2 **43 checks**; ACVP **115**; Lab **19/19**; SBOM
  139/140 root `1.0.0`; reproducible binary `a14bdafe…` / 1.379.840 B.
- [x] **Stable Untested:** no external independent test/audit; no code signing/SLSA;
  license not selected; only Windows x86_64 GNU artifact; long fuzz/SMT/side-channel/
  memory limits remain explicit.
- [ ] **Production-suitability gate:** independent cryptographic and software security
  review, certification, key lifecycle etc. remain open; v1.0 is not a security approval.

## After vB-0.9: v1.0 Stable Untested

Detailed roadmap: [ROADMAP_v1.0_STABLE_UNTESTED.en.md](ROADMAP_v1.0_STABLE_UNTESTED.en.md) /
[Turkish](ROADMAP_v1.0_STABLE_UNTESTED.md). This is the intended `Sable v1.0 Stable
Untested` release candidate after vB-0.9 Beta. "Stable" targets frozen formats, APIs
and release discipline; "Untested" explicitly states that no independent external
security audit or comprehensive external evaluation has been done. It is not a
security or production-suitability claim.

## Pre-production: production-suitability gate (independent audit)

`v1.0 Stable Untested` does not mean this gate has been passed. The independent review
and certification steps below are additionally required for any production-suitability
claim.

- [ ] **Independent cryptographic review.** In particular, our hybrid KEM combiner, AAD
      layout, format and threat model should be reviewed by a cryptography expert/audit
      firm. "Secure" should not be claimed until findings are closed.
- [ ] Independent software security review/penetration test; finding management.
- [ ] Official ACVP/KAT results; evaluation via a FIPS 140-3 validated module or Common
      Criteria if required for the target market. (The requirement depends on the product
      goal.)
- [ ] Freezing format v1, backward compatibility and crypto agility: algorithm IDs,
      upgrade path, deprecation policy for old versions.
- [ ] Key lifecycle: rotation, revocation, backup, recovery, multiple devices, access
      control, enterprise integration (HSM/KMS if needed).
- [ ] Trust model, key distribution and trust anchor for sender signatures.
- [ ] Production runbook: release schedule, rollback, incident response, responsible
      disclosure.
- [ ] Alignment with the 2030/2035 NIST IR 8547 transition: plan for migrating off
      classical algorithms.

## Agility and compliance

- The suite id is in a separate field; a new primitive/parameter set requires a new suite.
- Unknown version/suite is rejected; downgrade protection for the future will be
  re-evaluated.
- For long-lived data, hybrid/PQC wrapping is used starting today (harvest-now-decrypt-later).
- Expert legal advice should be obtained on KVKK/GDPR, export control and the legal status
  of key backups (this document is not legal advice).

## Research track (separate from the product)

Sable Lab is a separate research repository ([Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab));
it is not part of the production product.
The rules of this track:

- the label "For training/research purposes; not claimed to be secure";
- real secrets are not encrypted with these designs;
- production Sable code does not take primitives from this track;
- no security claims without independent review.

## Product boundaries

- Bringing a new block cipher, hash or S-box into the production product.
- Substituting passing tests for independent audit or formal verification.
- Claiming "secure in production" before independent review.
