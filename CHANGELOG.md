# Sable — Changelog / Değişiklik Günlüğü

> Choose language: [English](#english) · [Türkçe](#turkce)

<a id="english"></a>

## English

This project aims to follow [Semantic Versioning](https://semver.org/) for version
numbers. While the Beta / Experimental label is active, format and API compatibility
is not guaranteed.

### [v2.6.0] Beta / Experimental (Zatanna — Threshold Recovery Release) — feature — 2026-12-28

- **Threshold recovery shares:** new `sable recovery-split` and `sable recovery-combine`
  divide an identity passphrase into 2–32 share files with a threshold of 2 or more
  using Shamir secret sharing over GF(256), implemented in-repo with no new dependency.
  Any threshold number of shares reconstruct the passphrase; fewer reveal no
  information because the shares contain no passphrase hash, checksum or verifier.
  `recovery-combine` verifies the reconstructed passphrase by opening the same `.sdrk`
  file and only then writes it to a private output file. Share files carry a random set
  identifier and public recipient identifier; strict parsing rejects unknown/duplicate
  fields, non-canonical encodings, inconsistent lengths and malformed data; shares and
  output are written atomically with owner-only permissions (`0600` Unix, restricted
  ACL on Windows). This is an offline recovery aid, not a recovery or escrow service:
  `.sdrk` and at least `k` shares are required; there is no share refresh/resharing or
  revocation, no verifiable sharing or cheating detection, tampering is detected only
  through the `.sdrk` check, and `sable passwd` invalidates existing shares. Not
  hardware-protected; GF(256) code is in-repo and unaudited. Five unit tests and two
  CLI tests were added; optional `scripts/check_recovery.py` independently
  re-implements GF(256) Shamir interpolation and reports 21 PASS, 0 failures in CI.
  SBOM remains 255 components / 256 nodes; Sable v1/v2 formats and JSON unchanged.
  Shipped in v2.6.0.

### [v2.5.0] Beta / Experimental (Killer Frost — OpenPGP Symmetric Messages Release) — feature — 2026-12-28

- **OpenPGP password-based (symmetric) messages:** `sable openpgp-encrypt --symmetric`
  writes SKESK v4 + SEIPD v1 (AES-256) messages with an iterated-and-salted SHA-256 S2K
  (**not Argon2 and not memory-hard**); the message password comes from
  `--message-passphrase-file` / `--message-passphrase` (or `--passphrase*` when no
  `--sign-key` is given), and `--symmetric` cannot be combined with `--recipient`.
  `--sign-key` adds a sign-then-encrypt OpenPGP signature; the signing-key passphrase
  stays on `--passphrase*`, so a protected signing key and a distinct message password
  can be used together. `sable openpgp-decrypt --symmetric` opens password messages
  (binary/armored, compressed) with `--passphrase-file` / `--passphrase`; `--verify-key`
  requires and verifies the embedded signature; wrong password, tampered ciphertext,
  wrong certificate and missing/unsigned signature fail with no output. GnuPG 2.4.9
  interoperability was tested in both directions, unsigned and signed, binary and
  armored; the interop script now reports 81 PASS, 0 failures. Still no Argon2 S2K,
  OpenPGP AEAD/SEIPD v2, mixed symmetric+recipient messages, web of trust/revocation
  policy, multiple signers, clearsigned plaintext extraction, smartcard/gpg-agent or
  RFC 9980 PQ. No new dependencies; Sable v1/v2 formats and existing CLI JSON field
  sets are unchanged. Two CLI tests were added (99 Windows / 101 Unix all-targets plus
  one doctest), and the README demo GIF was regenerated. Shipped in v2.5.0.

### [v2.4.0] Beta / Experimental (Jericho — OpenPGP Signing & Provenance Release) — feature — 2026-12-28

- **OpenPGP signing:** new `sable openpgp-sign` produces detached (binary or
  `--armor`), clearsigned and signed-only OpenPGP messages with an explicitly supplied
  secret key using SHA-256. Signing-capable subkeys are preferred by OpenPGP key flags,
  with primary-key fallback; passphrase-protected keys work with `--passphrase-file` /
  `--passphrase`. `sable openpgp-encrypt --sign-key <SECRET_KEY>` adds an OpenPGP
  signature before encryption. GnuPG 2.4.9 verifies Sable signatures in detached,
  clearsigned and signed-only modes, including an RSA key and a passphrase-protected
  key, and decrypts/verifies signed+encrypted messages (binary, armored and protected
  signing key). Missing/wrong passphrases and tampered data are rejected with no
  output. Still no web of trust, revocation/expiry policy, RFC 9980 PQ or clearsigned
  plaintext extraction in Sable. Shipped in v2.4.0.

- **Build-time SLSA provenance:** the four release-package build workflows
  (`platform-build.yml`, `linux-arm64.yml`, `windows-arm64.yml`, `macos-v230.yml`) now
  call `actions/attest-build-provenance` v3.2.0 after packaging and before upload. The
  resulting SLSA provenance v1 attestations bind the packaged files to the build
  workflow, source commit/ref and workflow run. On commit `0f4a82a`, all seven CI-built
  ZIPs covering the six target labels were verified with `gh attestation verify` (Linux
  x86_64 GNU, macOS native, Windows x86_64 MSVC, Linux ARM64, Windows ARM64, macOS
  Intel; macOS native was built by both workflows); the first
  macOS attempt was cancelled because GitHub could not allocate a macOS arm64 runner,
  and the retry succeeded. The locally built Windows GNU package and combined release
  files remain release-file attested. No SLSA level claim, reproducible-build proof,
  code signing or notarization. Shipped in v2.4.0.

### [v2.3.0] Beta / Experimental (Blue Beetle — Key Management & Interoperability Release) — feature — 2026-12-28

- **`sable passwd`:** changes an identity's passphrase in place while keeping the same
  keys and public fingerprints; re-seals with a fresh salt/Argon2id parameters, writes
  atomically via a private temp file, leaves the file untouched on a wrong old
  passphrase, and has integration tests. Escrow/recovery runbook added using existing
  `encrypt`/`decrypt` tools; no passphrase recovery or KMS/HSM.
- **age v1 bridge expanded:** native **scrypt passphrase** (`--passphrase`,
  `--passphrase-file`, `--work-factor` default 18 / accepted 10–22) and **OpenSSH
  `ssh-ed25519`** (`--ssh-key`) recipients, repeatable `--age-identity` (including
  unencrypted OpenSSH Ed25519 private keys) for mixed-recipient files, and **strict
  ASCII armor** (`age-encrypt --armor`; `age-decrypt` auto-detects armored input). The header
  parser is now generic and strict: case-sensitive stanza types, canonical unpadded
  Base64 arguments, exact 64-column body lines, multi-line bodies, scrypt must be the
  only stanza, work factor >22 rejected, low-order X25519 aborts. Verified against
  age 1.4.0 in both directions at 0/1/65535/65536/65537/131077 bytes and with mixed
  recipients and armored files; C2SP/CCTV age testkit supported scope **128 passed,
  0 failed** (19 hybrid-PQ vectors skipped); optional
  `scripts/check_age_testkit.py`. Still no `age1pq1`, `ssh-rsa`, plugins or RFC 9980
  post-quantum OpenPGP. New dependency:
  `scrypt` 0.12.0.
- **Native OpenPGP bridge (classical public-key encryption):** `sable openpgp-encrypt`
  and `sable openpgp-decrypt` using rpgp (`pgp` 0.23.1): SEIPD v1 with AES-256, one or
  more certificates selected by key flags, binary or `--armor` output, streaming,
  passphrase-protected OpenPGP secret keys, repeatable `--recipient`/`--key`, ZIP/
  ZLIB/BZIP2 decompression, and an explicit warning when an embedded signature was not
  verified.
  Verified locally against GnuPG 2.4.9 in both directions (boundary sizes, RSA-2048
  and Ed25519+cv25519 keys, multiple recipients/keys, compression, armor,
  signed+encrypted, tamper/wrong-key rejection); optional
  `scripts/check_openpgp_interop.py` runs in CI. No OpenPGP signing, no
  symmetric-only messages, no smartcard/gpg-agent, no RFC 9980 PQC, no trust engine.
  Declared MSRV raised to **Rust 1.91** (matching already-required dependencies);
  `cargo deny` allow list adds permissive `Zlib` and `bzip2-1.0.6` for the new
  dependency tree.
- **OpenPGP embedded signature verification:** `sable openpgp-decrypt --verify-key
  <CERT>` (repeatable) now requires an embedded signature verified by the primary key
  or a signing subkey of at least one supplied certificate; unsigned or wrong-key
  messages fail with no output, while omitting the option keeps the decrypt-with-warning
  behavior. Verified with GnuPG 2.4.9 signed+encrypted messages (correct, wrong and
  unsigned). OpenPGP signing, WoT/revocation policy and RFC 9980 PQ remain unsupported.
- **OpenPGP standalone verification:** new `sable openpgp-verify` verifies signed-only
  OpenPGP messages (binary or armored; `-o` writes the embedded plaintext), clearsigned
  messages (verification only) and detached signatures (`--signature <SIG>` over the
  input data file) against explicit `--key` certificates; primary keys and signing
  subkeys are tried. Wrong certificates, tampered data, encrypted inputs and clearsigned
  `--output` are rejected. Verified with GnuPG 2.4.9 detached/signed-only/clearsigned
  messages. No signing, web of trust or RFC 9980 PQ.
- **TPM 2.0-sealed passphrase (optional, Windows/Linux):** `sable tpm-seal` seals an
  identity passphrase to the local TPM via `hardwareseal` 0.1.1 and writes a versioned
  private text file usable anywhere `--passphrase-file` is accepted (hardware possession
  only; no PIN/biometric/PCR policy; max 64-byte passphrase; label derived from the
  recipient ID; strict format parsing and fail-closed unseal). Verified locally on a
  Windows TPM 2.0 machine: `scripts/check_tpm.py` 12/12 (seal/decrypt, tamper, wrong
  identity, `passwd` rotation, re-seal); not in blocking CI (hosted runners generally
  lack TPM). Not hardware-backed Sable keys; no KMS/HSM/ssh-agent. `hardwareseal` pins
  an older RustCrypto generation (documented `cargo deny` duplicate exceptions);
  this is why the declared MSRV is **Rust 1.91**.

### [v2.2.0] Beta / Experimental (Nightwing — Parallel & age Interop Release) — feature — 2026-12-28

- **Parallel bounded chunk streaming** with `rayon`: same 64 KiB wire format and
  nonce/AAD order; up to 8 workers and one chunk per worker per batch; `SABLE_THREADS`
  and `SABLE_BATCH_CHUNKS` tuning knobs; batch output writes. Tests/known-answer pass;
  32 MiB Job Object memory check passes (peaks 7.4 / 24.2 MiB).
- **`sable rekey`:** decrypts+verifies a container and re-encrypts it for new Sable or
  SSH recipients with a fresh CEK/file ID/nonce prefix. Signed v2 input requires
  `--sign` (or explicit `--allow-unsigned`); `--from`/`--trusted` pin the old sender;
  `--sign-passphrase-file`, `--armor`, `--force` supported; temporary plaintext file
  is removed on success/failure. Integration tests added.
- **Release provenance:** `.github/workflows/attest-release.yml` creates GitHub/Sigstore
  SLSA v1 build-provenance attestations for release files; run `52189017031` attested
  all 16 v2.1.1 assets and `gh attestation verify` passed. This is not code signing,
  notarization or a build-time attestation of the binaries (see docs/PROVENANCE.en.md).
- **Native age v1 classical X25519 bridge:** `sable age-encrypt` and `sable age-decrypt`
  read/write ordinary age v1 files for `age1…` / `AGE-SECRET-KEY-1…` recipients
  (X25519 + ChaCha20-Poly1305 STREAM). Cross-checked both directions against age 1.4.0
  for 0/1/65535/65536/65537/131077-byte inputs and multiple recipients. `age1pq1` PQ
  recipients, scrypt, SSH recipients, plugins, armor and OpenPGP are explicitly not
  supported; age files carry no Sable sender signature. See docs/AGE_INTEROP.en.md.

### [v2.1.1] Beta / Experimental (Bumblebee — Windows ARM64 & dependency refresh) — patch — 2026-12-28

- `field-offset 0.3.7` was yanked on crates.io; the lock now pins `field-offset 0.3.8`
  (via `windows-acl`), restoring `cargo-deny` in CI. No vulnerability advisory was
  involved; this is a yanked-release dependency refresh.
- Added Windows ARM64 (`aarch64-pc-windows-msvc`) native ZIP, built on `windows-11-arm`
  (run `52183280964`, Test Me v11). `install.ps1` auto-selects x64/ARM64 and the
  installer CI covers Windows x64 and ARM64.
- Added `[package.metadata.binstall]` overrides for all six targets so
  `cargo binstall sable-cli` can fetch the release ZIP instead of compiling.
- Homebrew tap install on macOS 15 Apple Silicon passed (run `52183004600`);
  `install.sh` smoke covers Linux x86_64/ARM64 and macOS Apple Silicon/Intel.
- Cargo version `2.1.1`; Test Me v11 expects `2.1.1`; controlled binary `9e36cce3…`
  (1,922,560 B); SBOM 142/143. No wire or CLI option change.

### [v2.1.0] Beta / Experimental (Bumblebee — SSH Classical Recipient Release) — feature — 2026-12-27

- Added SSH Ed25519 recipients: `encrypt -R/--ssh-recipient <ssh-ed25519.pub>` and
  `decrypt --ssh-key <OpenSSH private key>` (encrypted keys via passphrase).
- New suite 2 (`X25519-SSH`) is **classical-only: X25519, no ML-KEM, no forward
  secrecy**; the CLI, README, FORMAT §3.2 and SSH_KEYS docs say so explicitly. Sender
  `--sign` remains hybrid Ed25519 + ML-DSA-65. Sable and SSH recipients cannot be mixed
  in one container; RSA/ECDSA/certificate keys are rejected.
- Added `ssh-key 0.7.1` (`ed25519` + `encryption`); SBOM 142 components / 143 nodes.
- Added a cross-built Linux ARM64 (`aarch64-unknown-linux-gnu`) ZIP on the same v2.1.0
  release; Test Me v11 runs under QEMU, and `install.sh` selects it on aarch64.
- Added macOS Intel (`x86_64-apple-darwin`) ZIP, cross-built on macOS 15 and smoke/Test
  Me-tested under Rosetta; `install.sh` selects it on `Darwin:x86_64`.
- v2.1.0 fuzz campaign: 120 s/target × 7 targets passed on Ubuntu + Windows (run
  `52119427857`) and macOS-15 (run `52123744570`); macos-latest queue was cancelled.
- Published **`sable-cli` 2.1.0 to crates.io** (run `52182405473`, after e-mail
  verification); verified `cargo install sable-cli --version 2.1.0` from crates.io
  installs `sable 2.1.0 (Beta / Experimental)`. `cargo install sable` remains a
  different crate; `cargo binstall sable-cli` was not separately exercised.
- Added `scripts/bench_v21.py` and BENCHMARK §1b: hybrid vs SSH classical, unsigned vs
  signed, 64/128 MiB medians (one machine; not an age comparison or primitive benchmark).
- BENCHMARK §1c: fresh v2.1.0 vs age 1.4.0 re-measurement (64/128/1024 MiB, 3-run
  medians); Sable 73–79% of age encrypt and 61–77% decrypt; 80% target still not met.
- Cargo version `2.1.0`; Test Me v11 expects `2.1.0`; controlled binary `f505ad50…`
  (1,922,560 B); 71 Windows / 73 Unix Rust tests (adds 2 SSH unit tests).

### [v2.0.1] Beta / Experimental (Terra — ASCII Armor hotfix) — patch — 2026-12-27

- Hotfix for ASCII armor readers where the process TEMP directory is unavailable or
  not writable: the decoded temporary container is created in the armor input's
  directory (falling back to system temp only if that fails).
- Cargo version `2.0.1`; Test Me v11 expects `2.0.1`; controlled binary
  `15a6646d…` (1,636,864 B). No wire, CLI option or JSON field change since v2.0.0.

### [v2.0.0] Beta / Experimental (Terra — Distribution & ASCII Armor Release) — distribution — 2026-12-27

- Major focus and distribution release. The **Format-Frozen, Unaudited** label is
  retired for current docs and the binary in favour of **Beta / Experimental**;
  formats may change in v2.x. Wire v1/v2 containers and the existing JSON field sets
  are unchanged in this release. Cargo package `sable-cli` (binary `sable`) version
  `2.0.0`; Test Me v11 expects `2.0.0`; controlled binary `55af2ed3…` (1,636,352 B).
  v1.0–v1.9 release notes keep their historical Format-Frozen label.
- Added ASCII armor: `encrypt --armor` writes a PEM-like Base64 block
  (`-----BEGIN SABLE MESSAGE-----` … `-----END SABLE MESSAGE-----`); `decrypt`,
  `verify` and `inspect` auto-detect armor. Two armor unit tests; 69 Windows / 71
  Unix Rust tests.
- README rewritten around what Sable is, the problem it solves and a 30-second
  install/quickstart; test/ACVP/release history moved to `docs/STATUS(.en).md`.
  Added `WHY_SABLE`, `STORY`, `INSTALL`, `SSH_KEYS` and a 15-second demo GIF/cast;
  all contributor nicknames are visible on the README home page.
- Removed `publish = false`; renamed package to `sable-cli` (crates.io `sable` is an
  unrelated game engine; `[[bin]] name = "sable"` unchanged). crates.io publication
  is prepared but not completed — no registry token. Added `install.sh` and
  `install.ps1`; Homebrew/winget templates are not yet published.
- Sable Lab/SL-128 is not in this repo and is no longer shown in README/test
  visuals; only standard primitives (X25519, ML-KEM-768, AES-256-GCM, Argon2id,
  Ed25519, ML-DSA-65) are used.
- Direct SSH recipient support (`-R ~/.ssh/id_ed25519.pub`) is not implemented:
  Ed25519 can only give classical X25519, not an ML-KEM secret half. See
  `docs/SSH_KEYS(.en).md` for honest design options.
- SBOM: root `sable-cli@2.0.0`, 131 components / 132 nodes. Fuzz campaign
  `52090590125` ran on v1.8 dependencies; no new fuzz run for this release.

### [v1.9.0] Format-Frozen, Unaudited (Speedy — Verification & Prototype Release) — verification — 2026-12-27

- Verification/prototype release after v1.8: no wire, identity, CLI or JSON changes;
  Cargo version `1.9.0`; Test Me v10 expects `1.9.0`; controlled binary
  `f648236a…` (1,605,632 B). CI run `52096025710` is green with the now-blocking
  Windows reproducibility job; multi-platform artifacts are published with the release.

- Added `scripts/bench_memory.py`: Windows Job Object (32 MiB) and Linux
  RLIMIT_AS (96 MiB) bounded-memory runs passed on a 256/512 MiB file; peak
  working sets were 6.8/24.7 MiB (Windows) and 3.6/22.2 MiB (Linux). An 8 MiB
  limit failed decrypt at the expected 19 MiB Argon2id allocation. Linux
  best-effort cold-cache (`posix_fadvise DONTNEED`) was measured at
  256.4/197.2 MiB/s; Windows cold-cache was not run.
- Added `scripts/bench_pqfe.py` and measured pqfe 1.7.1's passphrase container
  (Argon2id): 318.2/446.5/772.0 MiB/s encrypt and 305.5/443.6/745.2 MiB/s decrypt
  at 64/128/1024 MiB; 1,085.7/1,108.7 MiB/s for one 10 GiB run. This is a
  passphrase path, not a public-key recipient envelope.
- Added a Tkinter GUI prototype (`scripts/sable_gui.py`,
  `docs/GUI_PROTOTYPE(.en).md`): keygen, encrypt, decrypt, verify; passphrase via
  a private temporary file (POSIX 0600 / Windows current-user ACL); not audited
  or packaged. Offscreen keygen→encrypt→decrypt smoke passed.
- Re-ran the 180 s/target × 7 targets × 3 OS fuzz campaign on the migrated
  dependencies; run `52090590125` passed on Ubuntu, Windows and macOS.
- Root-caused the hosted Windows reproducibility difference: 24 differing bytes
  (PE TimeDateStamp, three repeated timestamps, RSDS PDB GUID) came from the default
  MSVC-host toolchain targeting windows-gnu. Pinning GNU-host Rust 1.100.0 made the
  two hosted builds byte-identical (`6d62866a…`, run `52094140380`); the job is now
  blocking. Hosted and local hashes are not claimed equal.

### [v1.8.0] Format-Frozen, Unaudited (Kid Flash — Dependency Migration) — dependencies — 2026-12-27

- Dependency-migration release after v1.7: no wire, identity, CLI or JSON changes;
  v3 remains deferred. Cargo version is `1.8.0`; Test Me v9 expects `1.8.0`; the
  controlled binary hash is `d6fe3df8…` (1,605,632 B). Multi-platform artifacts are
  published with the release.
- Updated crypto/RNG dependencies: `rand 0.10.5`, `aes 0.9.4`, `aes-gcm 0.11.1`,
  `argon2 0.6.0`, `ghash 0.6.0`, `polyval 0.7.3`; migrated to `Rng`/`TryRng` +
  `TryCryptoRng`, `SysRng` through `UnwrapErr`, `AeadInOut`/`InOutBuf` and
  `From`/`TryFrom` nonce/tag conversions.
- Deterministic KATs unchanged; 66 Rust tests + doc test + 115 ACVP + 7 SMT pass;
  clippy `-D warnings` and `cargo deny check` pass without skip warnings.
- SBOM shrinks from 140 components / 141 nodes to **130 components / 131 nodes**;
  obsolete duplicate-version exemptions were removed from `deny.toml` and
  `fuzz/deny.toml`.
- Benchmark re-run (v1.8, 64/128/1024 MiB ×3 medians): Sable 908.1/978.0/991.3 MiB/s
  encrypt and 752.3/867.1/1017.0 MiB/s decrypt; 77.7/77.4/74.9% of age encrypt and
  62.9/66.0/74.5% decrypt. One-run 10 GiB cached/sparse: 1,390.4/1,556.3 MiB/s.
  The 1 GiB 80%-of-age target remains unmet.
- No new fuzz campaign was run for this dependency update; the v1.7 180 s/target × 7
  targets × 3 OS run predates it.

### [v1.7.0] Format-Frozen, Unaudited (Aqualad — Maintenance Release) — maintenance — 2026-12-27

- Maintenance release after v1.6: no wire, identity, CLI or JSON changes; v3 remains
  deferred. Cargo version is `1.7.0`; Test Me v8 expects `1.7.0`; the controlled binary
  hash is `98aaab70…` (1,550,336 B). Multi-platform artifacts are published with the
  release.
- CI: `osv-scan` now passes with justified time-limited suppressions for the dev-only
  `dudect-bencher -> clap 2 -> atty/ansi_term` chain (`osv-scanner.toml`).
- CI: the Windows GNU reproducibility job now uses the runner's LLVM `llvm-dlltool`
  instead of MSYS2 GNU dlltool; both produced differing hashes on the hosted runner,
  so the job remains non-blocking/diagnostic. Local controlled builds are byte-identical.
- `.github/workflows/platform-build.yml` builds and smoke-tests Linux x86_64,
  macOS native and Windows MSVC packages; v1.7 publishes all three platform packages
  alongside the Windows GNU archive.
- Fuzz: `fuzz/deny.toml` fixed (cargo-deny passes); 180 s/target × 7 targets × 3 OS
  run `52032046784` passed.
- Benchmark: end-to-end comparison with age 1.4.0, fcrypt 0.3.8 and pqcrypt 0.2.0
  (64/128/1024 MiB); Sable at roughly 39–47% of age speed, 80% target not
  met. One-run 10 GiB four-tool scale check. See `docs/BENCHMARK`.
- Added `CONTRIBUTING.md` / `.tr.md`, issue and PR templates.
- Added `scripts/check_docs.py` (run in CI) for local links, Cargo/SBOM/Test Me
  versions, Test Me count mentions, support-table duplicates, stale status strings
  and README hash claims.
- Added `docs/KEY_MANAGEMENT.md` / `.en.md`: key files, fingerprints, local trust store,
  rotation, revocation, recovery, and what is not provided (KMS/HSM/TPM/PKI).
- Updated `docs/RELEASE_PROCESS.md` / `.en.md` from v1.1 to v1.7: current verification
  steps, v1.7 assets (no signature bundle), multi-platform packages, LLVM dlltool
  reproducibility job.
- Added monthly Dependabot configuration for the root Cargo workspace, the fuzz
  workspace and GitHub Actions; added the repository URL to `Cargo.toml`.
- Added `scripts/trust_store.py` (CI self-test) for checked trust-store validation,
  export and merge/replace import; documented in the key-management guide.
- Merged the Dependabot GitHub Actions update (checkout v7.0.1, upload-artifact
  v7.0.2, osv-scanner v2.8.1). Major Cargo updates are left for a separate migration;
  a grouped rand 0.10/aes 0.9 PR failed to compile and was closed with a note.
- CI now cancels superseded runs on the same ref; fuzz runs queue without cancelling
  an in-progress campaign. Formal README now states v1.7 applicability.
- Added `scripts/interop_age.py`: assisted single-file conversion between Sable and
  age 1.4 through a private temporary plaintext (not native format compatibility;
  OpenPGP/RFC 9980 is not covered). Documented in INTEROP and ROADMAP_NEXT.
- CI compiles all Python helpers and checks the interop helper's help path.
- Added `scripts/bench_age.py` to rerun the Sable vs age 1.4 CLI comparison with
  disposable keys, random files and round-trip checks; documented in BENCHMARK.
- Documented OS-reported peak working set from `GetProcessMemoryInfo`: at 1 and
  10 GiB, Sable encrypt 7.1 MiB, decrypt 24.8 MiB; age 8.7 MiB. No memory-limit or
  cold-cache test.
- Completed one-run 10 GiB measurements for all four CLI tools (same sparse file;
  Sable 663/684 MiB/s, age 1,286/1,382, fcrypt 1,437/1,100, pqcrypt 1,344/1,303).
- Tried both MSYS2 GNU dlltool and runner LLVM llvm-dlltool for the hosted Windows
  reproducibility job; both produced differing hashes. The job remains non-blocking.
- Tried jfcrypt 1.0.0 for an extra benchmark row; its current source uses Unix fd APIs
  and did not compile for Windows, so it remains unmeasured alongside pqfe.
- Enabled GitHub private vulnerability reporting and linked it from SECURITY.md/.en.md.
- Added `scripts/README.md` / `.tr.md`, an index of validation, trust-store, interop,
  benchmark, SBOM and release helper scripts.
- Added `SUPPORT.md` / `.tr.md` and issue-template contact links (private security
  report, Test Me, support scope).
- Contributing guides now link to SUPPORT and the scripts index.
- Restored the v1.2 Buttercup nickname across notes, index, README and GitHub release.
- Added v1.7 release notes, visuals, Test Me v8 and the multi-platform release assets;
  version wording and `Cargo.toml` description updated to `Format-Frozen, Unaudited`.

### [v1.6.0] Format-Frozen, Unaudited (Beast Boy — Decision Release) — decision and closure — 2026-12-27

**Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**
Visible name `v1.6 Format-Frozen, Unaudited (Beast Boy — Decision Release)`; git tag `v1.6.0`;
Cargo version `1.6.0`. Detailed notes: [release-notes/RELEASE_NOTES_v1.6.en.md](release-notes/RELEASE_NOTES_v1.6.en.md).

- **v3 decision recorded** in [docs/V3_DECISION.en.md](docs/V3_DECISION.en.md) / [Türkçe](docs/V3_DECISION.md):
  no v3 format this horizon (metadata privacy, key commitment, multi-factor recipients,
  anti-replay/freshness, algorithm agility, age/OpenPGP bridge); v1/v2 stay frozen. Reopen
  only on independent evaluation, concrete external demand, mandatory integration, new
  standard or unacceptable v1/v2 finding. Next horizon: maintenance mode.
- **Visuals refreshed for v1.6**: `test-summary-v1.6.{en,tr}.png` (67 Windows / 69 Unix,
  Test Me 86, ACVP 115, Lab 19/19, SBOM 140/141, 7 SMT, 7 fuzz targets, 1,550,336 B),
  `fuzz-targets-v1.6.{en,tr}.png` (7 targets), and `sable-container-v2.{en,tr}.{svg,png}`
  (v1.6 / Beast Boy / 27 Dec 2026). README points to the v1.6 visuals.
- **Credits:** [CREDITS.en.md](CREDITS.en.md) / [Türkçe](CREDITS.md): Team Lead Edipcm
  (Edipcm-hash); the 20 English names are explicitly labelled fictional release-name
  muses, not project developers.
- Test Me v7: 86 checks (version expectation only); tests unchanged (67 Windows / 69 Unix).
  SBOM root `sable@1.6.0`, 140/141. Reproducible binary (this environment):
  `01d2f1709fd86a25640de791e8fd0b812d29397d05ae484877b45ef0a09142c3` — 1,550,336 B.
- Package archive now also includes `CREDITS.md` and `CREDITS.en.md`.

### [v1.5.0] Format-Frozen, Unaudited (Cyborg) — interop and decision groundwork — 2026-12-27

**Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**
Visible name `v1.5 Format-Frozen, Unaudited (Cyborg)`; git tag `v1.5.0`; Cargo version `1.5.0`.
Detailed notes: [release-notes/RELEASE_NOTES_v1.5.en.md](release-notes/RELEASE_NOTES_v1.5.en.md).

- New [docs/INTEROP.en.md](docs/INTEROP.en.md) / [Türkçe](docs/INTEROP.md): RFC 9980 and
  age 1.4 mapping; **no direct age/OpenPGP compatibility** in v1.5; full bridge deferred;
  SAFE draft monitored, not implemented.
- New [docs/BENCHMARK.en.md](docs/BENCHMARK.en.md) / [Türkçe](docs/BENCHMARK.md):
  indicative in-memory `transform_bench` measurement (4 MiB: 876.9/873.2 MiB/s;
  32 MiB: 895.0/886.4 MiB/s); not end-to-end and not a competitor comparison.
- No new CLI feature or wire change; `doctor`, `quickstart`, `trust` and `--trusted`
  remain from v1.3/v1.4. KMS/HSM, hardware keys, GUI, parallel streaming and full
  benchmark comparison are deferred to v1.6 decision inputs.
- Test Me v6: **86 checks** (version expectation only). Tests unchanged: **67 Windows /
  69 Unix**. SBOM root `sable@1.5.0`, 140 components / 141 nodes. Reproducible binary
  (this environment): `0cb459808d36900bd4ee7b1531b71e0bbf1f13cfa29de50d705c38c7900171e0`
  — **1,550,336 B**.

### [v1.4.0] Format-Frozen, Unaudited (Starfire) — trust and interop groundwork — 2026-12-27

**Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**
Visible name `v1.4 Format-Frozen, Unaudited (Starfire)`; git tag `v1.4.0`; Cargo version `1.4.0`.
Detailed notes: [release-notes/RELEASE_NOTES_v1.4.en.md](release-notes/RELEASE_NOTES_v1.4.en.md).

#### CLI

- New local signer trust store: `sable trust add <sigpub> [--label LABEL]`,
  `sable trust list [--json]`, `sable trust check <sigpub> [--json]`,
  `sable trust remove <fingerprint>`.
- Store path: `SABLE_TRUST_STORE` override; otherwise `%APPDATA%\sable\trusted_signers.tsv`
  on Windows, `$XDG_CONFIG_HOME/sable/trusted_signers.tsv` or
  `~/.config/sable/trusted_signers.tsv` on Unix. Tab-separated fingerprint/label lines;
  malformed lines fail closed; Unix mode 0600, Windows owner-only ACL best-effort.
- New `--trusted` on `verify` and `decrypt`: signature must verify and signer fingerprint
  must be in the local trust store. On decrypt the check happens before output publish.
  `--from` remains explicit-key pinning; both can be combined. `signer_pinned` is true
  when `--from` or `--trusted` is used (rest of JSON keys unchanged).
- `doctor` and `quickstart` from v1.3 remain.

#### Tests

- Test Me v5: **86 checks** (was 70); trust add/list/check/remove, unknown signer rejection,
  trusted verify/decrypt and roundtrip.
- New `tests/trust.rs`: 2 tests (trust lifecycle + `--trusted` flows; corrupt store fails
  closed). Total: **67 Windows / 69 Unix**.
- SBOM root `sable@1.4.0`, **140 components / 141 nodes**; reproducible binary (this
  environment): `9c32cb06ca2fdf3907e9562394b9022a0304f60f11726d5e40f89938de58a8c6` —
  **1,550,336 B**.

### [v1.3.0] Format-Frozen, Unaudited (Raven) — delivery — 2026-12-27

**Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**
Visible name `v1.3 Format-Frozen, Unaudited (Raven)`; git tag `v1.3.0`; Cargo version `1.3.0`.
Detailed notes: [release-notes/RELEASE_NOTES_v1.3.en.md](release-notes/RELEASE_NOTES_v1.3.en.md).

#### CLI

- New `sable doctor [--json] [--passphrase-file FILE]`: checks version/status, platform,
  a writable temporary directory and, when supplied, passphrase-file permission/DACL
  handling without printing the contents. Any failure gives a non-zero exit code and,
  in `--json` mode, a machine-readable report.
- New `sable quickstart`: runs a disposable end-to-end signed flow in a temporary
  directory (keygen → encrypt+sign → verify → decrypt with `--require-signature` →
  byte comparison); the directory is removed afterwards. Demo data only.
- `sable --version` and help text now derive the version from the Cargo package version;
  the visible format `sable 1.3.0 (Format-Frozen, Unaudited)` is unchanged.

#### Tests and docs

- Test Me v4: **70 checks** (was 55); doctor JSON/human/passphrase-file/version/status,
  quickstart full flow and help command visibility added.
- New `tests/delivery.rs`: 3 tests (healthy doctor JSON, missing/bad passphrase file on
  Unix, quickstart full signed flow). Total: **65 Windows / 67 Unix**.
- New [ROADMAP_NEXT.en.md](docs/ROADMAP_NEXT.en.md) / [Türkçe](docs/ROADMAP_NEXT.md)
  (growth and competition roadmap without independent testing); fixed 7 fuzz seed README
  links so the relative-link scan reports 0 missing.
- SBOM root `sable@1.3.0`, **140 components / 141 nodes**. Reproducible binary (this
  environment): `fa4ba87bdd623b9d0067b4f7e7ee7cd31450fdca131e424b512c2438397c6ee7`
  — **1,497,600 B**.

### [v1.2.0] Format-Frozen, Unaudited (Buttercup — Security Update) — security hardening — 2026-12-22

**Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**
Visible name `v1.2 Format-Frozen, Unaudited`; git tag `v1.2.0`; Cargo version `1.2.0`. Detailed
notes: [release-notes/RELEASE_NOTES_v1.2.en.md](release-notes/RELEASE_NOTES_v1.2.en.md).

#### CLI

- `--passphrase-file` accepted by `keygen`, `decrypt` and `encrypt --sign`; trailing
  line endings and a UTF-8 BOM are trimmed. On Unix file permissions are checked and
  group/other access is rejected; on Windows a DACL check rejects access by
  Everyone/Authenticated Users/Users/Guests. `.sdrk` writes and encrypt/decrypt
  temporary files are restricted to owner+SYSTEM on Windows (best-effort; failures
  warn). `windows-acl 0.3.0` dependency added.
- `encrypt` without `--sign` prints an "unsigned container" warning to stderr.
- `decrypt --json`: success-only stdout JSON (`format_version`, `signature_verified`,
  `signer_fingerprint_hex` (nullable), `signer_pinned`); `decrypt --require-signature`
  rejects unsigned v1 containers.
- `inspect --json` now reports `signature_verified` as `null` (not checked) instead of
  `false`; the field set is unchanged and a boolean `true` only appears in
  `verify --json` / `decrypt --json` success output.
- Constant-time comparisons: passphrase confirmation and `decrypt --from`
  (`subtle`); a `--from` mismatch error no longer prints the fingerprint.
- `--force` backup file names are now random (`OsRng`, not PID-based); existing
  output is moved to the backup name and restored if publish fails.
- `decrypt` no longer copies plaintext through an intermediate `BufWriter`.
- `keygen` warns when Argon2id parameters are below the OWASP minimum.

#### Library

- New `decrypt_checked` API: for v2 containers the signature is verified before any
  plaintext is written; it requires a seekable input. The decrypt CLI now uses it.
- ML-DSA-65 signing is now hedged (randomized), the FIPS 204 default.

#### Tests

- New `tests/primitive_vectors.rs` (RFC 5869 HKDF-SHA-256, RFC 7748 X25519, RFC 8032
  Ed25519, RFC 9106 Argon2id and NIST AES-256-GCM vectors), `tests/truncation_matrix.rs`
  and `tests/guards.rs` (Argon2 parameter bounds and `MAX_RECIPIENTS` guards);
  `tests/cli.rs` and `tests/json_contract.rs` extended. Test counts are recorded in
  the release notes.
- New fuzz target `valid_structural` (length-changing structural mutations) with a
  committed seed corpus (`fuzz/corpus_seed/`); fuzz CI now runs seven targets and
  seeds from the corpus.

#### Supply chain

- `deny.toml`: `yanked = "deny"`; `unmaintained`/`unsound` enabled;
  `multiple-versions = "deny"` (legitimate duplications in the skip list); macOS
  target added.
- SBOM components now carry SHA-256 hashes (`scripts/generate_sbom.py`).
- CI build/test steps use `--locked`; new `fuzz/deny.toml` for the fuzz workspace.
- New CI jobs: `timing-probes` (six dudect probes, ubuntu, 300 s each,
  continue-on-error — indicative only), `reproducible-windows` (windows-latest, GNU
  target, msys2 binutils dlltool) and `osv-scan` (google/osv-scanner-action,
  repository-root scan).
- Release artifacts are now signed with an SSH key; the public key is committed as
  `release-keys/sable-release.pub` and `SHA256SUMS.sig` + `<zip>.sig` are uploaded
  with each release.
- `ml-kem` upgraded to 0.3.8 (stable `kem` 0.3.0; pre-release dependency removed); the
  advisories did not affect the locked version; there is still no independent audit.
- Release profile: `overflow-checks = true`.

#### Docs

- `docs/FORMAT(.en).md`: status block now v1.2 frozen; §5 lists the committed
  deterministic container KAT, the NIST ACVP internal-projection vectors and the v1.2
  independent primitive vectors; the container format itself is unchanged.
- README: memory-hygiene "compile-time-checked" scope clarified (AES/SHA-2 cores
  only), `--passphrase-file` scope expanded, "no *guaranteed* memory locking" fixed,
  six DudeCT probes, `decrypt --json` added.
- `docs/ARCHITECTURE(.en).md`: dependency versions corrected (hkdf 0.13.0,
  sha2 0.11.3), `--force` description fixed, Test Me 55 checks.
- `docs/JSON_CONTRACT(.en).md`: `decrypt --json` contract added.
- `docs/THREAT_MODEL(.en).md`: actor A7, wholesale key-file substitution, six-probe
  statement; `docs/SIDE_CHANNEL(.en).md`: x25519 Left/Right table fixed, v1.2
  constant-time notes.
- New `release-notes/RELEASE_NOTES_v1.2(.en).md`.

### [v1.1.0] Stable Untested — 2026-12-21

**Stable Untested — not externally tested or independently audited; do not use in production.**
Visible name `v1.1 Stable Untested (Blossom)`; git tag `v1.1.0`; Cargo version `1.1.0`. Detailed
notes: [release-notes/RELEASE_NOTES_v1.1.en.md](release-notes/RELEASE_NOTES_v1.1.en.md).

- **License:** MIT OR Apache-2.0 selected; `LICENSE-MIT` and `LICENSE-APACHE` added;
  `Cargo.toml` `license = "MIT OR Apache-2.0"` (`publish = false` remains).
- **Expanded memory locking:** `shared_x`, `shared_ml`, HKDF IKM now use `LockedKey`;
  Argon2id blocks are caller-owned and cleared.
- **Zeroize scope:** `aes`/`aes-gcm`/`argon2`/`ghash`/`polyval` zeroize features;
  `sha2` 0.11.3, `hmac` 0.13, `hkdf` 0.13 upgrades; compile-time `ZeroizeOnDrop`
  assertions for AES/SHA-2. x86/x86_64 GHASH/Polyval zeroizes on drop; upstream aarch64
  PMULL gap and OS/allocator/compiler/dependency copies are explicit non-guarantees.
  **No masking/DPA resistance.**
- **SMT/formal:** `scripts/check_formal.py` proves seven framing obligations with Z3;
  `formal/README(.tr).md`, CI `formal` job.
- **Fuzz:** `fuzz.yml` Ubuntu/macOS/Windows matrix; six targets, 180 s/target weekly
  default; a 60 s/target verification run dispatched; corpus/artifact upload.
- **Side channel:** new AES key-bit and HKDF IKM-bit DudeCT probes (six total);
  `docs/SIDE_CHANNEL(.en).md` updated; no masking, no comprehensive claim.
- **Test Me v3:** 55 checks; help/version, unpinned verify, v1 inspect, missing-input
  error shape, `--force` directory-output rejection. Tests 38/39; ACVP 115; Lab 19/19;
  SBOM 138/139, root `1.1.0`; reproducible binary `002f5404…` / 1,371,648 B.

### [v1.0.0] Stable Untested — 2026-12-21

**Stable Untested — not externally tested or independently audited; do not use in production.**
Visible name `v1.0 Stable Untested`; git tag `v1.0.0`; Cargo version `1.0.0`. Detailed
notes: [release-notes/RELEASE_NOTES_v1.0.en.md](release-notes/RELEASE_NOTES_v1.0.en.md).

#### Freeze

- Wire v1/v2, identity v1/v2, CLI commands and the `inspect/verify/identity --json`
  field sets are frozen in v1.0; no new command, format, primitive or JSON field added.
- `docs/COMPATIBILITY.en.md`/`.md` and `docs/JSON_CONTRACT.en.md`/`.md` updated from
  freeze candidate to frozen contract.
- New `docs/V1_RELEASE_CHECKLIST.en.md`/`.md`: entry-gate evidence, remaining risks and
  release-day steps.

#### Performance and memory

- Reworked locked-buffer use in encrypt/decrypt: one `LockedBuffer` reused; AES-256-GCM
  chunks processed in place in the locked buffer; ciphertext/plaintext copies and
  per-chunk locked-buffer allocations removed; AAD buffer reused; `verify_signature`
  receive buffer allocated once.
- Controlled A/B (Windows 11, Intel Core Ultra 7 265F, rustc 1.100.0, in-memory, 7
  alternating process pairs, 1–32 MiB): encrypt **+3.5–10.1%**, decrypt **+33.3–135.3%**.
  Details/raw data: `docs/research/v1.0-performance-notes.en.md`/`.md`.
- Argon2id working blocks are zeroized under caller ownership; `aes`/`aes-gcm`
  `zeroize` features enabled and a compile-time AES `ZeroizeOnDrop` assertion exists.
  GHASH/Polyval, HKDF/HMAC internal state and dependency copies remain out of scope.

#### Hardening/fixes

- `--force` now rejects an existing directory/symlink output (at start and commit);
  directory contents preserved.
- `write_identity_file`, `write_public_key_file`, `write_signer_public_file` no longer
  overwrite existing files (`persist_noclobber`).
- `package_release.py`: binary read once for archive/manifest/checksum; archive built
  in memory; `SHA256SUMS` LF; final `v1.0.0` tag/version mapping; manifest warning
  Stable Untested.
- `check_reproducible.py --bundle-dir`: verifies LF checksums, manifest binary hash/size
  and archive binary/SBOM/manifest equality.
- `validate_sbom.py`: controlled errors for type mismatches; empty component list and
  unreachable components rejected.
- Tests: security/performance regressions were added inside existing tests; test count
  **38 on Windows, 39 on Unix** (unchanged). Test Me v2 **43 checks**; ACVP 115; Lab
  **19/19**. SBOM 139/140, root `1.0.0`.

#### Limits

- No license selected (`publish = false`, no `LICENSE`); all rights reserved.
- No external independent test/audit, code signing/SLSA, Windows-only x86_64 GNU
  artifact, no long fuzz/SMT, comprehensive side channel/masking, Windows ACL/DPAPI/
  TPM/HSM.
- v1.0 Stable Untested is not a security approval or production-readiness claim.

### [vB-0.9-beta] (Johnny Bravo) — 2026-12-21

**BETA / release candidate — not independently audited, do not use in production.**
Visible name `vB-0.9 Beta`; git tag `vB-0.9-beta`; Cargo version `0.9.0-beta.1`.
Detailed notes: [release-notes/RELEASE_NOTES_vB-0.9-beta.en.md](release-notes/RELEASE_NOTES_vB-0.9-beta.en.md).

#### Final beta / release candidate

- **No new features:** wire format, identity format, cryptographic construction, CLI
  behavior, JSON contract and Test Me v2 (43 checks) are the same as vB-0.8.
- **Supply-chain hardening:** every GitHub Actions `uses:` line is pinned to a
  40-character commit SHA (versions such as v4/v2.1.5 in comments); `fuzz.yml` pins
  `cargo-fuzz 0.13.2` (`--locked`).
- **Release-candidate checklist:** new `docs/RELEASE_CHECKLIST.en.md`/`.md`; freeze
  scope, local verification, release-day steps, frozen known limits and open v1.0 gates.
- **v1.0 not automatic:** vB-0.9 is the final beta; `v1.0 Stable Untested` is a
  separate release and its entry gate remains open (license, external evaluation/audit,
  long fuzz/side channels, etc.).

#### Sable Lab

- vB-0.9 Beta (Johnny Bravo); no new features. Lab test count **19** (7 library + 12
  integration), Python reference 9/9; `sl128` version 0.2.2 and SL-128 v0.2 design
  unchanged.

#### Release name

- vB-0.9 Beta → **Johnny Bravo**. Previous names and tags preserved.

#### Tests

- Sable Rust tests unchanged: **38 on Windows, 39 on Unix**; Test Me v2 **43 checks**;
  Lab **19/19**; ACVP **115 cases**. SBOM root `0.9.0-beta.1`.

### [vB-0.8-beta] (Edd) — 2026-12-21

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.8 Beta`; git tag `vB-0.8-beta`; Cargo version `0.8.0-beta.1`. Detailed notes:
[release-notes/RELEASE_NOTES_vB-0.8-beta.en.md](release-notes/RELEASE_NOTES_vB-0.8-beta.en.md).

#### API/format freeze candidate

- New `docs/JSON_CONTRACT.en.md`/`.md`: exact field sets, types, hex lengths and failure
  behavior for `inspect --json`, `verify --json`, `identity --json`.
- New `docs/COMPATIBILITY.en.md`/`.md`: freeze-candidate matrix for container v1/v2,
  identity v1/v2, public-key text, CLI JSON contract and versioning.
- New `tests/json_contract.rs`: exact key set, type, hex length and empty-stdout-on-error
  test. Test count is now **38 on Windows and 39 on Unix** (12 unit + 1 KAT + 1 JSON
  contract + others).
- `scripts/test_me.py` **Test Me v2**: 43 checks unchanged; exact JSON key sets, types,
  hex lengths and failure stdout-empty/stderr-present contract added.

#### Sable Lab

- `sl128/tests/sl128.rs`: `key_schedule_is_deterministic_and_has_round_keys` test.
  Lab test count **19** (7 library + 12 integration); `sl128` version 0.2.2 and
  SL-128 v0.2 design unchanged.

#### Release name

- vB-0.8 Beta → **Edd** ("Double D", Ed, Edd n Eddy). Previous names and tags preserved.

#### Tests

- Sable Rust tests: **38 on Windows, 39 on Unix**; Test Me v2 **43 checks**;
  Lab **19/19**; ACVP **115 cases**. SBOM root `0.8.0-beta.1`.

### [vB-0.7-beta] (Ed) — 2026-12-21

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.7 Beta`; git tag `vB-0.7-beta`; Cargo version `0.7.0-beta.1`. Detailed notes:
[release-notes/RELEASE_NOTES_vB-0.7-beta.en.md](release-notes/RELEASE_NOTES_vB-0.7-beta.en.md).

#### Side-channel measurement scope

- `examples/timing_probe.rs`: two new exploratory DudeCT probes —
  `aes256gcm_tag_valid_vs_invalid` and `ed25519_verify_valid_vs_invalid`.
- Four probes total; new `docs/SIDE_CHANNEL.en.md`/`.md` documents the probes, run
  commands, vB-0.7 local observations (three runs each), and uncertainty/not-proof
  limits. The Ed25519 difference relates to the public signature-verification path,
  not a secret-key proof; no probe may be used as a constant-time proof.
- Memory scope unchanged: transient CEK/KEK in `LockedKey`; known unlocked areas and
  best-effort locking limits remain.

#### Sable Lab

- `sl128/tests/sl128.rs`: `byte_codecs_roundtrip_and_use_little_endian_words` test
  (little-endian layout and round-trip of block/key codecs).
- Lab test count **18** (7 library + 11 integration); `sl128` version 0.2.2 and
  SL-128 v0.2 design unchanged.

#### Release name

- vB-0.7 Beta → **Ed** (Ed, Edd n Eddy). Previous names and tags are preserved.

#### Tests

- Sable Rust tests unchanged: **37 on Windows, 38 on Unix**. Test Me smoke **43 checks**;
  Lab **18/18**; ACVP **115 cases**.

### [vB-0.6-beta] (Bloo) — 2026-12-21

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.6 Beta`; git tag `vB-0.6-beta`; Cargo version `0.6.0-beta.1`. Detailed notes:
[release-notes/RELEASE_NOTES_vB-0.6-beta.en.md](release-notes/RELEASE_NOTES_vB-0.6-beta.en.md).

#### Supply chain and release

- New `scripts/validate_sbom.py`: CycloneDX 1.5 structural consistency (root Cargo
  version, unique bom-refs, a dependency node for every component, no unknown target);
  optional `--schema` applies the official JSON Schema.
- New `scripts/package_release.py`: produces a fixed-timestamp ZIP,
  `RELEASE_MANIFEST.json` and `sha256sum -c`-compatible `SHA256SUMS`. The manifest
  records tag, commit, target, rustc and binary/SBOM hashes.
- CI now runs SBOM consistency validation, a packaging smoke and `sha256sum -c`.
- New `docs/RELEASE_PROCESS.en.md` / `.md`: pre-release checks, packaging, attaching
  artifacts to the GitHub release, verification and limits. The vB-0.6 GitHub release
  will include the Windows x86_64 GNU archive, SBOM, manifest and SHA256SUMS when published. **There is
  no code signing, signed checksum or SLSA provenance.**

#### Audit fixes

- `src/main.rs`: with `--force`, the existing output is moved to a temporary backup
  name; if writing the new file fails, the old output is restored. Without `--force`,
  `persist_noclobber` is used.
- CI: added official CycloneDX 1.5 JSON-Schema validation, SBOM consistency validation,
  a packaging smoke, `sha256sum -c`, and a Windows test/Test Me job.
- Fixed the README fuzz-workflow link to `fuzz.yml`; refreshed the roadmap for the
  current release.

#### Sable Lab

- `sl128`: `reduced_decrypt_rejects_more_than_rounds` regression test (the round limit
  is documented with `#[should_panic]`). Lab test count **17** (7 library + 10
  integration); crate version 0.2.2 and SL-128 v0.2 design unchanged.

#### Release name

- vB-0.6 Beta → **Bloo** (Foster's Home for Imaginary Friends). Previous names and
  tags are preserved.

#### Tests

- Sable Rust tests unchanged: **37 on Windows**, **38 on Unix** (12 unit + 1 KAT).
  Test Me smoke **43 checks**; Lab **17/17**. ACVP **115 cases**.

### [vB-0.5-beta] (Courage) — 2026-12-21

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.5 Beta`; git tag `vB-0.5-beta`; Cargo version `0.5.0-beta.1`. Detailed notes:
[release-notes/RELEASE_NOTES_vB-0.5-beta.en.md](release-notes/RELEASE_NOTES_vB-0.5-beta.en.md).

#### Robustness and fuzz depth

- New fuzz target `fuzz/fuzz_targets/valid_mutations.rs`: applies the fuzz input as an
  XOR mutation over a fixed, valid signed v2 container and runs `inspect`,
  `verify_signature` and `decrypt_with_info`. This aims to reach post-header/KEM/AEAD
  paths that fully random input rarely reaches.
- The fuzz smoke workflow now runs six targets: `inspect`, `decrypt`, `public_keys`,
  `identity`, `verify`, `valid_mutations`.
- `tests/robustness.rs` mutation/random-input loops now also call `verify_signature`;
  the deterministic regression net covers the signature parsing path too.
- Test count unchanged: **37 on Windows, 38 on Unix**. Test Me smoke: **43 checks**.

#### Sable Lab

- `sl128`: added `decrypt_block_reduced_with_schedule(cipher, &schedule, rounds)`;
  `decrypt_block_reduced` uses it. Added a scheduled/one-shot equivalence regression
  test across 64 random blocks × 10 round values.
- Lab test count **16** (7 library + 9 integration); `sl128` crate version 0.2.2.
  SL-128 v0.2 design and KAT vectors are unchanged.

#### Release name

- vB-0.5 Beta → **Courage** (Courage the Cowardly Dog). Previous names and tags are
  preserved.

#### Visuals

- Updated `docs/assets/sable-container-v2.{en,tr}.svg` with the current vB-0.5 Beta
  badge and footer; the v2 wire format is unchanged.
- New bilingual test summary and fuzz map: `docs/assets/test-summary-vB-0.5.*.png`,
  `docs/assets/fuzz-targets-vB-0.5.*.png`; README embeds them in the
  `Test snapshot/Test özeti` section.

### [vB-0.4-beta] (Benson) — 2026-12-20

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.4 Beta`; git tag `vB-0.4-beta`; Cargo version `0.4.0-beta.1`. Detailed notes:
[release-notes/RELEASE_NOTES_vB-0.4-beta.en.md](release-notes/RELEASE_NOTES_vB-0.4-beta.en.md).

#### Test Me and roadmaps

- `docs/TEST_ME.en.md` / `.md`: an L0–L7 testing and evaluation roadmap for external
  evaluators; `scripts/test_me.py`: a 43-check black-box smoke using only the standard
  library.
- `docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md` / `.md`: the **v1.0 Stable Untested**
  roadmap after vB-0.9 Beta. "Stable" is the format/API discipline goal; "Untested"
  states that there has been no independent external testing/audit; not a security claim.
- Release notes were gathered under `release-notes/`; a bilingual index was added.
  Root and documentation links were updated to the new location.

#### Sable Lab

- `sl128/tests/sl128.rs`: a regression test verifying scheduled-decrypt API equivalence
  to the one-shot API over 256 random blocks. Lab test count **15**; crate version
  0.2.1 and SL-128 v0.2 design unchanged. Lab release notes also moved to `release-notes/`.

#### Release name

- vB-0.4 Beta → **Benson** (Regular Show). Previous names and tags are preserved.

#### Tests

- Sable Rust tests unchanged: **37 on Windows**, **38 on Unix** (12 unit + 1 KAT).
  New Test Me smoke: **43 checks**. Lab: **15/15**.

### [vB-0.3-beta] (Darwin Watterson) — 2026-12-20

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.3 Beta`; git tag `vB-0.3-beta`; Cargo version `0.3.0-beta.1`. Detailed notes:
[RELEASE_NOTES_vB-0.3-beta.en.md](release-notes/RELEASE_NOTES_vB-0.3-beta.en.md). Wire format and
cryptographic construction are unchanged.

#### Memory hardening

- `src/mem.rs`: generic `LockedBytes<N>` locked-memory types for the 64 KiB
  `LockedBuffer` and the 4 KiB-usable-payload `LockedKey` (16 KiB aligned allocation).
- The transient content encryption key (CEK) and key-encryption key (KEK) now live
  in `LockedKey`; drop zeroizes before releasing the lock. Zeroization still applies
  if locking fails.
- A new unit test covers `LockedKey` usage.

#### Sable Lab

- Added the `sl128::decrypt_block_with_schedule` API; `decrypt_block` uses it. The
  throughput example compares one-shot and precomputed schedules.
- `sl128` crate version 0.2.1; SL-128 v0.2 design and KAT files unchanged.

#### Release name

- vB-0.3 Beta → **Darwin Watterson** (The Amazing World of Gumball). Previous names
  and tags are preserved.

#### Tests

- Test count: **37 on Windows**, **38 on Unix** (12 unit + 1 deterministic KAT test).

### [vB-0.2-beta] (Rigby) — 2026-12-20

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.2 Beta`; git tag `vB-0.2-beta`; Cargo version `0.2.0-beta.1`. Detailed notes:
[RELEASE_NOTES_vB-0.2-beta.en.md](release-notes/RELEASE_NOTES_vB-0.2-beta.en.md). Wire format and
cryptographic construction are unchanged.

#### Verification

- `tests/known_answer.rs`: a fixed SplitMix64 stream produces a deterministic
  identity/container and verifies three SHA-256 golden digests (small unsigned,
  64 KiB+1 unsigned boundary, small signed). No new dependency.
- Test count: **36 on Windows**, **37 on Unix** (11 unit + 1 deterministic KAT test).

#### Sable Lab

- The independent `sable-lab` repository gains `sl128/examples/throughput.rs`, a
  block throughput smoke example, plus new README and `RELEASE_NOTES_vB-0.2-beta`
  notes.

#### Release name

- vB-0.2 Beta → **Rigby** (Regular Show). Previous beta/alpha names and tags are preserved.

### [vB-0.1-beta] (Mordecai) — 2026-12-20

**BETA — not independently audited, do not use in production.** The first beta release:
visible name `vB-0.1 Beta`; git tag `vB-0.1-beta`; Cargo version `0.1.0-beta.1`.
Detailed notes: [RELEASE_NOTES_vB-0.1-beta.en.md](release-notes/RELEASE_NOTES_vB-0.1-beta.en.md).
The wire format and cryptographic construction are unchanged.

#### Performance

- Chunk encryption uses `encrypt_in_place_detached`, decryption uses
  `decrypt_in_place_detached`; the ciphertext buffer is reused per chunk.
  `verify_signature` also reuses its ciphertext buffer.
- `examples/transform_bench.rs`: in-memory encrypt/decrypt throughput probe.
- Approximate same-machine smoke: 32 MiB encrypt ~1.63→~1.72 MiB/s, decrypt
  ~0.80→~1.08 MiB/s (noisy, single machine; details and caveats in the release notes).

#### Sable Lab separation

- `lab/` was removed from the main repository and moved with history to the independent
  [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab) repository. Lab has
  its own CI, README and `vB-0.1-beta` release notes; the Sable main CI does not run
  Lab tests.

#### Release name

- vB-0.1 Beta → **Mordecai** (Regular Show). Previous alpha names and tags are preserved.

#### Tests

- Test count unchanged: **35 on Windows**, **36 on Unix** (11 unit); optimized paths
  are covered by existing tests.

### [v0.9.0-alpha.1] (Bubbles) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.9.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.9.0-alpha.1.en.md). The wire
format and existing human-readable output are unchanged; automation JSON and fuzz
coverage are added.

#### Automation

- `sable verify <file> --json`: on success prints `format_version`,
  `signature_verified: true`, `signer_fingerprint_hex`, `signer_pinned`. On failure
  no success JSON is written to stdout; stderr + non-zero exit are used.
- `sable identity <key> --json`: `kind` (`recipient`/`signer`), `fingerprint_hex`,
  `size_bytes`; recipient keys also include `recipient_id_hex`.
- `inspect --json` and human-readable output are unchanged; no new runtime dependency.

#### Fuzzing

- New `fuzz/fuzz_targets/verify.rs`; fuzz smoke now runs `inspect`, `decrypt`,
  `public_keys`, `identity`, `verify` targets.
- `fuzz/README.md` and `fuzz/README.tr.md` updated.

#### Release name

- v0.9.0-alpha.1 → **Bubbles** (The Powerpuff Girls). Previous names/tags are preserved.

#### Tests

- Test count unchanged: **35 on Windows**, **36 on Unix** (11 unit); JSON assertions
  were added to existing CLI tests.

### [v0.8.0-alpha.1] (Jake the Dog) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.8.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.8.0-alpha.1.en.md). The wire
format and existing command behavior are unchanged; signature verification without
decryption is added.

#### CLI and library

- `sable verify <file> [--from <sigpub>]`: verifies a v2 container's Ed25519 +
  ML-DSA-65 signature without a passphrase or recipient key. It validates the
  header, chunk frames and signature footer and prints the fingerprint. `--from`
  pins the expected signer; unsigned v1, corrupt, truncated and trailing-data
  containers are rejected.
- New library API: `sable::container::verify_signature<R: Read>(&mut R) ->
  Result<SignerPublic>`.
- `inspect --json` and human-readable outputs are unchanged; no new runtime dependency.

#### Release names

- New nickname for v0.8.0-alpha.1: **Jake the Dog** (Adventure Time). Names and
  tags of previous releases are preserved.

#### Tests

- Test count unchanged: **35 on Windows**, **36 on Unix** (11 unit); verify
  assertions were added to existing CLI and signing tests.

### [v0.7.0-alpha.1] (Steven Universe) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.7.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.7.0-alpha.1.en.md). The wire
format, cryptographic construction and existing CLI commands are unchanged.

#### CLI

- `sable inspect <file> --json`: prints the header summary with stable JSON fields:
  `version`, `suite`, `chunk_size`, `file_id_hex`, `recipients` (`recipient_id_hex`),
  `signature_present`, `signature_verified` (always `false`; inspect does not verify
  signatures).
- Human-readable `inspect` output is preserved; no new runtime dependency.

#### Release names

- v0.1.0-alpha.1 (Finn the Human), v0.2.0-alpha.1 (Samurai Jack), v0.3.0-alpha.1 (Dexter),
  v0.4.0-alpha.1 (Gumball Watterson), v0.5.0-alpha.1 (Garnet), v0.6.0-alpha.1
  (Ben Tennyson), v0.7.0-alpha.1 (Steven Universe). All release titles, release notes,
  changelog headings and roadmap tables were updated accordingly.

#### Tests

- Test count unchanged: **35 on Windows**, **36 on Unix** (11 unit); JSON field
  assertions were added to existing CLI tests.

### [v0.6.0-alpha.1] (Ben Tennyson) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.6.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.6.0-alpha.1.en.md). This release
does not change the wire format or CLI; it adds a controlled reproducible-build check
and identity-header fuzz coverage.

#### Reproducibility

- `scripts/check_reproducible.py`: builds the release binary in two separate target
  directories with `--remap-path-prefix` and `SOURCE_DATE_EPOCH=0`, then compares
  SHA-256.
- A separate CI `reproducible` job; this is a controlled environment check, not a
  cross-environment reproducibility guarantee.

#### Fuzzing

- Public `sable::identity::inspect_identity_header(&[u8])` header parser;
  `inspect_identity_file` uses it.
- New `fuzz/fuzz_targets/identity.rs` target; fuzz smoke now runs
  `inspect`, `decrypt`, `public_keys`, `identity`.

#### Tests

- Test count: **35 on Windows**, **36 on Unix** (11 unit; includes the new direct
  header-parser test).

### [v0.5.0-alpha.1] (Garnet) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.5.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.5.0-alpha.1.en.md). This release
does not change the cryptographic format or CLI; it focuses on memory, supply chain and
a starting point for side-channel measurement.

#### Memory

- `src/mem.rs`: page-aligned 64 KiB `LockedBuffer`; best-effort `mlock`/`VirtualLock`
  for short-lived chunk plaintext and identity-secret serialization. If locking is
  refused, the buffer is still `zeroize`d; 3 new unit tests.
- Coverage limit: long-lived key objects, Argon2id memory, core dumps, hibernation and
  cold-boot attacks are not covered.

#### Supply chain

- `deny.toml` + `cargo deny check`: RustSec advisories, license allow-list, bans and
  source policy. A separate CI `deny` job (`cargo-deny-action@v2.1.5`).
- Added the `dudect-bencher` dev dependency; regenerated `sbom.cdx.json`.

#### Side channel

- `examples/timing_probe.rs`: exploratory DudeCT probe for X25519 scalar-bit and
  ML-KEM-768 valid/invalid ciphertext classes. Single local run; not a constant-time
  proof.
- Test count: **34 on Windows**, **35 on Unix**.

### [v0.4.0-alpha.1] (Gumball Watterson) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.4.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.4.0-alpha.1.en.md). This release
does not change the cryptographic format, identity format or CLI; it focuses on
documentation, SBOM and a file-permission regression.

#### Documentation

- English counterparts for all Turkish documents were added (`*.en.md`) and a language
  switch was added to every document pair. Coverage includes README, security, threat
  model, architecture, format, roadmap, release notes, Sable Lab, research and
  verification notes.
- Links in English documents now point to English counterparts; README (English) and
  README.tr.md were already a pair.
- Bilingual v2 container diagrams were added to the READMEs:
  `docs/assets/sable-container-v2.en.svg` and `docs/assets/sable-container-v2.tr.svg`.

#### Supply chain

- `scripts/generate_sbom.py`: generates a CycloneDX 1.5 SBOM from Cargo metadata.
- `sbom.cdx.json`: the SBOM snapshot generated for v0.4.
- CI generates the SBOM and uploads it as an artifact; the test/audit steps remain.
- `cargo deny`, signed releases and reproducible builds are still absent.

#### Tests

- Added a test verifying that `.sdrk` stays `0600` on Unix
  (`tests/roundtrip.rs`, `#[cfg(unix)]`); Windows ACL hardening is still absent.
- Test count is **31 on Windows** and **32 on Unix** (one Unix-only permission test).

### [v0.3.0-alpha.1] (Dexter) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.3.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.3.0-alpha.1.en.md). This release does not
introduce a new user feature; it strengthens testing, verification, robustness, and CI
infrastructure.

#### Verification

- **NIST ACVP vector tests:** `tests/acvp.rs`, **115 cases** filtered from the official
  `usnistgov/ACVP-Server` commit `c719d09ba78c58c8a2083f0967c23fafb2e088bc` internal
  projection data: ML-KEM-768 keyGen/encapsulation/decapsulation (60) and ML-DSA-65
  keyGen/deterministic sigGen/sigVer (55).
- Vector files: `tests/vectors/ml_kem_768_acvp.json` and
  `tests/vectors/ml_dsa_65_acvp.json`; source, filters, and SHA-256 digests are
  in `tests/vectors/README.md`.
- Added the `deterministic` feature for `ml-kem` (KAT API; runtime RNG behavior is
  unchanged) and the `serde_json` dev dependency for testing purposes.

#### Robustness and fuzzing

- `tests/robustness.rs`: no-panic tests with 1500 mutated signed containers, 600 random
  byte inputs, and 2000 malformed public-key strings.
- `fuzz/`: libFuzzer/cargo-fuzz targets `inspect`, `decrypt`, and `public_keys`; a manual
  smoke workflow in `.github/workflows/fuzz.yml`.
- Note: In this Windows GNU development environment, a long local fuzz campaign was not
  run due to the `cargo-fuzz`/libfuzzer-sys linking limitation; deterministic robustness
  tests and the target build/CI path were added.

#### Security / dependency

- Due to RustSec `RUSTSEC-2026-0620` (curve25519-dalek AVX-512 backend scalar
  multiplication bug), `ed25519-dalek 2.2.0 → 3.0.0`, `x25519-dalek 2.0.1 → 3.0.0`, and
  `curve25519-dalek 4.1.3 → 5.1.0` were upgraded. Although the X25519 x-only
  multiplication is not affected, the entire dependency tree was moved to the patched
  version.

#### CI / supply chain

- `.github/workflows/ci.yml`: fmt, clippy, production + lab tests, documentation tests,
  release build, and RustSec `audit-check`.
- `.github/workflows/fuzz.yml`: nightly + cargo-fuzz smoke workflow.
- Test count **31**: 7 unit + 5 ACVP + 4 CLI + 2 robustness + 9 end-to-end +
  3 signed container + 1 documentation.

#### Documentation

- README (English/Turkish), ARCHITECTURE, ROADMAP, SECURITY, THREAT_MODEL, and the new
  `RELEASE_NOTES_v0.3.0-alpha.1.en.md` were updated.
- `fuzz/README.md`, `tests/vectors/README.md` added.

### [v0.2.0-alpha.1] (Samurai Jack) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.2.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.2.0-alpha.1.en.md). This release
brings a hybrid sender signature to the production side and an SL-128 v0.2 round-constant
fix to the lab side.

#### Security / cryptography

- **v2 signed container:** Ed25519 (RFC 8032) + ML-DSA-65 (FIPS 204) hybrid sender
  signature. After the last chunk comes a 5365-byte signature footer (`SBSL`); the
  SHA-512 transcript covers the header, all chunk frames, and the signature public keys.
  Success is not returned until both signatures are verified (`Error::Signature`).
- **v2 identity / `.sigpub`:** `keygen` now also generates Ed25519 + ML-DSA-65 keys.
  The secret identity file is 2562 bytes in v2 (Ed25519 + ML-DSA seeds); the public
  signature key `.sigpub` is 1984 bytes (`sable-sign-pub-v1:`). v1 identity files can be
  read but contain no signature key; v1 containers remain readable.
- **CLI:** `encrypt --sign <sdrk>` produces a signed v2 container; `decrypt --from <sigpub>`
  requires the signature and the expected sender; `identity <sigpub>` shows the signature
  fingerprint.
- **Dependencies:** `ml-dsa 0.1.3` (RustCrypto; not independently audited), `ed25519-dalek
  2.2.0`. The `ml-dsa` README states that there has been no audit.
- **Tests:** 7 unit + 9 integration + 3 signed container + 4 CLI + 1 documentation =
  **24 tests**. Signature, footer, partial/wrong key, truncation, and v1 compatibility are
  covered.

#### Sable Lab — SL-128 v0.2

- The **RC(4)=RC(39)=0x0747f649** round-constant repetition found in v0.1 was eliminated.
  The new SplitMix64-based RC generator is unique and nonzero for all 68/68 constants;
  other design elements (32 rounds, GFN, F, key_mix_pass) are unchanged.
- New KAT file `lab/vectors/sl128_v0.2.txt` (9 vectors; Rust + independent Python 9/9).
  The v0.1 KAT file remains in the archive; the v0.2 reference does not validate the old
  values.
- Re-measured in v0.2: survey (plaintext avalanche 64.232/128, effect matrix mean
  0.4999), F probe, CASCADA 2-round candidate (weight estimate 7, empirical 705/100000),
  linear (2–8 rounds |corr| ≤0.01296), integral (balanced only in rounds 1–4), RX, and
  key-schedule probes. v0.2 note: `lab/docs/ANALYSIS_v0.2.md`; v0.1 `ANALYSIS.md` was
  marked as a historical record. No 3+ round searches or other advanced analyses were
  performed for v0.2.
- Rust lab tests **14/14**; `cargo clippy -D warnings` and fmt clean.

#### Documentation

- `docs/FORMAT.md` v1/v2, `ARCHITECTURE.md`, `THREAT_MODEL.md`, `ROADMAP.md`,
  `README.md`, `SECURITY.md`, `lab/docs/DESIGN.md`, and `lab/README.md` were updated.
- New: `lab/docs/ANALYSIS_v0.2.md`, `RELEASE_NOTES_v0.2.0-alpha.1.en.md`,
  `src/signing.rs`, `tests/signing.rs`, `lab/vectors/sl128_v0.2.txt`.
- README was simplified and made bilingual: `README.md` (English) and
  `README.tr.md` (Turkish). Meta-documents carrying naming, old plan, and process
  details were removed.

### [v0.1.0-alpha.1] (Finn the Human) — 2026-12-20

**First ALPHA release — no independent audit, do not use in production.** Detailed
release notes: [RELEASE_NOTES_v0.1.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.1.0-alpha.1.en.md).
This release contains the Sable core (hybrid PQC file-encryption MVP) and the Sable Lab
research line (SL-128 v0.1) together.

#### Added

- [lab/docs/LITERATURE.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/LITERATURE.en.md): sourced literature synthesis,
  attack/defense table, and SL-128 evaluation.
- [lab/docs/research/](https://github.com/Edipcm-hash/sable-lab/tree/main/docs/research/): four focused sourced notes (GFN, ARX
  cryptanalysis, key schedule/design, advanced attacks).
- `sl128 survey`: multi-sample avalanche, round average, and 128×128-bit effect matrix.
- `lab/analysis/`: `f_probe.py`, `verify_trail.py`, `rx_empirical.py`,
  `cascada_sl128.py`, `cascada_targeted.py`, `cascada_rx_probe.py`, and setup notes.
- New integration test: checks that the bit-effect matrix is balanced (13 tests total).

#### Findings (research; not a security claim)

- Across 32 random keys/blocks, the mean plaintext avalanche is 63.893/128; the mean
  bit-effect matrix is 0.5000 (consistent with random Binom(64, 0.5)).
- For F, the `Δx=0x80000000 → 0x80c488c0` differential has p≈0.006–0.009 (the same for 9
  keys); F is non-injective (collision examples were found).
- CASCADA 2-round candidate with weight **estimate** 7:
  `(80000000,0,0,0) → (0,0,80000000,80c488c0)`; confirmed with empirical p≈0.00777. It is
  not an attack on 32 rounds.
- Empirical RX scan (fixed key, α=0, rounds 1–3) showed no signal in this sample.
- The 3-round candidate (weight estimate 26.313) later gave 0 matches in 2^32 samples →
  could not be verified. Details are in the "Alpha preparation / second phase" section
  below and in [lab/docs/ANALYSIS.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/ANALYSIS.en.md) §7–§8.
- `scripts/build.ps1` puts TEMP/TMP under `target\tmp` for tests (an environment fix for
  a D:\Temp access error on this machine).

#### Alpha preparation / second phase

- Package version `0.1.0-alpha.1`; the CLI warning takes its version from `CARGO_PKG_VERSION`.
- Lab second wave: `linear_probe.py`, `key_schedule_probe.py`,
  `sl128/examples/integral_probe.rs`, `sl128/examples/trail_verify.rs`.
- New research notes: `linear-cryptanalysis.md`, `integral-algebraic.md`,
  `related-key-followup.md`, `independent-verification.md`.
- Empirical linear scan: single-bit correlations at 2–8 rounds are at noise level in 100k
  samples; 64 structural correlations at 1 round.
- Empirical integral: with 16-bit/20-bit subspaces, non-constant balanced words only up to
  4 rounds; none at 5–10 rounds.
- Key schedule: `key_mix_pass` is invertible (2000/2000); the **RC(4)=RC(39)=0x0747f649**
  constant repetition was found (v0.2 candidate fix; a known defect in this release).
- The 3-round CASCADA candidate (weight estimate 26.313) gave 0 matches in 2^32 samples
  with `trail_verify` → could not be verified. The 2-round candidate had been verified
  with p≈0.00777.
- The CASCADA "optimal" interpretation was corrected (model error ≈7.94>0): weights are
  reported as a "found candidate"; full 8-hex-digit validation was added to the
  input-difference decomposition.
- Production: `Zeroizing` for plaintext buffers on encryption/decryption error paths;
  documentation for `--force` output replacement and header error types was corrected;
  `scripts/build.ps1` gained a `-DenyWarnings` switch.
- Independent verification report: `lab/docs/research/independent-verification.md`.

### [0.1.0] (Finn the Human) — 2026-12-19

First MVP. **No independent audit; do not use in production.**

#### Added

- The product name **Sable** and the v0.1.0 MVP scope were established.
- Hybrid key encapsulation: X25519 + ML-KEM-768 (FIPS 203), HKDF-SHA-256 combiner.
- 64 KiB chunked streaming encryption with AES-256-GCM; header, chunk counter, and
  last-chunk flag in the AAD; reordering/replay/truncation/insertion are rejected.
- Multi-recipient container: a fresh ephemeral X25519 key and ML-KEM encapsulation per
  recipient; the CEK is 32 B random and wrapped for each recipient with AES-256-GCM.
- Password-protected identity file `.sdrk`: Argon2id (default 19 MiB, t=2, p=1) +
  AES-256-GCM; portable public-key string `.sdrpub` (`sable-pub-v1:<hex>`).
- Rust library `sable` and CLI: `keygen`, `identity`, `encrypt`, `decrypt`, `inspect`.
- Output via a temporary file; output is not published on a failed decryption; by default
  an existing output is not overwritten (`--force` is required). On the `--force` path the
  old output is removed first; this path is not fully atomic.
- `zeroize` for secret material; `#![forbid(unsafe_code)]` in the library.
- Documentation: README, ARCHITECTURE, FORMAT, THREAT_MODEL, ROADMAP, SECURITY, ADRs.
- Tests: 18 tests (5 unit, 9 integration, 3 CLI, 1 documentation test).

#### Known limitations

- There is no sender signature (ML-DSA).
- No metadata privacy, forward secrecy, HSM/TPM, or Windows ACL hardening.
- No official KAT/ACVP, fuzzing, side-channel measurement, or independent audit.
- Format v1 is experimental.

---

<a id="turkce"></a>

## Türkçe

Bu proje sürüm numaralarında [Semantic Versioning](https://semver.org/) yaklaşımını
izlemeyi hedefler. Beta / Experimental etiketi sürdükçe biçim ve API uyumluluğu garanti
edilmez.

### [v2.6.0] Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü) — özellik — 2026-12-28

- **Eşikli kurtarma paylaşımları:** yeni `sable recovery-split` ve `sable recovery-combine`,
  bir kimlik parolasını GF(256) üzerinde Shamir gizli paylaşımıyla 2–32 paylaşım
  dosyasına böler (eşik 2 veya daha büyük); depo içi uygulama, yeni bağımlılık yok.
  Herhangi eşik sayıda paylaşım parolayı yeniden oluşturur; paylaşımlarda parola hash'i,
  checksum veya doğrulayıcı olmadığı için daha azı bilgi vermez. `recovery-combine`,
  yeniden oluşturulan parolayı aynı `.sdrk` dosyasını açarak doğrular ve ancak bundan
  sonra özel bir çıktı dosyasına yazar. Paylaşım dosyaları rastgele set kimliği ve açık
  alıcı kimliği taşır; sıkı ayrıştırma bilinmeyen/yinelenen alanları, kanonik olmayan
  kodlamaları, tutarsız uzunlukları ve bozuk veriyi reddeder; paylaşımlar ve çıktı
  atomik olarak, yalnız sahibinin erişebileceği izinlerle yazılır (Unix `0600`, Windows
  kısıtlı ACL). Bu çevrimdışı bir kurtarma yardımcısıdır; kurtarma veya escrow servisi
  değildir: `.sdrk` ve en az `k` paylaşım gerekir; paylaşım yenileme/yeniden paylaştırma
  veya iptali, doğrulanabilir paylaşım veya hile tespiti yoktur; kurcalama yalnız `.sdrk`
  kontrolünde tespit edilir ve `sable passwd` mevcut paylaşımları geçersiz kılar.
  Donanım koruması yoktur; GF(256) kodu depo içindedir ve denetlenmemiştir. Beş birim ve
  iki CLI testi eklendi; isteğe bağlı `scripts/check_recovery.py`, GF(256) Shamir
  interpolasyonunu bağımsız olarak yeniden uygular ve CI'da 21 PASS, 0 failure bildirir.
  SBOM 255 bileşen / 256 düğüm olarak kaldı; Sable v1/v2 biçimleri ve JSON değişmedi.
  v2.6.0'da yayınlandı.

### [v2.5.0] Beta / Experimental (Killer Frost — OpenPGP Simetrik Mesaj Sürümü) — özellik — 2026-12-28

- **OpenPGP parola tabanlı (simetrik) mesajlar:** `sable openpgp-encrypt --symmetric`
  SKESK v4 + SEIPD v1 (AES-256) mesajları yazar ve S2K yinelemeli-tuzlu SHA-256'dır
  (**Argon2 değil, bellek-sert değil**); mesaj parolası
  `--message-passphrase-file` / `--message-passphrase` ile (ya da `--sign-key` yoksa
  `--passphrase*` ile) verilir ve `--symmetric` ile `--recipient` birlikte kullanılamaz.
  `--sign-key` imzala-sonra-şifrele OpenPGP imzası ekler; imza anahtarı parolası
  `--passphrase*` üzerinde kalır, böylece parola korumalı imza anahtarı ve ayrı bir
  mesaj parolası birlikte kullanılabilir. `sable openpgp-decrypt --symmetric` parola
  mesajlarını (ikili/zırhlı, sıkıştırılmış) `--passphrase-file` / `--passphrase` ile
  açar; `--verify-key` gömülü imzayı zorunlu kılıp doğrular; yanlış parola, kurcalanmış
  şifreli metin, yanlış sertifika ve imzasız/eksik imza çıktısız reddedilir. GnuPG 2.4.9
  ile iki yönlü, imzasız ve imzalı, ikili ve zırhlı birlikte çalışabilirlik test edildi;
  interop betiği artık 81 PASS, 0 failure bildirir. Argon2 S2K, OpenPGP AEAD/SEIPD v2,
  karışık simetrik+alıcı mesajları, güven ağı/iptal politikası, çoklu imzalayan,
  clearsigned düz metin çıkarımı, akıllı kart/gpg-agent veya RFC 9980 PQ hâlâ yoktur.
  Yeni bağımlılık yok; Sable v1/v2 biçimleri ve mevcut CLI JSON alan kümeleri değişmedi.
  İki CLI testi eklendi (99 Windows / 101 Unix all-targets ve bir doctest) ve README demo
  GIF'i yenilendi. v2.5.0'da yayınlandı.

### [v2.4.0] Beta / Experimental (Jericho — OpenPGP İmzalama ve Provenance Sürümü) — özellik — 2026-12-28

- **OpenPGP imzalama:** yeni `sable openpgp-sign`, açıkça verilen bir gizli anahtarla
  SHA-256 kullanarak ayrık (ikili veya `--armor`), clearsigned ve yalnız imzalı OpenPGP
  mesajları üretir. OpenPGP anahtar bayraklarına göre imzalama alt anahtarları tercih
  edilir, birincil anahtara geri düşülür; parola korumalı anahtarlar
  `--passphrase-file` / `--passphrase` ile çalışır.
  `sable openpgp-encrypt --sign-key <SECRET_KEY>` şifrelemeden önce bir OpenPGP imzası
  ekler. GnuPG 2.4.9 Sable imzalarını
  ayrık, clearsigned ve yalnız imzalı kiplerde doğrular; buna RSA anahtarı ve parola
  korumalı anahtar da dahildir; imzalı+şifreli mesajları da (ikili, zırhlı ve korumalı
  imza anahtarıyla) çözer ve doğrular. Eksik/yanlış parola ve kurcalanmış veri çıktısız
  reddedilir. Sable'da hâlâ güven ağı, iptal/son kullanma politikası, RFC 9980 PQ veya
  clearsigned düz metin çıkarımı yoktur. v2.4.0'da yayınlandı.

- **Build-time SLSA provenance:** dört sürüm paketi build workflow'u
  (`platform-build.yml`, `linux-arm64.yml`, `windows-arm64.yml`, `macos-v230.yml`)
  paketlemeden sonra ve yüklemeden önce `actions/attest-build-provenance` v3.2.0
  çağırır. Ortaya çıkan SLSA provenance v1 attestation'ları paketlenen dosyaları build
  workflow'una, kaynak commit/ref'ine ve workflow run'ına bağlar. `0f4a82a` commit'inde
  altı hedef etiketini kapsayan yedi CI-derlenen ZIP'in tümü `gh attestation verify` ile
  doğrulandı (Linux x86_64 GNU, macOS native, Windows x86_64 MSVC, Linux ARM64, Windows
  ARM64, macOS Intel; macOS native iki workflow tarafından da derlendi); ilk macOS denemesi GitHub macOS arm64 runner tahsis edemediği için iptal
  edildi, yeniden deneme başarılı oldu. Yerelde derlenen Windows GNU paketi ve birleşik
  sürüm dosyaları sürüm dosyası attestation'ı olarak kalır. SLSA seviye iddiası,
  reproducible-build kanıtı, kod imzalama veya notarization yoktur. v2.4.0'da
  yayınlandı.

### [v2.3.0] Beta / Experimental (Blue Beetle — Anahtar Yönetimi ve Birlikte Çalışabilirlik Sürümü) — özellik — 2026-12-28

- **`sable passwd`:** kimliğin parolasını aynı anahtarlar ve açık parmak izleri
  korunarak yerinde değiştirir; yeni salt/Argon2id parametreleriyle yeniden mühürler,
  özel geçici dosyayla atomik yazar, yanlış eski parolada dosyayı değiştirmez;
  entegrasyon testleri eklendi. Mevcut `encrypt`/`decrypt` araçlarıyla escrow/kurtarma
  runbook'u eklendi; parola kurtarma veya KMS/HSM yok.
- **age v1 köprüsü genişletildi:** yerel **scrypt parola** (`--passphrase`,
  `--passphrase-file`, `--work-factor` varsayılan 18 / kabul 10–22) ve **OpenSSH
  `ssh-ed25519`** (`--ssh-key`) alıcıları, karışık alıcılı dosyalar için tekrarlanabilir
  `--age-identity` (parolasız OpenSSH Ed25519 gizli anahtarları dahil) ve **sıkı ASCII
  armor** (`age-encrypt --armor`; `age-decrypt` armorlu girdiyi otomatik algılar). Başlık
  ayrıştırıcısı artık genel ve sıkı: büyük/küçük harf duyarlı stanza türleri, kanonik
  padsiz Base64 argümanları, tam 64 sütunluk gövde satırları, çok satırlı gövdeler,
  scrypt yalnız tek stanza olmalı, work factor >22 reddedilir, düşük mertebeli X25519
  iptal eder. age 1.4.0 ile iki yönde 0/1/65535/65536/65537/131077 bayt ve karışık
  alıcılar ve armorlu dosyalarla doğrulandı; C2SP/CCTV age testkit desteklenen
  kapsamı **128 geçti, 0 başarısız** (19 hibrit PQ vektörü atlandı); isteğe bağlı
  `scripts/check_age_testkit.py`. Hâlâ `age1pq1`, `ssh-rsa`, plugin veya RFC 9980
  kuantum sonrası OpenPGP yok. Yeni bağımlılık: `scrypt` 0.12.0.
- **Yerel OpenPGP köprüsü (klasik açık anahtarlı şifreleme):** rpgp (`pgp` 0.23.1)
  kullanan `sable openpgp-encrypt` ve `sable openpgp-decrypt`: AES-256 ile SEIPD v1,
  anahtar bayraklarıyla seçilen bir veya daha fazla sertifika, ikili veya `--armor`
  çıktı, akış, parola korumalı OpenPGP gizli anahtarları, tekrarlanabilir
  `--recipient`/`--key`, ZIP/ZLIB/BZIP2 açma ve gömülü imza doğrulanmadıysa açık uyarı.
  Yerelde GnuPG 2.4.9 ile iki yönde doğrulandı (sınır boyutları, RSA-2048
  ve Ed25519+cv25519 anahtarları, çoklu alıcı/anahtar, sıkıştırma, armor,
  imzalı+şifreli, kurcalama/yanlış anahtar reddi); isteğe bağlı
  `scripts/check_openpgp_interop.py` CI'da koşar. OpenPGP imzalama, yalnız
  simetrik mesajlar, akıllı kart/gpg-agent, RFC 9980 PQC ve güven motoru yoktur.
  İlan edilen MSRV **Rust 1.91**'e yükseltildi (zaten gereken bağımlılıklarla uyumlu);
  `cargo deny` izin listesine yeni bağımlılık ağacı için izin verici `Zlib` ve
  `bzip2-1.0.6` eklendi.
- **TPM 2.0 mühürlü parola (isteğe bağlı, Windows/Linux):** `sable tpm-seal`, bir
  kimlik parolasını `hardwareseal` 0.1.1 ile yerel TPM'e mühürler ve
  `--passphrase-file` kabul edilen her yerde kullanılabilen sürümlü, özel bir metin
  dosyası yazar (yalnız donanım varlığı; PIN/biyometrik/PCR politikası yok; en fazla
  64 baytlık parola; etiket alıcı kimliğinden türetilir; sıkı biçim ayrıştırma ve
  başarısız olursa açmayan unseal). Windows TPM 2.0 makinesinde yerelde doğrulandı:
  `scripts/check_tpm.py` 12/12 (mühürle/çöz, kurcalama, yanlış kimlik, `passwd`
  rotasyonu, yeniden mühürleme); bloklayan CI'da değil (barındırılan runner'larda
  genellikle TPM yok). Donanım destekli Sable anahtarları değil; KMS/HSM/ssh-agent yok.
  `hardwareseal` eski bir RustCrypto nesli getirir (belgelenmiş `cargo deny` yinelenen
  sürüm istisnaları); ilan edilen MSRV bu nedenle **Rust 1.91**'dir.
- **OpenPGP gömülü imza doğrulaması:** `sable openpgp-decrypt --verify-key <CERT>`
  (tekrarlanabilir) artık gömülü imzanın verilen sertifikalardan en az birinin birincil
  anahtarı veya imzalama alt anahtarıyla doğrulanmasını zorunlu kılar; imzasız veya
  yanlış anahtarlı mesajlar çıktısız başarısız olur, seçenek verilmezse önceki
  uyararak-çözme davranışı korunur. GnuPG 2.4.9 imzalı+şifreli mesajlarla doğrulandı
  (doğru, yanlış ve imzasız). OpenPGP imzalama, güven ağı/iptal politikası ve RFC 9980
  PQ hâlâ desteklenmez.
- **OpenPGP bağımsız doğrulama:** yeni `sable openpgp-verify`, yalnız imzalı OpenPGP
  mesajlarını (ikili veya armorlu; `-o` gömülü düz metni yazar), clearsigned mesajları
  (yalnız doğrulama) ve ayrık imzaları (`--signature <SIG>`, girdi veri dosyasıdır)
  açık `--key` sertifikalarına karşı doğrular; birincil anahtarlar ve imzalama alt
  anahtarları denenir. Yanlış sertifikalar, kurcalanmış veri, şifreli girdiler ve
  clearsigned `--output` reddedilir. GnuPG 2.4.9 ayrık/yalnız-imzalı/clearsigned
  mesajlarla doğrulandı. İmzalama, güven ağı veya RFC 9980 PQ yoktur.

### [v2.2.0] Beta / Experimental (Nightwing — Paralel Akış ve age Köprüsü Sürümü) — özellik — 2026-12-28

- **Paralel sınırlı parça akışı** (`rayon`): aynı 64 KiB tel biçimi, nonce/AAD sırası;
  en fazla 8 worker, parti başına worker başına bir parça; `SABLE_THREADS` ve
  `SABLE_BATCH_CHUNKS` ayar kolları; parti hâlinde çıktı yazımı. Testler/known-answer
  geçti; 32 MiB Job Object bellek testi geçti (tepe 7.4 / 24.2 MiB).
- **`sable rekey`:** konteyneri çözüp doğrular ve yeni Sable veya SSH alıcıları için taze
  CEK/dosya kimliği/nonce önekiyle yeniden şifreler. İmzalı v2 girdi `--sign` ister
  (veya açık `--allow-unsigned`); `--from`/`--trusted` eski göndereni sabitler;
  `--sign-passphrase-file`, `--armor`, `--force` desteklenir; geçici düz metin hem
  başarıda hem hatada silinir. Entegrasyon testleri eklendi.
- **Sürüm provenance'ı:** `.github/workflows/attest-release.yml` sürüm dosyaları için
  GitHub/Sigstore SLSA v1 build-provenance attestation'ı üretir; run `52189017031`
  v2.1.1'in 16 varlığını onayladı ve `gh attestation verify` geçti. Bu kod imzalama,
  notarization veya binary'lerin build-time attestation'ı değildir (bkz.
  docs/PROVENANCE.md).
- **Yerel age v1 klasik X25519 köprüsü:** `sable age-encrypt` ve `sable age-decrypt`,
  `age1…` / `AGE-SECRET-KEY-1…` alıcıları için sıradan age v1 dosyalarını okuyup yazar
  (X25519 + ChaCha20-Poly1305 STREAM). age 1.4.0 ile iki yönde 0/1/65535/65536/65537/
  131077 bayt ve çoklu alıcı için karşılaştırıldı. `age1pq1` PQ alıcıları, scrypt, SSH
  alıcıları, plugin'ler, armor ve OpenPGP açıkça desteklenmez; age dosyalarında Sable
  gönderen imzası yoktur. Bkz. docs/AGE_INTEROP.md.

### [v2.1.1] Beta / Experimental (Bumblebee — Windows ARM64 ve bağımlılık tazeleme) — yama — 2026-12-28

- `field-offset 0.3.7` crates.io'da yanked oldu; kilit artık `field-offset 0.3.8`
  (`windows-acl` üzerinden). CI'daki `cargo-deny` yeniden geçiyor. Güvenlik duyurusu
  yok; bu bir yanked-sürüm bağımlılık tazelemesidir.
- Windows ARM64 (`aarch64-pc-windows-msvc`) native ZIP'i eklendi; `windows-11-arm`
  üzerinde derlendi (run `52183280964`, Test Me v11). `install.ps1` x64/ARM64 otomatik
  seçer; installer CI'sı Windows x64 ve ARM64'ü kapsar.
- `[package.metadata.binstall]` altı hedef için eklendi; `cargo binstall sable-cli`
  derlemek yerine release ZIP'ini kullanabilir.
- Homebrew tap'in macOS 15 Apple Silicon kurulumu geçti (run `52183004600`);
  `install.sh` smoke Linux x86_64/ARM64 ve macOS Apple Silicon/Intel'i kapsar.
- Cargo `2.1.1`; Test Me v11 `2.1.1` bekler; kontrollü binary `9e36cce3…` (1.922.560 B);
  SBOM 142/143. Tel veya CLI seçeneği değişmedi.

### [v2.1.0] Beta / Experimental (Bumblebee — SSH Klasik Alıcı Sürümü) — özellik — 2026-12-27

- SSH Ed25519 alıcıları eklendi: `encrypt -R/--ssh-recipient <ssh-ed25519.pub>` ve
  `decrypt --ssh-key <OpenSSH gizli anahtarı>` (şifreli anahtarlar parolayla).
- Yeni suite 2 (`X25519-SSH`) **classical-only: X25519, ML-KEM yok, ileri gizlilik yok**;
  CLI, README, FORMAT §3.2 ve SSH_KEYS belgeleri bunu açıkça yazar. Gönderen `--sign`
  hibrit Ed25519 + ML-DSA-65 kalır. Sable ve SSH alıcıları tek konteynerde
  karıştırılamaz; RSA/ECDSA/sertifika anahtarları reddedilir.
- `ssh-key 0.7.1` (`ed25519` + `encryption`) eklendi; SBOM 142 bileşen / 143 düğüm.
- Aynı v2.1.0 sürümüne cross derlenmiş Linux ARM64 (`aarch64-unknown-linux-gnu`) ZIP'i
  eklendi; Test Me v11 QEMU altında koşar, `install.sh` aarch64'te onu seçer.
- `macos-15` üzerinde cross derlenip Rosetta altında duman/Test Me testinden geçen macOS
  Intel (`x86_64-apple-darwin`) ZIP'i eklendi; `install.sh` `Darwin:x86_64` seçer.
- v2.1.0 fuzz kampanyası: 120 sn/hedef × 7 hedef Ubuntu + Windows (run `52119427857`) ve
  macOS-15'te (run `52123744570`) geçti; macos-latest kuyruğu iptal edildi.
- **`sable-cli` 2.1.0 crates.io'ya yayınlandı** (run `52182405473`, e-posta
  doğrulamasından sonra); crates.io'dan `cargo install sable-cli --version 2.1.0`
  kurulumu `sable 2.1.0 (Beta / Experimental)` verdi. `cargo install sable` başka bir
  crate'tir; `cargo binstall sable-cli` ayrıca denenmedi.
- `scripts/bench_v21.py` ve BENCHMARK §1b eklendi: hibrit vs SSH klasik, imzasız vs
  imzalı, 64/128 MiB medyanları (tek makine; age karşılaştırması veya primitif benchmark değil).
- BENCHMARK §1c: taze v2.1.0 vs age 1.4.0 ölçümü (64/128/1024 MiB, 3 koşu medyanı);
  Sable şifrelemede age'in %73–79'u, çözmede %61–77'si; %80 hedefi hâlâ karşılanmıyor.
- Cargo `2.1.0`; Test Me v11 `2.1.0` bekler; kontrollü binary `f505ad50…`
  (1.922.560 B); 71 Windows / 73 Unix Rust testi (2 SSH birim testi eklenir).

### [v2.0.1] Beta / Experimental (Terra — ASCII Armor düzeltmesi) — yama — 2026-12-27

- Süreç TEMP dizini kullanılamayan/yazılamayan sistemlerde ASCII armor okuyucuları için
  düzeltme: çözülen geçici konteyner armor girdisinin dizininde oluşturulur (bu
  başarısız olursa sistem temp dizinine düşer).
- Cargo sürümü `2.0.1`; Test Me v11 `2.0.1` bekler; kontrollü binary `15a6646d…`
  (1.636.864 B). v2.0.0'a göre tel, CLI seçeneği veya JSON alanı değişmedi.

### [v2.0.0] Beta / Experimental (Terra — Dağıtım ve ASCII Armor Sürümü) — dağıtım — 2026-12-27

- Odak ve dağıtım sürümü. Güncel belgeler ve binary'de **Format-Frozen, Unaudited**
  etiketi **Beta / Experimental** lehine kaldırıldı; v2.x'te biçimler değişebilir. Bu
  sürümde tel v1/v2 konteynerleri ve mevcut JSON alan kümeleri değişmez. Cargo paketi
  `sable-cli` (binary `sable`) sürüm `2.0.0`; Test Me v11 `2.0.0` bekler; kontrollü
  binary `55af2ed3…` (1.636.352 B). v1.0–v1.9 sürüm notları tarihsel Format-Frozen
  etiketini korur.
- ASCII armor eklendi: `encrypt --armor` PEM benzeri Base64 blok yazar
  (`-----BEGIN SABLE MESSAGE-----` … `-----END SABLE MESSAGE-----`); `decrypt`,
  `verify` ve `inspect` armor'u otomatik algılar. İki armor birim testi; 69 Windows /
  71 Unix Rust testi.
- README, Sable'ın ne olduğu, hangi sorunu çözdüğü ve 30 saniyelik kurulum/hızlı
  başlangıç etrafında yeniden yazıldı; test/ACVP/sürüm geçmişi `docs/STATUS(.en).md`
  altına taşındı. `WHY_SABLE`, `STORY`, `INSTALL`, `SSH_KEYS` ve 15 saniyelik demo
  GIF/cast eklendi; tüm katkıda bulunan takma adları README ana sayfasında görünür.
- `publish = false` kaldırıldı; paket `sable-cli` olarak adlandırıldı (crates.io
  `sable` ilgisiz bir oyun motoru; `[[bin]] name = "sable"` değişmedi). crates.io
  yayını hazırlandı ancak tamamlanmadı — registry token'ı yok. `install.sh` ve
  `install.ps1` eklendi; Homebrew/winget şablonları henüz yayınlanmadı.
- Sable Lab/SL-128 bu depoda değildir ve README/test görsellerinde artık gösterilmez;
  yalnız standart primitifler kullanılır (X25519, ML-KEM-768, AES-256-GCM, Argon2id,
  Ed25519, ML-DSA-65).
- Doğrudan SSH alıcı desteği (`-R ~/.ssh/id_ed25519.pub`) uygulanmadı: Ed25519 yalnız
  klasik X25519 verebilir, ML-KEM gizli yarısı veremez. Dürüst tasarım seçenekleri
  `docs/SSH_KEYS(.en).md` içindedir.
- SBOM: kök `sable-cli@2.0.0`, 131 bileşen / 132 düğüm. Fuzz kampanyası
  `52090590125` v1.8 bağımlılıklarında koştu; bu sürüm için yeni fuzz koşusu yok.

### [v1.9.0] Format-Frozen, Unaudited (Speedy — Doğrulama ve Prototip Sürümü) — doğrulama — 2026-12-27

- v1.8 sonrası doğrulama/prototip sürümü: tel, kimlik, CLI veya JSON değişikliği yok;
  Cargo `1.9.0`; Test Me v10 `1.9.0` bekler; kontrollü binary `f648236a…`
  (1.605.632 B). CI run `52096025710` artık bloklayıcı Windows reproducibility işiyle
  yeşil; çoklu platform varlıkları sürümle yayınlanır.

- `scripts/bench_memory.py` eklendi: Windows Job Object (32 MiB) ve Linux
  RLIMIT_AS (96 MiB) sınırlı bellek koşuları 256/512 MiB dosyada geçti; tepe
  çalışma kümeleri 6,8/24,7 MiB (Windows), 3,6/22,2 MiB (Linux). 8 MiB sınırı
  çözmeyi beklenen 19 MiB Argon2id tahsisinde durdurdu. Linux en iyi çaba soğuk
  önbellek (`posix_fadvise DONTNEED`) 256,4/197,2 MiB/s ölçüldü; Windows soğuk
  önbellek koşulmadı.
- `scripts/bench_pqfe.py` eklendi; pqfe 1.7.1 parola konteyneri (Argon2id)
  64/128/1024 MiB'ta 318,2/446,5/772,0 MiB/s şifreleme, 305,5/443,6/745,2 MiB/s
  çözme; tek 10 GiB koşu 1.085,7/1.108,7 MiB/s. Bu genel anahtarlı alıcı zarfı
  değil, parola yoludur.
- Tkinter GUI prototipi eklendi (`scripts/sable_gui.py`,
  `docs/GUI_PROTOTYPE(.en).md`): anahtar üret, şifrele, çöz, doğrula; parola özel
  geçici dosyayla (POSIX 0600 / Windows kullanıcı ACL'si); denetlenmedi ve
  paketlenmiyor. Ekran dışı anahtar→şifrele→çöz duman testi geçti.
- 180 sn/hedef × 7 hedef × 3 OS fuzz kampanyası geçiş yapılmış bağımlılıklarla
  yeniden koşuldu; `52090590125` Ubuntu, Windows ve macOS'ta geçti.
- Hosted Windows reproducibility farkının kök nedeni: 24 farklı bayt (PE
  TimeDateStamp, üç tekrarlanan zaman damgası, RSDS PDB GUID) varsayılan MSVC-host
  toolchain'in windows-gnu hedeflemesinden geliyordu. GNU-host Rust 1.100.0 sabitlemek
  iki hosted derlemeyi bayt-özdeş yaptı (`6d62866a…`, run `52094140380`); iş artık
  bloklayıcı. Hosted ve yerel hash'lerin eşitliği iddia edilmez.

### [v1.8.0] Format-Frozen, Unaudited (Kid Flash — Bağımlılık Geçişi) — bağımlılıklar — 2026-12-27

- v1.7 sonrası bağımlılık geçişi sürümü: tel, kimlik, CLI veya JSON değişikliği yok;
  v3 ertelenmiş kalır. Cargo sürümü `1.8.0`; Test Me v9 `1.8.0` bekler; kontrollü
  binary hash'i `d6fe3df8…` (1.605.632 B). Çoklu platform varlıkları sürümle yayınlanır.
- Kripto/RNG bağımlılıkları güncellendi: `rand 0.10.5`, `aes 0.9.4`, `aes-gcm 0.11.1`,
  `argon2 0.6.0`, `ghash 0.6.0`, `polyval 0.7.3`; `Rng`/`TryRng` + `TryCryptoRng`,
  `UnwrapErr` üzerinden `SysRng`, `AeadInOut`/`InOutBuf` ve `From`/`TryFrom`
  nonce/tag dönüşümlerine geçildi.
- Deterministik KAT'ler değişmedi; 66 Rust testi + doküman testi + 115 ACVP + 7 SMT
  geçer; clippy `-D warnings` ve `cargo deny check` atlama uyarısı olmadan geçer.
- SBOM 140 bileşen / 141 düğüm'den **130 bileşen / 131 düğüm**'e küçüldü; eski çift
  sürüm muafiyetleri `deny.toml` ve `fuzz/deny.toml`'dan çıkarıldı.
- Benchmark yenilendi (v1.8, 64/128/1024 MiB ×3 medyan): Sable şifreleme
  908,1/978,0/991,3 MiB/s, çözme 752,3/867,1/1017,0 MiB/s; age şifrelemenin
  %77,7/%77,4/%74,9'u, çözmenin %62,9/%66,0/%74,5'i. Tek koşu 10 GiB
  önbellekli/seyrek: 1.390,4/1.556,3 MiB/s. 1 GiB için %80 hedefi karşılanmadı.
- Bu bağımlılık güncellemesi için yeni fuzz kampanyası koşulmadı; v1.7'deki
  180 sn/hedef × 7 hedef × 3 OS koşusu bundan öncedir.

### [v1.7.0] Format-Frozen, Unaudited (Aqualad — Bakım Sürümü) — bakım — 2026-12-27

- v1.6 sonrası bakım sürümü: tel, kimlik, CLI veya JSON değişikliği yok; v3 ertelenmiş
  kalır. Cargo sürümü `1.7.0`; Test Me v8 `1.7.0` bekler; kontrollü binary hash’i
  `98aaab70…` (1.550.336 B). Çoklu platform varlıkları sürümle birlikte yayınlanır.
- CI: `osv-scan`, geliştirme bağımlılığı `dudect-bencher -> clap 2 -> atty/ansi_term`
  zinciri için gerekçeli ve süreli istisnalarla geçiyor (`osv-scanner.toml`).
- CI: Windows GNU reproducibility işi artık runner'ın LLVM `llvm-dlltool` aracını
  kullanıyor; hem bu hem MSYS2 GNU dlltool hosted runner'da farklı hash üretti, bu
  yüzden iş non-blocking/tanılama olarak kaldı. Yerel kontrollü derleme bayt-özdeş.
- `.github/workflows/platform-build.yml` Linux x86_64, macOS native ve Windows MSVC
  paketlerini üretiyor; v1.7 üç platform paketini Windows GNU arşiviyle birlikte
  yayınlıyor.
- Fuzz: `fuzz/deny.toml` düzeltildi (cargo-deny geçiyor); 180 sn/hedef × 7 hedef ×
  3 OS run `52032046784` başarılı.
- Benchmark: age 1.4.0, fcrypt 0.3.8 ve pqcrypt 0.2.0 (64/128/1024 MiB) ile uçtan
  uca karşılaştırma; Sable age'in ~%39–47'si, %80 hedefi karşılanmadı. Tek
  koşu 10 GiB dört araç ölçeği. Bkz. `docs/BENCHMARK`.
- `CONTRIBUTING.md` / `.tr.md`, issue ve PR şablonları eklendi.
- Yerel bağlantılar, Cargo/SBOM/Test Me sürümleri, Test Me sayı ifadeleri, destek
  tablosu yineleneleri, eski durum ifadeleri ve README hash iddiaları için
  `scripts/check_docs.py` eklendi (CI'da çalışır).
- `docs/KEY_MANAGEMENT.md` / `.en.md` eklendi: anahtar dosyaları, parmak izleri, yerel
  güven deposu, rotasyon, iptal, kurtarma ve sağlanmayanlar (KMS/HSM/TPM/PKI).
- `docs/RELEASE_PROCESS.md` / `.en.md` v1.1'den v1.7'ye getirildi: güncel doğrulama
  adımları, v1.7 varlıkları (imza paketi yok), çoklu platform paketleri, LLVM dlltool
  reproducibility işi.
- Kök Cargo workspace, fuzz workspace ve GitHub Actions için aylık Dependabot
  yapılandırması eklendi; `Cargo.toml` içine depo URL'si eklendi.
- Güven deposu doğrulama, dışa aktarma ve birleştirme/değiştirme içe aktarma için
  `scripts/trust_store.py` eklendi (CI self-test); anahtar yönetimi rehberine işlendi.
- Dependabot GitHub Actions güncellemesi birleştirildi (checkout v7.0.1,
  upload-artifact v7.0.2, osv-scanner v2.8.1). Büyük Cargo güncellemeleri ayrı
  geçişe bırakıldı; gruplu rand 0.10/aes 0.9 PR'ı derlenemedi ve notla kapatıldı.
- CI aynı ref'te eski koşuları iptal eder; fuzz koşuları çalışan kampanyayı iptal
  etmeden sıraya girer. Formal README v1.7 geçerliliğini belirtir.
- `scripts/interop_age.py` eklendi: Sable ile age 1.4 arasında özel geçici düz metin
  üzerinden tek dosya dönüşümü (yerel biçim uyumluluğu değil; OpenPGP/RFC 9980 kapsam
  dışı). INTEROP ve ROADMAP_NEXT belgelerine işlendi.
- CI tüm Python yardımcılarını derler ve interop yardımcısının help yolunu denetler.
- Sable vs age 1.4 CLI karşılaştırmasını tek kullanımlık anahtarlar, rastgele dosyalar
  ve tur doğrulamasıyla yeniden çalıştırmak için `scripts/bench_age.py` eklendi;
  BENCHMARK belgesine işlendi.
- `GetProcessMemoryInfo` ile işletim sistemi bildirimli tepe çalışma kümesi belgelendi:
  1 ve 10 GiB'ta Sable şifreleme 7,1 MiB, çözme 24,8 MiB; age 8,7 MiB. Bellek limiti
  veya soğuk önbellek testi yok.
- Dört CLI aracının tamamı için tek koşu 10 GiB ölçümü tamamlandı (aynı seyrek dosya;
  Sable 663/684 MiB/s, age 1.286/1.382, fcrypt 1.437/1.100, pqcrypt 1.344/1.303).
- Hosted Windows reproducibility işi için hem MSYS2 GNU dlltool hem runner LLVM
  llvm-dlltool denendi; ikisi de farklı hash üretti. İş non-blocking kaldı.
- Ek benchmark satırı için jfcrypt 1.0.0 denendi; mevcut kaynağı Unix fd API'leri
  kullandığından Windows'ta derlenmedi; pqfe gibi ölçülmemiş kaldı.
- GitHub özel güvenlik açığı bildirimi etkinleştirildi ve SECURITY.md/.en.md içinden
  bağlantı verildi.
- Doğrulama, güven deposu, interop, benchmark, SBOM ve sürüm yardımcı betiklerinin
  dizini eklendi: `scripts/README.md` / `.tr.md`.
- `SUPPORT.md` / `.tr.md` ve issue şablonu iletişim bağlantıları eklendi (özel güvenlik
  bildirimi, Test Me, destek kapsamı).
- Katkı rehberleri SUPPORT ve betik dizinine bağlandı.
- v1.2 Buttercup adı notlar, dizin, README ve GitHub sürümünde geri getirildi.
- v1.7 sürüm notları, görseller, Test Me v8 ve çoklu platform sürüm varlıkları eklendi;
  sürüm ifadeleri ve `Cargo.toml` açıklaması `Format-Frozen, Unaudited` olarak güncellendi.

### [v1.6.0] Format-Frozen, Unaudited (Beast Boy — Karar Sürümü) — karar ve kapanış — 2026-12-27

**Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.6 Format-Frozen, Unaudited (Beast Boy — Karar Sürümü)`; git etiketi `v1.6.0`;
Cargo sürümü `1.6.0`. Ayrıntılı notlar: [release-notes/RELEASE_NOTES_v1.6.md](release-notes/RELEASE_NOTES_v1.6.md).

- **v3 kararı kaydedildi** — [docs/V3_DECISION.md](docs/V3_DECISION.md) / [English](docs/V3_DECISION.en.md):
  bu ufukta v3 biçimi yok (metadata gizliliği, key commitment, çok faktörlü alıcı, geri
  oynatma/tazelik, algoritma çevikliği, age/OpenPGP köprüsü); v1/v2 dondurulmuş kalır.
  Yalnızca bağımsız değerlendirme, somut dış talep, zorunlu entegrasyon, yeni standart veya
  kabul edilemez v1/v2 bulgusunda yeniden açılır. Sonraki ufuk: bakım modu.
- **Görseller v1.6 için yenilendi**: `test-summary-v1.6.{en,tr}.png` (67 Windows / 69 Unix,
  Test Me 86, ACVP 115, Lab 19/19, SBOM 140/141, 7 SMT, 7 fuzz hedefi, 1.550.336 B),
  `fuzz-targets-v1.6.{en,tr}.png` (7 hedef) ve `sable-container-v2.{en,tr}.{svg,png}`
  (v1.6 / Beast Boy / 27 Aralık 2026). README v1.6 görsellerine bağlandı.
- **Credits:** [CREDITS.md](CREDITS.md) / [English](CREDITS.en.md): Takım Lideri Edipcm
  (Edipcm-hash); 20 İngilizce ad açıkça kurgusal “sürüm adı ilhamı” olarak etiketlendi,
  proje geliştiricisi değildir.
- Test Me v7: 86 kontrol (yalnız sürüm beklentisi); testler değişmedi (67 Windows / 69 Unix).
  SBOM kök `sable@1.6.0`, 140/141. Tekrarlanabilir binary (bu ortam):
  `01d2f1709fd86a25640de791e8fd0b812d29397d05ae484877b45ef0a09142c3` — 1.550.336 B.
- Paket arşivine `CREDITS.md` ve `CREDITS.en.md` de eklendi.

### [v1.5.0] Format-Frozen, Unaudited (Cyborg) — birlikte çalışabilirlik ve karar hazırlığı — 2026-12-27

**Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.5 Format-Frozen, Unaudited (Cyborg)`; git etiketi `v1.5.0`; Cargo sürümü `1.5.0`.
Ayrıntılı notlar: [release-notes/RELEASE_NOTES_v1.5.md](release-notes/RELEASE_NOTES_v1.5.md).

- Yeni [docs/INTEROP.md](docs/INTEROP.md) / [English](docs/INTEROP.en.md): RFC 9980 ve age 1.4
  eşlemesi; v1.5'te **doğrudan age/OpenPGP uyumluluğu yok**; tam köprü ertelendi; SAFE
  taslağı izlenir, uygulanmaz.
- Yeni [docs/BENCHMARK.md](docs/BENCHMARK.md) / [English](docs/BENCHMARK.en.md): bellek içi
  `transform_bench` göstergesi (4 MiB: 876,9/873,2 MiB/s; 32 MiB: 895,0/886,4 MiB/s);
  uçtan uca değil, rakip karşılaştırması değil.
- Yeni CLI özelliği veya tel değişikliği yok; `doctor`, `quickstart`, `trust`, `--trusted`
  v1.3/v1.4'ten devam eder. KMS/HSM, donanım anahtarı, GUI, paralel akış ve tam benchmark
  karşılaştırması v1.6 karar girdilerine/ertelenen işlere aittir.
- Test Me v6: **86 kontrol** (yalnız sürüm beklentisi). Testler: **67 Windows / 69 Unix**.
  SBOM kök `sable@1.5.0`, 140 bileşen / 141 düğüm. Tekrarlanabilir binary (bu ortam):
  `0cb459808d36900bd4ee7b1531b71e0bbf1f13cfa29de50d705c38c7900171e0` — **1.550.336 B**.

### [v1.4.0] Format-Frozen, Unaudited (Starfire) — güven ve birlikte çalışabilirlik hazırlığı — 2026-12-27

**Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.4 Format-Frozen, Unaudited (Starfire)`; git etiketi `v1.4.0`; Cargo sürümü `1.4.0`.
Ayrıntılı notlar: [release-notes/RELEASE_NOTES_v1.4.md](release-notes/RELEASE_NOTES_v1.4.md).

#### CLI

- Yeni yerel imzalayan güven deposu: `sable trust add <sigpub> [--label ETIKET]`,
  `sable trust list [--json]`, `sable trust check <sigpub> [--json]`,
  `sable trust remove <parmak-izi>`.
- Depo yolu: `SABLE_TRUST_STORE` ile geçersiz kılınabilir; aksi hâlde Windows'ta
  `%APPDATA%\sable\trusted_signers.tsv`, Unix'te `$XDG_CONFIG_HOME/sable/trusted_signers.tsv`
  veya `~/.config/sable/trusted_signers.tsv`. Sekmeyle ayrılmış parmak izi/etiket satırları;
  bozuk satırlar fail-closed; Unix'te 0600, Windows'ta sahip-only ACL best-effort.
- `verify` ve `decrypt` için yeni `--trusted`: imza doğrulanır ve imzalayan parmak izi yerel
  güven deposunda olmalıdır. Çözmede kontrol çıktı yayımlanmadan önce yapılır. `--from`
  açık anahtar pinleme olarak kalır; ikisi birlikte kullanılabilir. `signer_pinned`,
  `--from` veya `--trusted` kullanıldığında `true` olur (diğer JSON alanları değişmez).
- v1.3'teki `doctor` ve `quickstart` korunur.

#### Testler

- Test Me v5: **86 kontrol** (önce 70); trust add/list/check/remove, bilinmeyen imzalayan reddi,
  trusted verify/decrypt ve roundtrip.
- Yeni `tests/trust.rs`: 2 test (trust yaşam döngüsü + `--trusted` akışları; bozuk depo
  fail-closed). Toplam: **67 Windows / 69 Unix**.
- SBOM kök `sable@1.4.0`, **140 bileşen / 141 düğüm**; tekrarlanabilir binary (bu ortam):
  `9c32cb06ca2fdf3907e9562394b9022a0304f60f11726d5e40f89938de58a8c6` — **1.550.336 B**.

### [v1.3.0] Format-Frozen, Unaudited (Raven) — teslim — 2026-12-27

**Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.3 Format-Frozen, Unaudited (Raven)`; git etiketi `v1.3.0`; Cargo sürümü `1.3.0`.
Ayrıntılı notlar: [release-notes/RELEASE_NOTES_v1.3.md](release-notes/RELEASE_NOTES_v1.3.md).

#### CLI

- Yeni `sable doctor [--json] [--passphrase-file DOSYA]`: sürüm/durum, platform, yazılabilir
  geçici dizin ve verilmişse parola dosyasının izin/DACL durumunu içerik yazdırmadan denetler.
  Başarısızlıkta sıfır dışı çıkış kodu ve `--json` modunda makine okunur rapor üretir.
- Yeni `sable quickstart`: geçici bir klasörde tek kullanımlık imzalı uçtan uca tur
  (keygen → encrypt+sign → verify → `--require-signature` ile decrypt → bayt karşılaştırma)
  çalıştırır; klasör sonunda silinir. Yalnızca demo verisi.
- `sable --version` ve yardım metni sürümü Cargo paket sürümünden türetir; görünen biçim
  `sable 1.3.0 (Format-Frozen, Unaudited)` değişmedi.

#### Testler ve belgeler

- Test Me v4: **70 kontrol** (önce 55); doctor JSON/insan/parola dosyası/sürüm/durum,
  quickstart tam akışı ve yardımda komut görünürlüğü eklendi.
- Yeni `tests/delivery.rs`: 3 test (sağlıklı doctor JSON, Unix'te eksik/yanlış izinli parola
  dosyası, quickstart tam imzalı akış). Toplam: **65 Windows / 67 Unix**.
- Yeni [ROADMAP_NEXT.md](docs/ROADMAP_NEXT.md) / [English](docs/ROADMAP_NEXT.en.md)
  (bağımsız test dışı büyüme ve rekabet yol haritası); 7 fuzz seed README bağlantısı
  düzeltildi; göreli bağlantı taraması 0 eksik.
- SBOM kök `sable@1.3.0`, **140 bileşen / 141 düğüm**. Tekrarlanabilir binary (bu ortam):
  `fa4ba87bdd623b9d0067b4f7e7ee7cd31450fdca131e424b512c2438397c6ee7` — **1.497.600 B**.

### [v1.2.0] Format-Frozen, Unaudited (Buttercup — Güvenlik Güncellemesi) — güvenlik sertleştirmesi — 2026-12-22

**Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.2 Format-Frozen, Unaudited`; git etiketi `v1.2.0`; Cargo sürümü `1.2.0`. Ayrıntılı
notlar: [release-notes/RELEASE_NOTES_v1.2.md](release-notes/RELEASE_NOTES_v1.2.md).

#### CLI

- `--passphrase-file` `keygen`, `decrypt` ve `encrypt --sign` komutlarında kabul
  edilir; sondaki satır sonları ve UTF-8 BOM kırpılır. Unix'te dosya izinleri
  denetlenir ve grup/diğer erişimi reddedilir; Windows'ta DACL denetimi
  Everyone/Authenticated Users/Users/Guests erişimini reddeder. `.sdrk` yazımı ve
  encrypt/decrypt geçici dosyaları Windows'ta owner+SYSTEM'e kısıtlanır (en iyi çaba;
  hatalarda uyarı). `windows-acl 0.3.0` bağımlılığı eklendi.
- `--sign`'sız `encrypt` stderr'e "imzasız konteyner" uyarısı yazar.
- `decrypt --json`: yalnızca başarıda stdout'a JSON (`format_version`,
  `signature_verified`, `signer_fingerprint_hex` (null olabilir), `signer_pinned`);
  `decrypt --require-signature` imzasız v1 konteynerleri reddeder.
- `inspect --json` artık `signature_verified`'ı `false` yerine `null` (kontrol
  edilmedi) raporlar; alan kümesi değişmedi ve boolean `true` yalnızca
  `verify --json` / `decrypt --json` başarı çıktısında görünür.
- Sabit zamanlı karşılaştırmalar: parola teyidi ve `decrypt --from` (`subtle`);
  `--from` uyuşmazlık hatası artık parmak izi basmıyor.
- `--force` yedek dosya adları artık rastgele (`OsRng`, PID tabanlı değil); mevcut
  çıktı yedek ada taşınır ve yayın başarısız olursa geri yüklenir.
- `decrypt` artık düz metni ara `BufWriter` üzerinden kopyalamıyor.
- `keygen` Argon2id parametreleri OWASP asgarisinin altındaysa uyarı veriyor.

#### Kütüphane

- Yeni `decrypt_checked` API'si: v2 konteynerlerde düz metin yazılmadan önce imza
  doğrulanır; seekable girdi ister. Decrypt CLI artık bunu kullanıyor.
- ML-DSA-65 imzalama artık hedged (rastgeleleştirilmiş) — FIPS 204 varsayılanı.

#### Testler

- Yeni `tests/primitive_vectors.rs` (RFC 5869 HKDF-SHA-256, RFC 7748 X25519, RFC 8032
  Ed25519, RFC 9106 Argon2id ve NIST AES-256-GCM vektörleri), `tests/truncation_matrix.rs`
  ve `tests/guards.rs` (Argon2 parametre sınırları ve `MAX_RECIPIENTS` guard'ları);
  `tests/cli.rs` ve `tests/json_contract.rs` genişletildi. Test sayıları sürüm
  notlarında kayıtlıdır.
- Yeni fuzz hedefi `valid_structural` (uzunluk değiştiren yapısal mutasyonlar) ve
  commit'li seed corpus (`fuzz/corpus_seed/`); fuzz CI artık yedi hedef çalıştırıyor
  ve corpus'tan besleniyor.

#### Tedarik zinciri

- `deny.toml`: `yanked = "deny"`; `unmaintained`/`unsound` açık;
  `multiple-versions = "deny"` (meşru ikilemeler skip listesinde); macOS hedefi
  eklendi.
- SBOM bileşenlerine SHA-256 hash'leri eklendi (`scripts/generate_sbom.py`).
- CI build/test adımları `--locked` kullanıyor; fuzz workspace'i için yeni
  `fuzz/deny.toml`.
- Yeni CI işleri: `timing-probes` (altı dudect probu, ubuntu, her biri 300 sn,
  continue-on-error — yalnızca göstergesel), `reproducible-windows` (windows-latest,
  GNU hedefi, msys2 binutils dlltool) ve `osv-scan` (google/osv-scanner-action, depo
  kökü taraması).
- Release artefaktları artık SSH anahtarıyla imzalanıyor; açık anahtar
  `release-keys/sable-release.pub` olarak depoda ve `SHA256SUMS.sig` + `<zip>.sig`
  her sürümle birlikte yükleniyor.
- `ml-kem` 0.3.8'e yükseltildi (stable `kem` 0.3.0; pre-release bağımlılık kaldırıldı);
  advisory'ler kilitli sürümü etkilemiyordu; bağımsız denetim hâlâ yok.
- Release profili: `overflow-checks = true`.

#### Belgeler

- `docs/FORMAT(.en).md`: durum bloğu artık v1.2 dondurulmuş; §5 kayıtlı deterministik
  konteyner KAT'ını, NIST ACVP internal-projection vektörlerini ve v1.2 bağımsız
  primitif vektörlerini listeler; konteyner biçiminin kendisi değişmedi.
- README: bellek hijyeni "derleme zamanı kontrollü" kapsamı netleştirildi (yalnızca
  AES/SHA-2 çekirdekleri), `--passphrase-file` kapsamı genişletildi, "no *guaranteed*
  memory locking" düzeltildi, altı DudeCT probu, `decrypt --json` eklendi.
- `docs/ARCHITECTURE(.en).md`: bağımlılık sürümleri düzeltildi (hkdf 0.13.0,
  sha2 0.11.3), `--force` betimi düzeltildi, Test Me 55 kontrol.
- `docs/JSON_CONTRACT(.en).md`: `decrypt --json` sözleşmesi eklendi.
- `docs/THREAT_MODEL(.en).md`: A7 aktörü, toptan anahtar dosyası ikamesi, altı prob
  ifadesi; `docs/SIDE_CHANNEL(.en).md`: x25519 Left/Right tablosu düzeltildi, v1.2
  sabit zamanlılık notları.
- Yeni `release-notes/RELEASE_NOTES_v1.2(.en).md`.

### [v1.1.0] Stable Untested — 2026-12-21

**Stable Untested — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.1 Stable Untested (Blossom)`; git etiketi `v1.1.0`; Cargo sürümü `1.1.0`. Ayrıntılı
notlar: [release-notes/RELEASE_NOTES_v1.1.md](release-notes/RELEASE_NOTES_v1.1.md).

- **Lisans:** MIT OR Apache-2.0 seçildi; `LICENSE-MIT` ve `LICENSE-APACHE` eklendi;
  `Cargo.toml` `license = "MIT OR Apache-2.0"` (`publish = false` kalmaya devam ediyor).
- **Genişletilmiş bellek kilidi:** `shared_x`, `shared_ml`, HKDF IKM artık `LockedKey`;
  Argon2id blokları çağıran sahipliğinde sıfırlanır.
- **Zeroize kapsamı:** `aes`/`aes-gcm`/`argon2`/`ghash`/`polyval` zeroize özellikleri;
  `sha2` 0.11.3, `hmac` 0.13, `hkdf` 0.13'e yükseltme; AES/SHA-2 için derleme zamanı
  `ZeroizeOnDrop` assert'leri. x86/x86_64 GHASH/Polyval drop'ta sıfırlanır; upstream
  aarch64 PMULL eksikliği ve OS/allocator/derleyici/bağımlılık kopyaları açıkça garanti
  dışı. **Maskeleme/DPA dayanıklılığı yoktur.**
- **SMT/biçimsel kontroller:** `scripts/check_formal.py` Z3 ile yedi çerçeveleme
  yükümlülüğünü doğrular; `formal/README(.tr).md`, CI `formal` işi.
- **Fuzz:** `fuzz.yml` Ubuntu/macOS/Windows matrisi; altı hedef, varsayılan 180 s/hedef
  haftalık; 60 s/hedef doğrulama koşusu tetiklendi; corpus/artefakt yükleme.
- **Yan kanal:** yeni AES anahtar-biti ve HKDF IKM-biti DudeCT probları (toplam 6);
  `docs/SIDE_CHANNEL(.en).md` güncel; maskeleme yok, kapsamlı iddia yok.
- **Test Me v3:** 55 kontrol; yardım/sürüm, pinsiz verify, v1 inspect, eksik girdi hata
  biçimi, `--force` dizin çıktısı reddi. Testler 38/39; ACVP 115; Lab 19/19; SBOM 138/139,
  kök `1.1.0`; tekrarlanabilir binary `002f5404…` / 1.371.648 B.

### [v1.0.0] Stable Untested — 2026-12-21

**Stable Untested — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.0 Stable Untested`; git etiketi `v1.0.0`; Cargo sürümü `1.0.0`. Ayrıntılı
notlar: [release-notes/RELEASE_NOTES_v1.0.md](release-notes/RELEASE_NOTES_v1.0.md).

#### Dondurma

- Tel v1/v2, kimlik v1/v2, CLI komutları ve `inspect/verify/identity --json` alan
  kümeleri v1.0'da donduruldu; yeni komut, biçim, primitif veya JSON alanı eklenmedi.
- `docs/COMPATIBILITY.md`/`.en.md` ve `docs/JSON_CONTRACT.md`/`.en.md` dondurma
  adayından dondurulmuş sözleşmeye güncellendi.
- Yeni `docs/V1_RELEASE_CHECKLIST.md`/`.en.md`: giriş kapısı kanıtları, kalan riskler
  ve sürüm günü adımları.

#### Performans ve bellek

- Encrypt/decrypt kilitli tampon kullanımını yeniden düzenlendi: tek `LockedBuffer`
  yeniden kullanılıyor; AES-256-GCM parçaları kilitli tamponda yerinde işleniyor;
  şifreli/düz metin kopyası ve parça başına kilitli tampon ayırma kaldırıldı; AAD
  tamponu yeniden kullanılıyor; `verify_signature` alım tamponu bir kez ayrılıyor.
- Kontrollü A/B (Windows 11, Intel Core Ultra 7 265F, rustc 1.100.0, in-memory, 7
  dönüşümlü proses çifti, 1–32 MiB): encrypt **+3,5–10,1%**, decrypt **+33,3–135,3%**.
  Ayrıntı/ham veri: `docs/research/v1.0-performance-notes.md`/`.en.md`.
- Argon2id çalışma blokları çağıranın sahipliğinde sıfırlanıyor; `aes`/`aes-gcm`
  `zeroize` özellikleri etkin ve AES `ZeroizeOnDrop` derleme zamanı assert'i var.
  GHASH/Polyval, HKDF/HMAC iç durumu ve bağımlılık kopyaları garanti dışı.

#### Sağlamlaştırma/düzeltmeler

- `--force` mevcut dizin/bağlantı çıktısını artık reddediyor (baştan + commit'te);
  dizin içeriği korunuyor.
- `write_identity_file`, `write_public_key_file`, `write_signer_public_file` artık
  mevcut dosyanın üzerine yazmıyor (`persist_noclobber`).
- `package_release.py`: binary tek okumadan arşiv/manifest/checksum; arşiv bellekte;
  `SHA256SUMS` LF; `v1.0.0` final tag/version eşlemesi; manifest uyarısı Stable Untested.
- `check_reproducible.py --bundle-dir`: LF checksum, manifest binary hash/boyut ve arşiv
  içi binary/SBOM/manifest eşitliğini doğrular.
- `validate_sbom.py`: tip hataları kontrollü hata; boş bileşen listesi ve kökten
  ulaşılamayan bileşen reddi.
- Testler: güvenlik/performans regresyonları mevcut testlerin içine eklendi; test sayısı
  Windows'ta **38**, Unix'te **39** (değişmedi). Test Me v2 **43 kontrol**; ACVP 115;
  Lab **19/19**. SBOM 139/140, kök `1.0.0`.

#### Sınırlar

- Lisans seçilmedi (`publish = false`, `LICENSE` yok); tüm haklar saklıdır.
- Dış bağımsız test/denetim, kod imzası/SLSA, yalnız Windows x86_64 GNU artefaktı,
  uzun fuzz/SMT, kapsamlı yan kanal/maskeleme, Windows ACL/DPAPI/TPM/HSM yok.
- v1.0 Stable Untested bir güvenlik onayı veya üretime hazırlık iddiası değildir.

### [vB-0.9-beta] (Johnny Bravo) — 2026-12-21

**BETA / sürüm adayı — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad
`vB-0.9 Beta`; git etiketi `vB-0.9-beta`; Cargo sürümü `0.9.0-beta.1`. Ayrıntılı
notlar: [release-notes/RELEASE_NOTES_vB-0.9-beta.md](release-notes/RELEASE_NOTES_vB-0.9-beta.md).

#### Son beta / sürüm adayı

- **Yeni özellik yok:** tel biçimi, kimlik biçimi, kriptografik yapı, CLI davranışı,
  JSON sözleşmesi ve Test Me v2 (43 kontrol) vB-0.8 ile aynıdır.
- **Tedarik zinciri sağlamlaştırması:** tüm GitHub Actions `uses:` satırları 40
  karakterli commit SHA'sına sabitlendi (v4/v2.1.5 vb. sürümler yorumda);
  `fuzz.yml` `cargo-fuzz 0.13.2` sürümüne pinlendi (`--locked`).
- **Sürüm adayı kontrol listesi:** yeni `docs/RELEASE_CHECKLIST.md`/`.en.md`; dondurma
  kapsamı, yerel doğrulamalar, yayın günü adımları, dondurulan bilinen sınırlar ve
  v1.0'a kalan açık kapılar.
- **v1.0 otomatik değil:** vB-0.9 son betadır; `v1.0 Stable Untested` ayrı sürüm ve
  giriş kapısı hâlâ açıktır (lisans, dış değerlendirme/denetim, uzun fuzz/yan kanal vb.).

#### Sable Lab

- vB-0.9 Beta (Johnny Bravo); yeni özellik yok. Lab test sayısı **19** (7 kütüphane +
  12 entegrasyon), Python referansı 9/9; `sl128` sürümü 0.2.2 ve SL-128 v0.2 tasarımı
  değişmez.

#### Sürüm adı

- vB-0.9 Beta → **Johnny Bravo**. Eski adlar ve etiketler korunur.

#### Testler

- Sable Rust testleri değişmedi: Windows'ta **38**, Unix'te **39**; Test Me v2
  **43 kontrol**; Lab **19/19**; ACVP **115 vaka**. SBOM kökü `0.9.0-beta.1`.

### [vB-0.8-beta] (Edd) — 2026-12-21

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.8 Beta`;
git etiketi `vB-0.8-beta`; Cargo sürümü `0.8.0-beta.1`. Ayrıntılı notlar:
[release-notes/RELEASE_NOTES_vB-0.8-beta.md](release-notes/RELEASE_NOTES_vB-0.8-beta.md).

#### API/biçim dondurma adayı

- Yeni `docs/JSON_CONTRACT.md`/`.en.md`: `inspect --json`, `verify --json`,
  `identity --json` için tam alan kümeleri, tipleri, hex uzunlukları ve hata davranışı.
- Yeni `docs/COMPATIBILITY.md`/`.en.md`: konteyner v1/v2, kimlik v1/v2, açık anahtar
  metinleri, CLI JSON sözleşmesi ve sürümleme için dondurma adayı matrisi.
- Yeni `tests/json_contract.rs`: tam anahtar kümesi, tip, hex uzunluğu ve hata
  çıktısında stdout boşluğu testi. Test sayısı **Windows'ta 38, Unix'te 39** oldu
  (12 birim + 1 KAT + 1 JSON sözleşme + diğerleri).
- `scripts/test_me.py` **Test Me v2**: 43 kontrol aynı kaldı; JSON tam anahtar
  kümeleri, tipler, hex uzunlukları ve başarısız komutlarda stdout boş/stderr dolu
  sözleşmesi eklendi.

#### Sable Lab

- `sl128/tests/sl128.rs`: `key_schedule_is_deterministic_and_has_round_keys` testi.
  Lab test sayısı **19** (7 kütüphane + 12 entegrasyon); `sl128` sürümü 0.2.2 ve
  SL-128 v0.2 tasarımı değişmez.

#### Sürüm adı

- vB-0.8 Beta → **Edd** ("Double D", Ed, Edd n Eddy). Eski adlar ve etiketler korunur.

#### Testler

- Sable Rust testleri: Windows'ta **38**, Unix'te **39**; Test Me v2 **43 kontrol**;
  Lab **19/19**; ACVP **115 vaka**. SBOM kökü `0.8.0-beta.1`.

### [vB-0.7-beta] (Ed) — 2026-12-21

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.7 Beta`;
git etiketi `vB-0.7-beta`; Cargo sürümü `0.7.0-beta.1`. Ayrıntılı notlar:
[release-notes/RELEASE_NOTES_vB-0.7-beta.md](release-notes/RELEASE_NOTES_vB-0.7-beta.md).

#### Yan kanal ölçüm kapsamı

- `examples/timing_probe.rs`: iki yeni keşifsel DudeCT probu —
  `aes256gcm_tag_valid_vs_invalid` ve `ed25519_verify_valid_vs_invalid`.
- Toplam dört prob; yeni `docs/SIDE_CHANNEL.md`/`.en.md` probları, çalıştırma
  komutlarını, vB-0.7 yerel gözlemlerini (üçer çalıştırma) ve belirsizlik/kanıt
  olmama sınırlarını belgeler. Ed25519 probundaki fark açık imza doğrulama yoluyla
  ilgilidir, gizli anahtar kanıtı değildir; hiçbir prob sabit zamanlılık kanıtı olarak
  kullanılamaz.
- Bellek kapsamı değişmedi: kısa ömürlü CEK/KEK `LockedKey`; bilinen kilitli olmayan
  alanlar ve en iyi çaba kilitleme sınırı korunuyor.

#### Sable Lab

- `sl128/tests/sl128.rs`: `byte_codecs_roundtrip_and_use_little_endian_words` testi
  (blok ve anahtar kodeklerinin küçük-endian düzeni ve gidiş-dönüşü).
- Lab test sayısı **18** (7 kütüphane + 11 entegrasyon); `sl128` sürümü 0.2.2 ve
  SL-128 v0.2 tasarımı değişmez.

#### Sürüm adı

- vB-0.7 Beta → **Ed** (Ed, Edd n Eddy). Eski adlar ve etiketler korunur.

#### Testler

- Sable Rust testleri değişmedi: Windows'ta **37**, Unix'te **38**. Test Me smoke
  **43 kontrol**; Lab **18/18**; ACVP **115 vaka**.

### [vB-0.6-beta] (Bloo) — 2026-12-21

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.6 Beta`;
git etiketi `vB-0.6-beta`; Cargo sürümü `0.6.0-beta.1`. Ayrıntılı notlar:
[release-notes/RELEASE_NOTES_vB-0.6-beta.md](release-notes/RELEASE_NOTES_vB-0.6-beta.md).

#### Tedarik zinciri ve sürüm

- Yeni `scripts/validate_sbom.py`: CycloneDX 1.5 yapısal tutarlılığı (kök Cargo
  sürümü, benzersiz bom-ref'ler, her bileşen için dependency düğümü, bilinmeyen hedef
  yok); isteğe bağlı `--schema` ile resmi JSON Schema doğrulaması.
- Yeni `scripts/package_release.py`: sabit zaman damgalı ZIP, `RELEASE_MANIFEST.json`
  ve `sha256sum -c` uyumlu `SHA256SUMS` üretir. Manifest; tag, commit, hedef, rustc,
  binary/SBOM hash'lerini kaydeder.
- CI: SBOM tutarlılık doğrulaması, paketleme smoke'u ve `sha256sum -c` adımları
  eklendi.
- Yeni `docs/RELEASE_PROCESS.md` / `.en.md`: sürüm öncesi kontroller, paketleme,
  GitHub sürümüne artefakt ekleme, doğrulama ve sınırlar. vB-0.6 GitHub sürümüne
  Windows x86_64 GNU arşivi, SBOM, manifest ve SHA256SUMS yayınla birlikte yüklenecek. **Kod imzası,
  imzalı checksum veya SLSA provenance yoktur.**

#### Denetim düzeltmeleri

- `src/main.rs`: `--force` ile mevcut çıktı artık geçici yedek adına taşınır; yeni
  dosya yazılamazsa eski çıktı geri yüklenmeye çalışılır. `--force` yoksa
  `persist_noclobber` kullanılır.
- CI: SBOM'un resmi CycloneDX 1.5 şemasına karşı doğrulanması, SBOM tutarlılık
  doğrulaması, paketleme smoke'u, `sha256sum -c` ve Windows test/Test Me işi eklendi.
- README fuzz workflow bağlantısı `fuzz.yml` olarak düzeltildi; roadmap güncel sürüme
  göre yenilendi.

#### Sable Lab

- `sl128`: `reduced_decrypt_rejects_more_than_rounds` regresyon testi (tur sınırı
  `#[should_panic]` ile belgelendi). Lab test sayısı **17** (7 kütüphane + 10
  entegrasyon); crate sürümü 0.2.2 ve SL-128 v0.2 tasarımı değişmez.

#### Sürüm adı

- vB-0.6 Beta → **Bloo** (Foster's Home for Imaginary Friends). Eski adlar ve
  etiketler korunur.

#### Testler

- Sable Rust testleri değişmedi: Windows'ta **37**, Unix'te **38** (12 birim + 1 KAT).
  Test Me smoke **43 kontrol**; Lab **17/17**. ACVP **115 vaka**.

### [vB-0.5-beta] (Courage) — 2026-12-21

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.5 Beta`;
git etiketi `vB-0.5-beta`; Cargo sürümü `0.5.0-beta.1`. Ayrıntılı notlar:
[release-notes/RELEASE_NOTES_vB-0.5-beta.md](release-notes/RELEASE_NOTES_vB-0.5-beta.md).

#### Dayanıklılık ve fuzz derinliği

- Yeni fuzz hedefi `fuzz/fuzz_targets/valid_mutations.rs`: sabit, geçerli imzalı v2
  konteyner üzerine fuzz girdisini XOR mutasyonu olarak uygular ve `inspect`,
  `verify_signature`, `decrypt_with_info` yollarını çalıştırır. Böylece tamamen rastgele
  girdinin nadiren ulaştığı başlık/KEM/AEAD sonrası yollara erişim hedeflenir.
- Fuzz smoke workflow'u artık altı hedefi çalıştırır:
  `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations`.
- `tests/robustness.rs` mutasyon/rastgele girdi döngülerine `verify_signature` da
  eklendi; deterministik regresyon ağı imza ayrıştırma yolunu da tarar.
- Test sayısı değişmedi: Windows'ta **37**, Unix'te **38**. Test Me smoke **43 kontrol**.

#### Sable Lab

- `sl128`: `decrypt_block_reduced_with_schedule(cipher, &schedule, rounds)` API'si
  eklendi; `decrypt_block_reduced` bunu kullanır. 64 rastgele blok × 10 tur değeri için
  planlı/tek-atışlık eşdeğerlik regresyon testi eklendi.
- Lab test sayısı **16** (7 kütüphane + 9 entegrasyon); `sl128` crate sürümü 0.2.2.
  SL-128 v0.2 tasarımı ve KAT vektörleri değişmez.

#### Sürüm adı

- vB-0.5 Beta → **Courage** (Courage the Cowardly Dog). Eski adlar ve etiketler korunur.

#### Görseller

- `docs/assets/sable-container-v2.{en,tr}.svg` güncel vB-0.5 Beta rozeti ve alt bilgiyle
  güncellendi; biçim v2 değişmedi.
- Yeni iki dilli test özeti ve fuzz haritası: `docs/assets/test-summary-vB-0.5.*.png`,
  `docs/assets/fuzz-targets-vB-0.5.*.png`; README bunları `Test snapshot/Test özeti`
  bölümünde gömüyor.

### [vB-0.4-beta] (Benson) — 2026-12-20

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.4 Beta`;
git etiketi `vB-0.4-beta`; Cargo sürümü `0.4.0-beta.1`. Ayrıntılı notlar:
[release-notes/RELEASE_NOTES_vB-0.4-beta.md](release-notes/RELEASE_NOTES_vB-0.4-beta.md).

#### Test Me ve yol haritaları

- `docs/TEST_ME.md` / `.en.md`: dış değerlendiriciler için L0–L7 test ve değerlendirme
  yol haritası; `scripts/test_me.py`: yalnız standart kütüphaneyle 43 kontrollük
  black-box smoke.
- `docs/ROADMAP_v1.0_STABLE_UNTESTED.md` / `.en.md`: vB-0.9 Beta sonrası için
  **v1.0 Stable Untested** yol haritası. "Stable" biçim/API disiplini hedefi; "Untested"
  dışarıdan bağımsız test/denetim olmadığını belirtir; güvenlik iddiası değildir.
- Sürüm notları `release-notes/` klasöründe toplandı; iki dilli indeks eklendi. Kök ve
  belgelerdeki bağlantılar yeni yola göre güncellendi.

#### Sable Lab

- `sl128/tests/sl128.rs`: 256 rastgele blokta planlı çözme API'sinin tek-atışlık API
  ile eşdeğerliğini doğrulayan regresyon testi. Lab test sayısı **15**; crate sürümü
  0.2.1 ve SL-128 v0.2 tasarımı değişmez. Lab sürüm notları da `release-notes/`e taşındı.

#### Sürüm adı

- vB-0.4 Beta → **Benson** (Regular Show). Eski adlar ve etiketler korunur.

#### Testler

- Sable Rust testleri değişmedi: Windows'ta **37**, Unix'te **38** (12 birim + 1 KAT).
  Yeni Test Me smoke: **43 kontrol**. Lab: **15/15**.

### [vB-0.3-beta] (Darwin Watterson) — 2026-12-20

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.3 Beta`;
git etiketi `vB-0.3-beta`; Cargo sürümü `0.3.0-beta.1`. Ayrıntılı notlar:
[RELEASE_NOTES_vB-0.3-beta.md](release-notes/RELEASE_NOTES_vB-0.3-beta.md). Tel biçimi ve
kriptografik yapı değişmez.

#### Bellek sertleştirmesi

- `src/mem.rs`: `LockedBytes<N>` generic kilitli bellek türü; 64 KiB `LockedBuffer`
  ve 4 KiB kullanılabilir alanlı `LockedKey` (16 KiB hizalı ayırma) türleri.
- Geçici içerik anahtarı (CEK) ve anahtar sarma anahtarı (KEK) artık `LockedKey`
  içinde tutuluyor; drop önce `zeroize`, sonra kilidi bırakıyor. Kilit başarısız olsa
  da sıfırlama geçerli.
- Yeni birim testi ile `LockedKey` kullanımı doğrulandı.

#### Sable Lab

- `sl128::decrypt_block_with_schedule` API'si eklendi; `decrypt_block` bunu kullanır.
  Throughput örneği one-shot ve önceden hesaplanan planı karşılaştırır.
- `sl128` crate sürümü 0.2.1; SL-128 v0.2 tasarımı ve KAT dosyaları değişmez.

#### Sürüm adı

- vB-0.3 Beta → **Darwin Watterson** (The Amazing World of Gumball). Eski adlar ve
  etiketler korunur.

#### Testler

- Test sayısı: Windows'ta **37**, Unix'te **38** (12 birim + 1 deterministik KAT testi).

### [vB-0.2-beta] (Rigby) — 2026-12-20

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.2 Beta`;
git etiketi `vB-0.2-beta`; Cargo sürümü `0.2.0-beta.1`. Ayrıntılı notlar:
[RELEASE_NOTES_vB-0.2-beta.md](release-notes/RELEASE_NOTES_vB-0.2-beta.md). Tel biçimi ve
kriptografik yapı değişmez.

#### Doğrulama

- `tests/known_answer.rs`: sabit SplitMix64 ile üretilen deterministik kimlik/konteyner
  için üç SHA-256 altın özeti (unsigned küçük, unsigned 64 KiB+1 sınır, signed küçük).
  Yeni bağımlılık yok.
- Test sayısı: Windows'ta **36**, Unix'te **37** (11 birim + 1 deterministik KAT testi).

#### Sable Lab

- Bağımsız `sable-lab` deposunda `sl128/examples/throughput.rs` blok throughput
  smoke örneği, yeni README ve `RELEASE_NOTES_vB-0.2-beta` notları eklendi.

#### Sürüm adı

- vB-0.2 Beta → **Rigby** (Regular Show). Eski beta/alpha adları ve etiketleri korunur.

### [vB-0.1-beta] (Mordecai) — 2026-12-20

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Beta serisinin ilk sürümü:
görünen ad `vB-0.1 Beta`; git etiketi `vB-0.1-beta`; Cargo sürümü `0.1.0-beta.1`.
Ayrıntılı notlar: [RELEASE_NOTES_vB-0.1-beta.md](release-notes/RELEASE_NOTES_vB-0.1-beta.md).
Tel biçimi ve kriptografik yapı değişmez.

#### Performans

- Parça şifreleme `encrypt_in_place_detached`, çözme `decrypt_in_place_detached`
  kullanır; ciphertext tamponu parça başına yeniden kullanılır. `verify_signature`
  da ciphertext tamponunu yeniden kullanır.
- `examples/transform_bench.rs`: bellek içi encrypt/decrypt throughput probu.
- Aynı makinede yaklaşık smoke: 32 MiB encrypt ~1.63→~1.72 MiB/s, decrypt
  ~0.80→~1.08 MiB/s (gürültülü, tek makine; ayrıntı ve çekinceler sürüm notlarında).

#### Sable Lab ayrılığı

- `lab/` ana depodan kaldırıldı; bağımsız
  [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab) deposuna
  geçmişiyle taşındı. Lab kendi CI'ı, README'si ve `vB-0.1-beta` sürüm notlarına
  sahiptir; Sable ana CI'ı Lab testlerini çalıştırmaz.

#### Sürüm adı

- vB-0.1 Beta → **Mordecai** (Regular Show). Eski alpha adları ve etiketleri korunur.

#### Testler

- Test sayısı değişmedi: Windows'ta **35**, Unix'te **36** (11 birim); optimize
  edilen yollar mevcut testlerle doğrulandı.

### [v0.9.0-alpha.1] (Bubbles) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.9.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.9.0-alpha.1.md). Tel biçimi ve
mevcut insan okunur çıktılar değişmez; otomasyon JSON'ları ve fuzz kapsamı eklenir.

#### Otomasyon

- `sable verify <dosya> --json`: başarıda `format_version`, `signature_verified: true`,
  `signer_fingerprint_hex`, `signer_pinned` alanlarını yazar. Hatalarda stdout'a başarı
  JSON'u basılmaz; stderr + sıfır dışı çıkış kodu kullanılır.
- `sable identity <anahtar> --json`: `kind` (`recipient`/`signer`), `fingerprint_hex`,
  `size_bytes`; alıcı anahtarlarında ayrıca `recipient_id_hex`.
- `inspect --json` ve insan okunur çıktılar değişmedi; yeni çalışma zamanı
  bağımlılığı yok.

#### Fuzzing

- Yeni `fuzz/fuzz_targets/verify.rs`; fuzz smoke artık `inspect`, `decrypt`,
  `public_keys`, `identity`, `verify` hedeflerini çalıştırır.
- `fuzz/README.md` ve `fuzz/README.tr.md` güncellendi.

#### Sürüm adı

- v0.9.0-alpha.1 → **Bubbles** (The Powerpuff Girls). Eski adlar/etiketler korunur.

#### Testler

- Test sayısı değişmedi: Windows'ta **35**, Unix'te **36** (11 birim); JSON
  doğrulamaları mevcut CLI testlerine eklendi.

### [v0.8.0-alpha.1] (Jake the Dog) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.8.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.8.0-alpha.1.md). Tel biçimi ve
mevcut komutların davranışı değişmez; şifre çözmeden imza doğrulama eklenir.

#### CLI ve kütüphane

- `sable verify <dosya> [--from <sigpub>]`: v2 konteynerin Ed25519 + ML-DSA-65
  imzasını parola veya alıcı anahtarı olmadan doğrular. Başlık, parça çerçeveleri
  ve imza footer'ı doğrulanır; parmak izi yazdırılır. `--from` beklenen imzalayanı
  sabitler; v1 imzasız, bozuk, kesik ve fazladan veri içeren konteynerler reddedilir.
- Yeni kütüphane API'si: `sable::container::verify_signature<R: Read>(&mut R) ->
  Result<SignerPublic>`.
- `inspect --json` ve insan okunur çıktılar değişmedi; yeni çalışma zamanı
  bağımlılığı yok.

#### Sürüm adları

- v0.8.0-alpha.1 için yeni takma ad: **Jake the Dog** (Adventure Time). Eski
  sürümlerin adları ve etiketleri korundu.

#### Testler

- Test sayısı değişmedi: Windows'ta **35**, Unix'te **36** (11 birim); verify
  kontrolleri mevcut CLI ve imza testlerine eklendi.

### [v0.7.0-alpha.1] (Steven Universe) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.7.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.7.0-alpha.1.md). Tel biçimi,
şifreleme yapısı ve mevcut CLI komutları değişmez.

#### CLI

- `sable inspect <dosya> --json`: başlık özetini kararlı JSON alanlarıyla yazar:
  `version`, `suite`, `chunk_size`, `file_id_hex`, `recipients` (`recipient_id_hex`),
  `signature_present`, `signature_verified` (her zaman `false`; inspect imza doğrulamaz).
- İnsan okunur `inspect` çıktısı korunur; yeni çalışma zamanı bağımlılığı yoktur.

#### Sürüm adları

- v0.1.0-alpha.1 (Finn the Human), v0.2.0-alpha.1 (Samurai Jack), v0.3.0-alpha.1 (Dexter),
  v0.4.0-alpha.1 (Gumball Watterson), v0.5.0-alpha.1 (Garnet), v0.6.0-alpha.1
  (Ben Tennyson), v0.7.0-alpha.1 (Steven Universe). Tüm sürüm başlıkları, sürüm notları,
  değişiklik günlüğü başlıkları ve yol haritası tabloları buna göre güncellendi.

#### Testler

- Test sayısı değişmedi: Windows'ta **35**, Unix'te **36** (11 birim); JSON alan
  doğrulamaları mevcut CLI testlerine eklendi.

### [v0.6.0-alpha.1] (Ben Tennyson) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.6.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.6.0-alpha.1.md). Bu sürüm tel
biçimini veya CLI'yi değiştirmez; kontrollü tekrarlanabilir derleme doğrulaması ve
kimlik başlığı fuzz kapsamı ekler.

#### Tekrarlanabilirlik

- `scripts/check_reproducible.py`: release ikilisini iki ayrı hedef dizininde
  `--remap-path-prefix` ve `SOURCE_DATE_EPOCH=0` ile derleyip SHA-256 karşılaştırır.
- CI'da ayrı `reproducible` işi; bu kontrollü bir ortam kontrolüdür, ortamlar arası
  tekrarlanabilirlik garantisi değildir.

#### Fuzzing

- `sable::identity::inspect_identity_header(&[u8])` public başlık ayrıştırıcısı;
  `inspect_identity_file` bunu kullanır.
- Yeni `fuzz/fuzz_targets/identity.rs` hedefi; fuzz smoke işi artık `inspect`,
  `decrypt`, `public_keys`, `identity` hedeflerini çalıştırır.

#### Testler

- Test sayısı: Windows'ta **35**, Unix'te **36** (11 birim; yeni doğrudan başlık
  parser testi dahil).

### [v0.5.0-alpha.1] (Garnet) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.5.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.5.0-alpha.1.md). Bu sürüm
kriptografik biçimi veya CLI'yi değiştirmez; bellek, tedarik zinciri ve yan kanal
ölçümü başlangıcına odaklanır.

#### Bellek

- `src/mem.rs`: sayfa hizalı 64 KiB `LockedBuffer`; kısa ömürlü parça düz metni ve
  kimlik sırrı serileştirmesinde `mlock`/`VirtualLock` (en iyi çaba). Kilit reddedilirse
  tampon yine `zeroize` edilir; 3 yeni birim testi vardır.
- Kapsam sınırı: uzun ömürlü anahtar nesneleri, Argon2id belleği, çekirdek dump'ları,
  hibernation ve soğuk bellek saldırıları kapsanmaz.

#### Tedarik zinciri

- `deny.toml` + `cargo deny check`: RustSec advisory'leri, lisans izin listesi, banlar ve
  kaynak politikası. CI'da ayrı `deny` işi (`cargo-deny-action@v2.1.5`).
- `dudect-bencher` dev bağımlılığı eklendi; `sbom.cdx.json` yeniden üretildi.

#### Yan kanal

- `examples/timing_probe.rs`: X25519 skaler-bit ve ML-KEM-768 geçerli/geçersiz
  şifreli metin sınıfları için keşifsel DudeCT probu. Tek yerel çalıştırma; sabit
  zamanlılık kanıtı değildir.
- Test sayısı: Windows'ta **34**, Unix'te **35**.

### [v0.4.0-alpha.1] (Gumball Watterson) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.4.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.4.0-alpha.1.md). Bu sürüm
kriptografik biçimi, kimlik biçimini veya CLI'yi değiştirmez; belge, SBOM ve dosya izni
regresyonuna odaklanır.

#### Belgeler

- Tüm Türkçe belgelerin İngilizce karşılıkları eklendi (`*.en.md`) ve her belge
  çiftine dil değiştirici eklendi. README, güvenlik, tehdit modeli, mimari, biçim,
  yol haritası, sürüm notları, Sable Lab, araştırma ve doğrulama notları kapsandı.
- Çeviri bağlantıları İngilizce belgelerde İngilizce karşılıklara yönlendirildi;
  README (İngilizce) ve README.tr.md zaten mevcut çiftti.
- README'lerde iki dilli bir v2 konteyner şeması eklendi:
  `docs/assets/sable-container-v2.en.svg` ve `docs/assets/sable-container-v2.tr.svg`.

#### Tedarik zinciri

- `scripts/generate_sbom.py`: Cargo metadata'sından CycloneDX 1.5 SBOM üretir.
- `sbom.cdx.json`: v0.4 için üretilen SBOM anlık görüntüsü.
- CI, SBOM'u üretip artifact olarak yükler; test/audit adımları korunur.
- `cargo deny`, imzalı sürüm ve tekrarlanabilir derleme hâlâ yoktur.

#### Testler

- Unix'te `.sdrk` dosyasının `0600` kalmasını doğrulayan teste eklendi
  (`tests/roundtrip.rs`, `#[cfg(unix)]`); Windows'ta ACL sertleştirmesi yoktur.
- Test sayısı Windows'ta **31**, Unix'te **32** (bir Unix'e özel izin testi).

### [v0.3.0-alpha.1] (Dexter) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.3.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.3.0-alpha.1.md). Bu sürüm yeni bir
kullanıcı özelliği getirmez; test, doğrulama, sağlamlık ve CI altyapısını güçlendirir.

#### Doğrulama

- **NIST ACVP vektör testleri:** `tests/acvp.rs`, resmi `usnistgov/ACVP-Server` commit
  `c719d09ba78c58c8a2083f0967c23fafb2e088bc` internal projection verilerinden
  filtrelenmiş **115 vaka**: ML-KEM-768 keyGen/encapsulation/decapsulation (60) ve
  ML-DSA-65 keyGen/deterministic sigGen/sigVer (55).
- Vektör dosyaları: `tests/vectors/ml_kem_768_acvp.json` ve
  `tests/vectors/ml_dsa_65_acvp.json`; kaynak, filtre ve SHA-256 özetleri
  `tests/vectors/README.md` içinde.
- `ml-kem` için `deterministic` özelliği (KAT API'si; çalışma zamanı RNG davranışı
  değişmez) ve test amaçlı `serde_json` dev bağımlılığı eklendi.

#### Sağlamlık ve fuzzing

- `tests/robustness.rs`: 1500 mutasyona uğramış imzalı konteyner, 600 rastgele
  bayt girdisi ve 2000 bozuk açık anahtar metniyle panik olmama testleri.
- `fuzz/`: libFuzzer/cargo-fuzz hedefleri `inspect`, `decrypt`, `public_keys`;
  `.github/workflows/fuzz.yml` manuel smoke workflow'u.
- Not: Bu Windows GNU geliştirme ortamında `cargo-fuzz`/libfuzzer-sys bağlama
  sınırı nedeniyle uzun bir yerel fuzz kampanyası çalıştırılmadı; deterministik
  sağlamlık testleri ve hedef derleme/CI yolu eklendi.

#### Güvenlik / bağımlılık

- RustSec `RUSTSEC-2026-0620` (curve25519-dalek AVX-512 backend skaler çarpma hatası)
  nedeniyle `ed25519-dalek 2.2.0 → 3.0.0`, `x25519-dalek 2.0.1 → 3.0.0` ve
  `curve25519-dalek 4.1.3 → 5.1.0` yükseltildi. X25519 x-only çarpımı etkilenmese
  de bağımlılık ağacı tamamen yamalı sürüme alındı.

#### CI / tedarik zinciri

- `.github/workflows/ci.yml`: fmt, clippy, üretim + lab testleri, doküman testleri,
  release build ve RustSec `audit-check`.
- `.github/workflows/fuzz.yml`: nightly + cargo-fuzz smoke workflow'u.
- Test sayısı **31**: 7 birim + 5 ACVP + 4 CLI + 2 sağlamlık + 9 uçtan uca +
  3 imzalı konteyner + 1 doküman.

#### Belgeler

- README (İngilizce/Türkçe), ARCHITECTURE, ROADMAP, SECURITY, THREAT_MODEL ve
  yeni `RELEASE_NOTES_v0.3.0-alpha.1.md` güncellendi.
- `fuzz/README.md`, `tests/vectors/README.md` eklendi.

### [v0.2.0-alpha.1] (Samurai Jack) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.2.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.2.0-alpha.1.md). Bu sürüm
üretim tarafına hibrit gönderen imzası, laboratuvar tarafına SL-128 v0.2 tur sabiti
düzeltmesini getirir.

#### Güvenlik / kriptografi

- **v2 imzalı konteyner:** Ed25519 (RFC 8032) + ML-DSA-65 (FIPS 204) hibrit gönderen
  imzası. Son parçadan sonra 5365 baytlık imza footer'ı (`SBSL`); SHA-512 transcript'i
  başlık, tüm parça çerçeveleri ve imza açık anahtarlarını kapsar. İki imza da
  doğrulanmadan başarı dönmez (`Error::Signature`).
- **v2 kimlik / `.sigpub`:** `keygen` artık Ed25519 + ML-DSA-65 anahtarları da üretir.
  Gizli kimlik dosyası v2'de 2562 bayt (Ed25519 + ML-DSA tohumları); açık imza anahtarı
  `.sigpub` 1984 bayt (`sable-sign-pub-v1:`). v1 kimlik dosyaları okunabilir ancak
  imza anahtarı içermez; v1 konteynerler okunmaya devam eder.
- **CLI:** `encrypt --sign <sdrk>` imzalı v2 üretir; `decrypt --from <sigpub>` imzayı
  ve beklenen göndereni zorunlu kılar; `identity <sigpub>` imza parmak izini gösterir.
- **Bağımlılıklar:** `ml-dsa 0.1.3` (RustCrypto; bağımsız denetlenmedi), `ed25519-dalek
  2.2.0`. `ml-dsa` README'si denetim olmadığını belirtir.
- **Testler:** 7 birim + 9 entegrasyon + 3 imzalı konteyner + 4 CLI + 1 doküman =
  **24 test**. İmza, footer, kısmi/yanlış anahtar, kesme ve v1 uyumu kapsanır.

#### Sable Lab — SL-128 v0.2

- v0.1'de bulunan **RC(4)=RC(39)=0x0747f649** tur sabiti tekrarı giderildi. Yeni
  SplitMix64 tabanlı RC üreticisi 68/68 sabit için benzersiz ve sıfırsızdır; diğer
  tasarım öğeleri (32 tur, GFN, F, key_mix_pass) değişmedi.
- Yeni KAT dosyası `lab/vectors/sl128_v0.2.txt` (9 vektör; Rust + bağımsız Python
  9/9). v0.1 KAT dosyası arşivde kalır; v0.2 referansı eski değerleri doğrulamaz.
- v0.2'de yeniden ölçülenler: survey (düz metin çığ 64.232/128, etki matrisi ort
  0.4999), F probe, CASCADA 2-tur adayı (ağırlık tahmini 7, ampirik 705/100000),
  doğrusal (2–8 tur |corr| ≤0.01296), integral (yalnız 1–4 turda denge), RX ve
  anahtar programı probe'ları. v0.2 notu: `lab/docs/ANALYSIS_v0.2.md`; v0.1
  `ANALYSIS.md` tarihsel kayıt olarak işaretlendi. v0.2 için 3+ tur aramaları ve
  diğer ileri analizler yapılmadı.
- Rust lab testleri **14/14**; `cargo clippy -D warnings` ve fmt temiz.

#### Belgeler

- `docs/FORMAT.md` v1/v2, `ARCHITECTURE.md`, `THREAT_MODEL.md`, `ROADMAP.md`,
  `README.md`, `SECURITY.md`, `lab/docs/DESIGN.md` ve `lab/README.md` güncellendi.
- Yeni: `lab/docs/ANALYSIS_v0.2.md`, `RELEASE_NOTES_v0.2.0-alpha.1.md`,
  `src/signing.rs`, `tests/signing.rs`, `lab/vectors/sl128_v0.2.txt`.
- README sadeleştirildi ve iki dilli yapıldı: `README.md` (İngilizce) ve
  `README.tr.md` (Türkçe). Adlandırma, eski plan ve süreç ayrıntılarını taşıyan
  meta belgeler kaldırıldı.

### [v0.1.0-alpha.1] (Finn the Human) — 2026-12-20

**İlk ALPHA yayını — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm
notları: [RELEASE_NOTES_v0.1.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.1.0-alpha.1.md).
Bu yayın Sable çekirdeğini (hibrit PQC dosya şifreleme MVP'si) ve Sable Lab
araştırma hattını (SL-128 v0.1) birlikte içerir.

#### Eklendi

- [lab/docs/LITERATURE.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/LITERATURE.md): kaynaklı literatür sentezi,
  saldırı/savunma tablosu ve SL-128 değerlendirmesi.
- [lab/docs/research/](https://github.com/Edipcm-hash/sable-lab/tree/main/docs/research/): dört odaklı kaynaklı not (GFN, ARX
  kriptanalizi, anahtar programı/tasarım, ileri saldırılar).
- `sl128 survey`: çok örnekli çığ, tur ortalaması ve 128×128 bit etki matrisi.
- `lab/analysis/`: `f_probe.py`, `verify_trail.py`, `rx_empirical.py`,
  `cascada_sl128.py`, `cascada_targeted.py`, `cascada_rx_probe.py` ve kurulum notları.
- Yeni entegrasyon testi: bit etki matrisinin dengeli olduğunu kontrol eder (toplam 13 test).

#### Bulgular (araştırma; güvenlik iddiası değil)

- 32 rastgele anahtar/blokta düz metin çığ ortalaması 63.893/128; bit etki matrisi
  ortalaması 0.5000 (rastgele Binom(64, 0.5) ile uyumlu).
- F için `Δx=0x80000000 → 0x80c488c0` diferansiyeli p≈0.006–0.009 (9 anahtarda aynı);
  F non-injektiftir (çakışma örnekleri bulundu).
- CASCADA ile 2 turda ağırlık **tahmini** 7 olan aday: `(80000000,0,0,0) → (0,0,80000000,80c488c0)`;
  ampirik p≈0.00777 ile doğrulandı. 32 tur için saldırı değildir.
- Ampirik RX taraması (sabit anahtar, α=0, 1–3 tur) bu örneklemde sinyal vermedi.
- 3-tur adayı (ağırlık tahmini 26.313) daha sonra 2^32 örnekte 0 eşleşme verdi →
  doğrulanamadı. Ayrıntılar aşağıdaki "Alpha hazırlığı / ikinci aşama" bölümünde ve
  [lab/docs/ANALYSIS.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/ANALYSIS.md) §7–§8'dedir.
- `scripts/build.ps1` testler için TEMP/TMP'yi `target\tmp` altına alır (bu makinede
  D:\Temp erişim hatasına karşı ortam düzeltmesi).

#### Alpha hazırlığı / ikinci aşama

- Paket sürümü `0.1.0-alpha.1`; CLI uyarısı sürümü `CARGO_PKG_VERSION`'dan alır.
- Lab ikinci dalga: `linear_probe.py`, `key_schedule_probe.py`,
  `sl128/examples/integral_probe.rs`, `sl128/examples/trail_verify.rs`.
- Yeni araştırma notları: `linear-cryptanalysis.md`, `integral-algebraic.md`,
  `related-key-followup.md`, `independent-verification.md`.
- Ampirik doğrusal tarama: 2–8 turda tek-bit korelasyonlar 100k örnekte gürültü
  düzeyinde; 1 turda 64 yapısal korelasyon.
- Ampirik integral: 16-bit/20-bit alt uzaylarla sabit olmayan dengeli kelimeler
  yalnız 4 tura kadar; 5–10 turda yok.
- Anahtar programı: `key_mix_pass` tersinir (2000/2000); **RC(4)=RC(39)=0x0747f649**
  sabit tekrarı bulundu (v0.2 adayı düzeltme; bu sürümde bilinen kusur).
- 3-tur CASCADA adayı (ağırlık tahmini 26.313) `trail_verify` ile 2^32 örnekte
  0 eşleşme verdi → doğrulanamadı. 2-tur adayı p≈0.00777 ile doğrulanmıştı.
- CASCADA "optimal" yorumu düzeltildi (model hatası ≈7.94>0): ağırlıklar "bulunan
  aday" olarak raporlanıyor; girdi farkı ayrıştırmasına tam 8 hex hane doğrulaması.
- Üretim: şifreleme/çözme hata yollarında düz metin tamponları için `Zeroizing`;
  `--force` çıktı değiştirme ve başlık hata türü belgeleri düzeltildi;
  `scripts/build.ps1` `-DenyWarnings` switch kazandı.
- Bağımsız doğrulama raporu: `lab/docs/research/independent-verification.md`.

### [0.1.0] (Finn the Human) — 2026-12-19

İlk MVP. **Bağımsız denetim yok; üretimde kullanmayın.**

#### Eklendi

- Ürün adı **Sable** ve v0.1.0 MVP kapsamı belirlendi.
- Hibrit anahtar kapsülleme: X25519 + ML-KEM-768 (FIPS 203), HKDF-SHA-256 birleştirici.
- AES-256-GCM ile 64 KiB parçalı akış şifreleme; başlık, parça sayacı ve son-parça
  bayrağı AAD'de; sıralama/tekrar/kesme/ekleme reddi.
- Çok alıcılı konteyner: alıcı başına taze geçici X25519 anahtarı ve ML-KEM kapsüllemesi;
  CEK 32 B rastgele ve her alıcı için AES-256-GCM ile sarılır.
- Parola korumalı kimlik dosyası `.sdrk`: Argon2id (varsayılan 19 MiB, t=2, p=1) +
  AES-256-GCM; taşınabilir açık anahtar metni `.sdrpub` (`sable-pub-v1:<hex>`).
- Rust kütüphanesi `sable` ve CLI: `keygen`, `identity`, `encrypt`, `decrypt`, `inspect`.
- Geçici dosyayla çıktı; hatalı çözümde çıktı yayımlanmaz; varsayılan olarak mevcut
  çıktının üzerine yazılmaz (`--force` gerekir). `--force` yolunda eski çıktı önce
  kaldırılır; bu yol tam atomik değildir.
- Gizli malzeme için `zeroize`; kütüphanede `#![forbid(unsafe_code)]`.
- Belgeler: README, ARCHITECTURE, FORMAT, THREAT_MODEL, ROADMAP, SECURITY, ADR'ler.
- Testler: 18 test (5 birim, 9 entegrasyon, 3 CLI, 1 doküman testi).

#### Bilinen sınırlar

- Gönderen imzası (ML-DSA) yoktur.
- Metadata gizliliği, ileriye dönük gizlilik, HSM/TPM, Windows ACL sertleştirmesi yoktur.
- Resmi KAT/ACVP, fuzzing, yan kanal ölçümü ve bağımsız denetim yoktur.
- Biçim v1 deneyseldir.
