# Changelog

> [Türkçe](CHANGELOG.md) | **English**

## [v2.3.0] Beta / Experimental (Blue Beetle — Key Management & Interoperability Release) — feature — 2026-12-28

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

This project aims to follow [Semantic Versioning](https://semver.org/); no backward
compatibility is guaranteed for formats and APIs before 1.0.0.

## [v2.2.0] Beta / Experimental (Nightwing — Parallel & age Interop Release) — feature — 2026-12-28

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

## [v2.1.1] Beta / Experimental (Bumblebee — Windows ARM64 & dependency refresh) — patch — 2026-12-28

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

## [v2.1.0] Beta / Experimental (Bumblebee — SSH Classical Recipient Release) — feature — 2026-12-27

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

## [v2.0.1] Beta / Experimental (Terra — ASCII Armor hotfix) — patch — 2026-12-27

- Hotfix for ASCII armor readers where the process TEMP directory is unavailable or
  not writable: the decoded temporary container is created in the armor input's
  directory (falling back to system temp only if that fails).
- Cargo version `2.0.1`; Test Me v11 expects `2.0.1`; controlled binary
  `15a6646d…` (1,636,864 B). No wire, CLI option or JSON field change since v2.0.0.

## [v2.0.0] Beta / Experimental (Terra — Distribution & ASCII Armor Release) — distribution — 2026-12-27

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

## [v1.9.0] Format-Frozen, Unaudited (Speedy — Verification & Prototype Release) — verification — 2026-12-27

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

## [v1.8.0] Format-Frozen, Unaudited (Kid Flash — Dependency Migration) — dependencies — 2026-12-27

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

## [v1.7.0] Format-Frozen, Unaudited (Aqualad — Maintenance Release) — maintenance — 2026-12-27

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

## [v1.6.0] Format-Frozen, Unaudited (Beast Boy — Decision Release) — decision and closure — 2026-12-27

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

## [v1.5.0] Format-Frozen, Unaudited (Cyborg) — interop and decision groundwork — 2026-12-27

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

## [v1.4.0] Format-Frozen, Unaudited (Starfire) — trust and interop groundwork — 2026-12-27

**Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**
Visible name `v1.4 Format-Frozen, Unaudited (Starfire)`; git tag `v1.4.0`; Cargo version `1.4.0`.
Detailed notes: [release-notes/RELEASE_NOTES_v1.4.en.md](release-notes/RELEASE_NOTES_v1.4.en.md).

### CLI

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

### Tests

- Test Me v5: **86 checks** (was 70); trust add/list/check/remove, unknown signer rejection,
  trusted verify/decrypt and roundtrip.
- New `tests/trust.rs`: 2 tests (trust lifecycle + `--trusted` flows; corrupt store fails
  closed). Total: **67 Windows / 69 Unix**.
- SBOM root `sable@1.4.0`, **140 components / 141 nodes**; reproducible binary (this
  environment): `9c32cb06ca2fdf3907e9562394b9022a0304f60f11726d5e40f89938de58a8c6` —
  **1,550,336 B**.

## [v1.3.0] Format-Frozen, Unaudited (Raven) — delivery — 2026-12-27

**Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**
Visible name `v1.3 Format-Frozen, Unaudited (Raven)`; git tag `v1.3.0`; Cargo version `1.3.0`.
Detailed notes: [release-notes/RELEASE_NOTES_v1.3.en.md](release-notes/RELEASE_NOTES_v1.3.en.md).

### CLI

- New `sable doctor [--json] [--passphrase-file FILE]`: checks version/status, platform,
  a writable temporary directory and, when supplied, passphrase-file permission/DACL
  handling without printing the contents. Any failure gives a non-zero exit code and,
  in `--json` mode, a machine-readable report.
- New `sable quickstart`: runs a disposable end-to-end signed flow in a temporary
  directory (keygen → encrypt+sign → verify → decrypt with `--require-signature` →
  byte comparison); the directory is removed afterwards. Demo data only.
- `sable --version` and help text now derive the version from the Cargo package version;
  the visible format `sable 1.3.0 (Format-Frozen, Unaudited)` is unchanged.

### Tests and docs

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

## [v1.2.0] Format-Frozen, Unaudited (Buttercup — Security Update) — security hardening — 2026-12-22

**Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**
Visible name `v1.2 Format-Frozen, Unaudited`; git tag `v1.2.0`; Cargo version `1.2.0`. Detailed
notes: [release-notes/RELEASE_NOTES_v1.2.en.md](release-notes/RELEASE_NOTES_v1.2.en.md).

### CLI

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

### Library

- New `decrypt_checked` API: for v2 containers the signature is verified before any
  plaintext is written; it requires a seekable input. The decrypt CLI now uses it.
- ML-DSA-65 signing is now hedged (randomized), the FIPS 204 default.

### Tests

- New `tests/primitive_vectors.rs` (RFC 5869 HKDF-SHA-256, RFC 7748 X25519, RFC 8032
  Ed25519, RFC 9106 Argon2id and NIST AES-256-GCM vectors), `tests/truncation_matrix.rs`
  and `tests/guards.rs` (Argon2 parameter bounds and `MAX_RECIPIENTS` guards);
  `tests/cli.rs` and `tests/json_contract.rs` extended. Test counts are recorded in
  the release notes.
- New fuzz target `valid_structural` (length-changing structural mutations) with a
  committed seed corpus (`fuzz/corpus_seed/`); fuzz CI now runs seven targets and
  seeds from the corpus.

### Supply chain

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

### Docs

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

## [v1.1.0] Stable Untested — 2026-12-21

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

## [v1.0.0] Stable Untested — 2026-12-21

**Stable Untested — not externally tested or independently audited; do not use in production.**
Visible name `v1.0 Stable Untested`; git tag `v1.0.0`; Cargo version `1.0.0`. Detailed
notes: [release-notes/RELEASE_NOTES_v1.0.en.md](release-notes/RELEASE_NOTES_v1.0.en.md).

### Freeze

- Wire v1/v2, identity v1/v2, CLI commands and the `inspect/verify/identity --json`
  field sets are frozen in v1.0; no new command, format, primitive or JSON field added.
- `docs/COMPATIBILITY.en.md`/`.md` and `docs/JSON_CONTRACT.en.md`/`.md` updated from
  freeze candidate to frozen contract.
- New `docs/V1_RELEASE_CHECKLIST.en.md`/`.md`: entry-gate evidence, remaining risks and
  release-day steps.

### Performance and memory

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

### Hardening/fixes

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

### Limits

- No license selected (`publish = false`, no `LICENSE`); all rights reserved.
- No external independent test/audit, code signing/SLSA, Windows-only x86_64 GNU
  artifact, no long fuzz/SMT, comprehensive side channel/masking, Windows ACL/DPAPI/
  TPM/HSM.
- v1.0 Stable Untested is not a security approval or production-readiness claim.

## [vB-0.9 Beta] (Johnny Bravo) — 2026-12-21

**BETA / release candidate — not independently audited, do not use in production.**
Visible name `vB-0.9 Beta`; git tag `vB-0.9-beta`; Cargo version `0.9.0-beta.1`.
Detailed notes: [release-notes/RELEASE_NOTES_vB-0.9-beta.en.md](release-notes/RELEASE_NOTES_vB-0.9-beta.en.md).

### Final beta / release candidate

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

### Sable Lab

- vB-0.9 Beta (Johnny Bravo); no new features. Lab test count **19** (7 library + 12
  integration), Python reference 9/9; `sl128` version 0.2.2 and SL-128 v0.2 design
  unchanged.

### Release name

- vB-0.9 Beta → **Johnny Bravo**. Previous names and tags preserved.

### Tests

- Sable Rust tests unchanged: **38 on Windows, 39 on Unix**; Test Me v2 **43 checks**;
  Lab **19/19**; ACVP **115 cases**. SBOM root `0.9.0-beta.1`.

## [vB-0.8 Beta] (Edd) — 2026-12-21

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.8 Beta`; git tag `vB-0.8-beta`; Cargo version `0.8.0-beta.1`. Detailed notes:
[release-notes/RELEASE_NOTES_vB-0.8-beta.en.md](release-notes/RELEASE_NOTES_vB-0.8-beta.en.md).

### API/format freeze candidate

- New `docs/JSON_CONTRACT.en.md`/`.md`: exact field sets, types, hex lengths and failure
  behavior for `inspect --json`, `verify --json`, `identity --json`.
- New `docs/COMPATIBILITY.en.md`/`.md`: freeze-candidate matrix for container v1/v2,
  identity v1/v2, public-key text, CLI JSON contract and versioning.
- New `tests/json_contract.rs`: exact key set, type, hex length and empty-stdout-on-error
  test. Test count is now **38 on Windows and 39 on Unix** (12 unit + 1 KAT + 1 JSON
  contract + others).
- `scripts/test_me.py` **Test Me v2**: 43 checks unchanged; exact JSON key sets, types,
  hex lengths and failure stdout-empty/stderr-present contract added.

### Sable Lab

- `sl128/tests/sl128.rs`: `key_schedule_is_deterministic_and_has_round_keys` test.
  Lab test count **19** (7 library + 12 integration); `sl128` version 0.2.2 and
  SL-128 v0.2 design unchanged.

### Release name

- vB-0.8 Beta → **Edd** ("Double D", Ed, Edd n Eddy). Previous names and tags preserved.

### Tests

- Sable Rust tests: **38 on Windows, 39 on Unix**; Test Me v2 **43 checks**;
  Lab **19/19**; ACVP **115 cases**. SBOM root `0.8.0-beta.1`.

## [vB-0.7 Beta] (Ed) — 2026-12-21

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.7 Beta`; git tag `vB-0.7-beta`; Cargo version `0.7.0-beta.1`. Detailed notes:
[release-notes/RELEASE_NOTES_vB-0.7-beta.en.md](release-notes/RELEASE_NOTES_vB-0.7-beta.en.md).

### Side-channel measurement scope

- `examples/timing_probe.rs`: two new exploratory DudeCT probes —
  `aes256gcm_tag_valid_vs_invalid` and `ed25519_verify_valid_vs_invalid`.
- Four probes total; new `docs/SIDE_CHANNEL.en.md`/`.md` documents the probes, run
  commands, vB-0.7 local observations (three runs each), and uncertainty/not-proof
  limits. The Ed25519 difference relates to the public signature-verification path,
  not a secret-key proof; no probe may be used as a constant-time proof.
- Memory scope unchanged: transient CEK/KEK in `LockedKey`; known unlocked areas and
  best-effort locking limits remain.

### Sable Lab

- `sl128/tests/sl128.rs`: `byte_codecs_roundtrip_and_use_little_endian_words` test
  (little-endian layout and round-trip of block/key codecs).
- Lab test count **18** (7 library + 11 integration); `sl128` version 0.2.2 and
  SL-128 v0.2 design unchanged.

### Release name

- vB-0.7 Beta → **Ed** (Ed, Edd n Eddy). Previous names and tags are preserved.

### Tests

- Sable Rust tests unchanged: **37 on Windows, 38 on Unix**. Test Me smoke **43 checks**;
  Lab **18/18**; ACVP **115 cases**.

## [vB-0.6 Beta] (Bloo) — 2026-12-21

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.6 Beta`; git tag `vB-0.6-beta`; Cargo version `0.6.0-beta.1`. Detailed notes:
[release-notes/RELEASE_NOTES_vB-0.6-beta.en.md](release-notes/RELEASE_NOTES_vB-0.6-beta.en.md).

### Supply chain and release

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

### Audit fixes

- `src/main.rs`: with `--force`, the existing output is moved to a temporary backup
  name; if writing the new file fails, the old output is restored. Without `--force`,
  `persist_noclobber` is used.
- CI: added official CycloneDX 1.5 JSON-Schema validation, SBOM consistency validation,
  a packaging smoke, `sha256sum -c`, and a Windows test/Test Me job.
- Fixed the README fuzz-workflow link to `fuzz.yml`; refreshed the roadmap for the
  current release.

### Sable Lab

- `sl128`: `reduced_decrypt_rejects_more_than_rounds` regression test (the round limit
  is documented with `#[should_panic]`). Lab test count **17** (7 library + 10
  integration); crate version 0.2.2 and SL-128 v0.2 design unchanged.

### Release name

- vB-0.6 Beta → **Bloo** (Foster's Home for Imaginary Friends). Previous names and
  tags are preserved.

### Tests

- Sable Rust tests unchanged: **37 on Windows**, **38 on Unix** (12 unit + 1 KAT).
  Test Me smoke **43 checks**; Lab **17/17**. ACVP **115 cases**.

## [vB-0.5 Beta] (Courage) — 2026-12-21

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.5 Beta`; git tag `vB-0.5-beta`; Cargo version `0.5.0-beta.1`. Detailed notes:
[release-notes/RELEASE_NOTES_vB-0.5-beta.en.md](release-notes/RELEASE_NOTES_vB-0.5-beta.en.md).

### Robustness and fuzz depth

- New fuzz target `fuzz/fuzz_targets/valid_mutations.rs`: applies the fuzz input as an
  XOR mutation over a fixed, valid signed v2 container and runs `inspect`,
  `verify_signature` and `decrypt_with_info`. This aims to reach post-header/KEM/AEAD
  paths that fully random input rarely reaches.
- The fuzz smoke workflow now runs six targets: `inspect`, `decrypt`, `public_keys`,
  `identity`, `verify`, `valid_mutations`.
- `tests/robustness.rs` mutation/random-input loops now also call `verify_signature`;
  the deterministic regression net covers the signature parsing path too.
- Test count unchanged: **37 on Windows, 38 on Unix**. Test Me smoke: **43 checks**.

### Sable Lab

- `sl128`: added `decrypt_block_reduced_with_schedule(cipher, &schedule, rounds)`;
  `decrypt_block_reduced` uses it. Added a scheduled/one-shot equivalence regression
  test across 64 random blocks × 10 round values.
- Lab test count **16** (7 library + 9 integration); `sl128` crate version 0.2.2.
  SL-128 v0.2 design and KAT vectors are unchanged.

### Release name

- vB-0.5 Beta → **Courage** (Courage the Cowardly Dog). Previous names and tags are
  preserved.

### Visuals

- Updated `docs/assets/sable-container-v2.{en,tr}.svg` with the current vB-0.5 Beta
  badge and footer; the v2 wire format is unchanged.
- New bilingual test summary and fuzz map: `docs/assets/test-summary-vB-0.5.*.png`,
  `docs/assets/fuzz-targets-vB-0.5.*.png`; README embeds them in the
  `Test snapshot/Test özeti` section.

## [vB-0.4 Beta] (Benson) — 2026-12-20

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.4 Beta`; git tag `vB-0.4-beta`; Cargo version `0.4.0-beta.1`. Detailed notes:
[release-notes/RELEASE_NOTES_vB-0.4-beta.en.md](release-notes/RELEASE_NOTES_vB-0.4-beta.en.md).

### Test Me and roadmaps

- `docs/TEST_ME.en.md` / `.md`: an L0–L7 testing and evaluation roadmap for external
  evaluators; `scripts/test_me.py`: a 43-check black-box smoke using only the standard
  library.
- `docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md` / `.md`: the **v1.0 Stable Untested**
  roadmap after vB-0.9 Beta. "Stable" is the format/API discipline goal; "Untested"
  states that there has been no independent external testing/audit; not a security claim.
- Release notes were gathered under `release-notes/`; a bilingual index was added.
  Root and documentation links were updated to the new location.

### Sable Lab

- `sl128/tests/sl128.rs`: a regression test verifying scheduled-decrypt API equivalence
  to the one-shot API over 256 random blocks. Lab test count **15**; crate version
  0.2.1 and SL-128 v0.2 design unchanged. Lab release notes also moved to `release-notes/`.

### Release name

- vB-0.4 Beta → **Benson** (Regular Show). Previous names and tags are preserved.

### Tests

- Sable Rust tests unchanged: **37 on Windows**, **38 on Unix** (12 unit + 1 KAT).
  New Test Me smoke: **43 checks**. Lab: **15/15**.

## [vB-0.3 Beta] (Darwin Watterson) — 2026-12-20

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.3 Beta`; git tag `vB-0.3-beta`; Cargo version `0.3.0-beta.1`. Detailed notes:
[RELEASE_NOTES_vB-0.3-beta.en.md](release-notes/RELEASE_NOTES_vB-0.3-beta.en.md). Wire format and
cryptographic construction are unchanged.

### Memory hardening

- `src/mem.rs`: generic `LockedBytes<N>` locked-memory types for the 64 KiB
  `LockedBuffer` and the 4 KiB-usable-payload `LockedKey` (16 KiB aligned allocation).
- The transient content encryption key (CEK) and key-encryption key (KEK) now live
  in `LockedKey`; drop zeroizes before releasing the lock. Zeroization still applies
  if locking fails.
- A new unit test covers `LockedKey` usage.

### Sable Lab

- Added the `sl128::decrypt_block_with_schedule` API; `decrypt_block` uses it. The
  throughput example compares one-shot and precomputed schedules.
- `sl128` crate version 0.2.1; SL-128 v0.2 design and KAT files unchanged.

### Release name

- vB-0.3 Beta → **Darwin Watterson** (The Amazing World of Gumball). Previous names
  and tags are preserved.

### Tests

- Test count: **37 on Windows**, **38 on Unix** (12 unit + 1 deterministic KAT test).

## [vB-0.2 Beta] (Rigby) — 2026-12-20

**BETA — not independently audited, do not use in production.** Visible name
`vB-0.2 Beta`; git tag `vB-0.2-beta`; Cargo version `0.2.0-beta.1`. Detailed notes:
[RELEASE_NOTES_vB-0.2-beta.en.md](release-notes/RELEASE_NOTES_vB-0.2-beta.en.md). Wire format and
cryptographic construction are unchanged.

### Verification

- `tests/known_answer.rs`: a fixed SplitMix64 stream produces a deterministic
  identity/container and verifies three SHA-256 golden digests (small unsigned,
  64 KiB+1 unsigned boundary, small signed). No new dependency.
- Test count: **36 on Windows**, **37 on Unix** (11 unit + 1 deterministic KAT test).

### Sable Lab

- The independent `sable-lab` repository gains `sl128/examples/throughput.rs`, a
  block throughput smoke example, plus new README and `RELEASE_NOTES_vB-0.2-beta`
  notes.

### Release name

- vB-0.2 Beta → **Rigby** (Regular Show). Previous beta/alpha names and tags are preserved.

## [vB-0.1 Beta] (Mordecai) — 2026-12-20

**BETA — not independently audited, do not use in production.** The first beta release:
visible name `vB-0.1 Beta`; git tag `vB-0.1-beta`; Cargo version `0.1.0-beta.1`.
Detailed notes: [RELEASE_NOTES_vB-0.1-beta.en.md](release-notes/RELEASE_NOTES_vB-0.1-beta.en.md).
The wire format and cryptographic construction are unchanged.

### Performance

- Chunk encryption uses `encrypt_in_place_detached`, decryption uses
  `decrypt_in_place_detached`; the ciphertext buffer is reused per chunk.
  `verify_signature` also reuses its ciphertext buffer.
- `examples/transform_bench.rs`: in-memory encrypt/decrypt throughput probe.
- Approximate same-machine smoke: 32 MiB encrypt ~1.63→~1.72 MiB/s, decrypt
  ~0.80→~1.08 MiB/s (noisy, single machine; details and caveats in the release notes).

### Sable Lab separation

- `lab/` was removed from the main repository and moved with history to the independent
  [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab) repository. Lab has
  its own CI, README and `vB-0.1-beta` release notes; the Sable main CI does not run
  Lab tests.

### Release name

- vB-0.1 Beta → **Mordecai** (Regular Show). Previous alpha names and tags are preserved.

### Tests

- Test count unchanged: **35 on Windows**, **36 on Unix** (11 unit); optimized paths
  are covered by existing tests.

## [0.9.0-alpha.1] (Bubbles) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.9.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.9.0-alpha.1.en.md). The wire
format and existing human-readable output are unchanged; automation JSON and fuzz
coverage are added.

### Automation

- `sable verify <file> --json`: on success prints `format_version`,
  `signature_verified: true`, `signer_fingerprint_hex`, `signer_pinned`. On failure
  no success JSON is written to stdout; stderr + non-zero exit are used.
- `sable identity <key> --json`: `kind` (`recipient`/`signer`), `fingerprint_hex`,
  `size_bytes`; recipient keys also include `recipient_id_hex`.
- `inspect --json` and human-readable output are unchanged; no new runtime dependency.

### Fuzzing

- New `fuzz/fuzz_targets/verify.rs`; fuzz smoke now runs `inspect`, `decrypt`,
  `public_keys`, `identity`, `verify` targets.
- `fuzz/README.md` and `fuzz/README.tr.md` updated.

### Release name

- v0.9.0-alpha.1 → **Bubbles** (The Powerpuff Girls). Previous names/tags are preserved.

### Tests

- Test count unchanged: **35 on Windows**, **36 on Unix** (11 unit); JSON assertions
  were added to existing CLI tests.

## [0.8.0-alpha.1] (Jake the Dog) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.8.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.8.0-alpha.1.en.md). The wire
format and existing command behavior are unchanged; signature verification without
decryption is added.

### CLI and library

- `sable verify <file> [--from <sigpub>]`: verifies a v2 container's Ed25519 +
  ML-DSA-65 signature without a passphrase or recipient key. It validates the
  header, chunk frames and signature footer and prints the fingerprint. `--from`
  pins the expected signer; unsigned v1, corrupt, truncated and trailing-data
  containers are rejected.
- New library API: `sable::container::verify_signature<R: Read>(&mut R) ->
  Result<SignerPublic>`.
- `inspect --json` and human-readable outputs are unchanged; no new runtime dependency.

### Release names

- New nickname for v0.8.0-alpha.1: **Jake the Dog** (Adventure Time). Names and
  tags of previous releases are preserved.

### Tests

- Test count unchanged: **35 on Windows**, **36 on Unix** (11 unit); verify
  assertions were added to existing CLI and signing tests.

## [0.7.0-alpha.1] (Steven Universe) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.7.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.7.0-alpha.1.en.md). The wire
format, cryptographic construction and existing CLI commands are unchanged.

### CLI

- `sable inspect <file> --json`: prints the header summary with stable JSON fields:
  `version`, `suite`, `chunk_size`, `file_id_hex`, `recipients` (`recipient_id_hex`),
  `signature_present`, `signature_verified` (always `false`; inspect does not verify
  signatures).
- Human-readable `inspect` output is preserved; no new runtime dependency.

### Release names

- v0.1.0-alpha.1 (Finn the Human), v0.2.0-alpha.1 (Samurai Jack), v0.3.0-alpha.1 (Dexter),
  v0.4.0-alpha.1 (Gumball Watterson), v0.5.0-alpha.1 (Garnet), v0.6.0-alpha.1
  (Ben Tennyson), v0.7.0-alpha.1 (Steven Universe). All release titles, release notes,
  changelog headings and roadmap tables were updated accordingly.

### Tests

- Test count unchanged: **35 on Windows**, **36 on Unix** (11 unit); JSON field
  assertions were added to existing CLI tests.

## [0.6.0-alpha.1] (Ben Tennyson) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.6.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.6.0-alpha.1.en.md). This release
does not change the wire format or CLI; it adds a controlled reproducible-build check
and identity-header fuzz coverage.

### Reproducibility

- `scripts/check_reproducible.py`: builds the release binary in two separate target
  directories with `--remap-path-prefix` and `SOURCE_DATE_EPOCH=0`, then compares
  SHA-256.
- A separate CI `reproducible` job; this is a controlled environment check, not a
  cross-environment reproducibility guarantee.

### Fuzzing

- Public `sable::identity::inspect_identity_header(&[u8])` header parser;
  `inspect_identity_file` uses it.
- New `fuzz/fuzz_targets/identity.rs` target; fuzz smoke now runs
  `inspect`, `decrypt`, `public_keys`, `identity`.

### Tests

- Test count: **35 on Windows**, **36 on Unix** (11 unit; includes the new direct
  header-parser test).

## [0.5.0-alpha.1] (Garnet) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.5.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.5.0-alpha.1.en.md). This release
does not change the cryptographic format or CLI; it focuses on memory, supply chain and
a starting point for side-channel measurement.

### Memory

- `src/mem.rs`: page-aligned 64 KiB `LockedBuffer`; best-effort `mlock`/`VirtualLock`
  for short-lived chunk plaintext and identity-secret serialization. If locking is
  refused, the buffer is still `zeroize`d; 3 new unit tests.
- Coverage limit: long-lived key objects, Argon2id memory, core dumps, hibernation and
  cold-boot attacks are not covered.

### Supply chain

- `deny.toml` + `cargo deny check`: RustSec advisories, license allow-list, bans and
  source policy. A separate CI `deny` job (`cargo-deny-action@v2.1.5`).
- Added the `dudect-bencher` dev dependency; regenerated `sbom.cdx.json`.

### Side channel

- `examples/timing_probe.rs`: exploratory DudeCT probe for X25519 scalar-bit and
  ML-KEM-768 valid/invalid ciphertext classes. Single local run; not a constant-time
  proof.
- Test count: **34 on Windows**, **35 on Unix**.

## [0.4.0-alpha.1] (Gumball Watterson) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.4.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.4.0-alpha.1.en.md). This release
does not change the cryptographic format, identity format or CLI; it focuses on
documentation, SBOM and a file-permission regression.

### Documentation

- English counterparts for all Turkish documents were added (`*.en.md`) and a language
  switch was added to every document pair. Coverage includes README, security, threat
  model, architecture, format, roadmap, release notes, Sable Lab, research and
  verification notes.
- Links in English documents now point to English counterparts; README (English) and
  README.tr.md were already a pair.
- Bilingual v2 container diagrams were added to the READMEs:
  `docs/assets/sable-container-v2.en.svg` and `docs/assets/sable-container-v2.tr.svg`.

### Supply chain

- `scripts/generate_sbom.py`: generates a CycloneDX 1.5 SBOM from Cargo metadata.
- `sbom.cdx.json`: the SBOM snapshot generated for v0.4.
- CI generates the SBOM and uploads it as an artifact; the test/audit steps remain.
- `cargo deny`, signed releases and reproducible builds are still absent.

### Tests

- Added a test verifying that `.sdrk` stays `0600` on Unix
  (`tests/roundtrip.rs`, `#[cfg(unix)]`); Windows ACL hardening is still absent.
- Test count is **31 on Windows** and **32 on Unix** (one Unix-only permission test).

## [0.3.0-alpha.1] (Dexter) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.3.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.3.0-alpha.1.en.md). This release does not
introduce a new user feature; it strengthens testing, verification, robustness, and CI
infrastructure.

### Verification

- **NIST ACVP vector tests:** `tests/acvp.rs`, **115 cases** filtered from the official
  `usnistgov/ACVP-Server` commit `c719d09ba78c58c8a2083f0967c23fafb2e088bc` internal
  projection data: ML-KEM-768 keyGen/encapsulation/decapsulation (60) and ML-DSA-65
  keyGen/deterministic sigGen/sigVer (55).
- Vector files: `tests/vectors/ml_kem_768_acvp.json` and
  `tests/vectors/ml_dsa_65_acvp.json`; source, filters, and SHA-256 digests are
  in `tests/vectors/README.md`.
- Added the `deterministic` feature for `ml-kem` (KAT API; runtime RNG behavior is
  unchanged) and the `serde_json` dev dependency for testing purposes.

### Robustness and fuzzing

- `tests/robustness.rs`: no-panic tests with 1500 mutated signed containers, 600 random
  byte inputs, and 2000 malformed public-key strings.
- `fuzz/`: libFuzzer/cargo-fuzz targets `inspect`, `decrypt`, and `public_keys`; a manual
  smoke workflow in `.github/workflows/fuzz.yml`.
- Note: In this Windows GNU development environment, a long local fuzz campaign was not
  run due to the `cargo-fuzz`/libfuzzer-sys linking limitation; deterministic robustness
  tests and the target build/CI path were added.

### Security / dependency

- Due to RustSec `RUSTSEC-2026-0620` (curve25519-dalek AVX-512 backend scalar
  multiplication bug), `ed25519-dalek 2.2.0 → 3.0.0`, `x25519-dalek 2.0.1 → 3.0.0`, and
  `curve25519-dalek 4.1.3 → 5.1.0` were upgraded. Although the X25519 x-only
  multiplication is not affected, the entire dependency tree was moved to the patched
  version.

### CI / supply chain

- `.github/workflows/ci.yml`: fmt, clippy, production + lab tests, documentation tests,
  release build, and RustSec `audit-check`.
- `.github/workflows/fuzz.yml`: nightly + cargo-fuzz smoke workflow.
- Test count **31**: 7 unit + 5 ACVP + 4 CLI + 2 robustness + 9 end-to-end +
  3 signed container + 1 documentation.

### Documentation

- README (English/Turkish), ARCHITECTURE, ROADMAP, SECURITY, THREAT_MODEL, and the new
  `RELEASE_NOTES_v0.3.0-alpha.1.en.md` were updated.
- `fuzz/README.md`, `tests/vectors/README.md` added.

## [0.2.0-alpha.1] (Samurai Jack) — 2026-12-20

**ALPHA — no independent audit, do not use in production.** Detailed release notes:
[RELEASE_NOTES_v0.2.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.2.0-alpha.1.en.md). This release
brings a hybrid sender signature to the production side and an SL-128 v0.2 round-constant
fix to the lab side.

### Security / cryptography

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

### Sable Lab — SL-128 v0.2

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

### Documentation

- `docs/FORMAT.md` v1/v2, `ARCHITECTURE.md`, `THREAT_MODEL.md`, `ROADMAP.md`,
  `README.md`, `SECURITY.md`, `lab/docs/DESIGN.md`, and `lab/README.md` were updated.
- New: `lab/docs/ANALYSIS_v0.2.md`, `RELEASE_NOTES_v0.2.0-alpha.1.en.md`,
  `src/signing.rs`, `tests/signing.rs`, `lab/vectors/sl128_v0.2.txt`.
- README was simplified and made bilingual: `README.md` (English) and
  `README.tr.md` (Turkish). Meta-documents carrying naming, old plan, and process
  details were removed.

## [0.1.0-alpha.1] (Finn the Human) — 2026-12-20

**First ALPHA release — no independent audit, do not use in production.** Detailed
release notes: [RELEASE_NOTES_v0.1.0-alpha.1.en.md](release-notes/RELEASE_NOTES_v0.1.0-alpha.1.en.md).
This release contains the Sable core (hybrid PQC file-encryption MVP) and the Sable Lab
research line (SL-128 v0.1) together.

### Added

- [lab/docs/LITERATURE.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/LITERATURE.en.md): sourced literature synthesis,
  attack/defense table, and SL-128 evaluation.
- [lab/docs/research/](https://github.com/Edipcm-hash/sable-lab/tree/main/docs/research/): four focused sourced notes (GFN, ARX
  cryptanalysis, key schedule/design, advanced attacks).
- `sl128 survey`: multi-sample avalanche, round average, and 128×128-bit effect matrix.
- `lab/analysis/`: `f_probe.py`, `verify_trail.py`, `rx_empirical.py`,
  `cascada_sl128.py`, `cascada_targeted.py`, `cascada_rx_probe.py`, and setup notes.
- New integration test: checks that the bit-effect matrix is balanced (13 tests total).

### Findings (research; not a security claim)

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

### Alpha preparation / second phase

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

## [0.1.0] (Finn the Human) — 2026-12-19

First MVP. **No independent audit; do not use in production.**

### Added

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

### Known limitations

- There is no sender signature (ML-DSA).
- No metadata privacy, forward secrecy, HSM/TPM, or Windows ACL hardening.
- No official KAT/ACVP, fuzzing, side-channel measurement, or independent audit.
- Format v1 is experimental.
