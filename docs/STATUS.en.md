# Sable — engineering status

> [Türkçe](STATUS.md) | **English**

**Status:** **v2.6.0 Beta / Experimental (Zatanna — Threshold Recovery Release)**.
Not independently audited or externally tested; do not use for production secrets.
The v1.0–v1.9 "Format-Frozen, Unaudited" label is historical; the format may change
while the Beta / Experimental label is active.

The user-facing quickstart is in the [README](../README.md). This page is the
engineering evidence and release history that used to sit in the README.

> **v2.6.0 pre-release evidence:** offline N-of-K threshold recovery shares for the
> identity passphrase (`recovery-split` / `recovery-combine`) are included. Local checks
> before tagging: `fmt`/`clippy` clean; 106 Windows / 108 Unix all-targets tests plus one
> doctest; Test Me 86; controlled local reproducible binary `52c616ed…` (8,869,376 B);
> independent recovery cross-check 21/21 (failures=0); GnuPG 2.4.9 OpenPGP interop
> `failures=0` (81 PASS checks); TPM 12/12. The v2.5.0 release evidence remains in the
> table and release history below. Tag CI, platform builds, release-file attestation,
> crates.io, Homebrew, installer smoke and winget runs for v2.6.0 are recorded after
> publication.

## Current checks (v2.6.0)

| Check | Result |
|---|---|
| Rust tests | **106 Windows / 108 Unix** (`cargo test --all-targets`) plus one doctest |
| Test Me v11 smoke | 86 checks |
| ACVP vectors | 115 partial NIST projections (not a certification) |
| SMT framing checks | 7 (Z3 model level) |
| Fuzz v2.2.0 | 120 s/target × 7 targets; Ubuntu + Windows passed in run `52119427857` (macOS job cancelled there) and macOS-15 passed on rerun `52123744570`; no new v2.3.0–v2.6.0 campaign for rpgp/TPM/signing/symmetric/recovery paths |
| Fuzz (v1.8 deps) | 180 s/target × 7 targets × 3 OS; run `52090590125` passed |
| SBOM | CycloneDX 1.5, root `sable-cli@2.6.0`, 255 components / 256 nodes |
| Controlled local binary | `52c616edd2f6ed4823994344e9227f90d99e5e40e0bcf7b7dca9d52ee144e295` — 8,869,376 B |
| Recovery share independent cross-check | 21/21 passed (`failures=0`): GF(256) Shamir interpolation in an independent Python implementation, CLI round trip, tampered/mixed/duplicate/wrong-identity rejection |
| GnuPG 2.4.9 OpenPGP interop (v2.6.0 release binary) | `failures=0`, 81 PASS checks; includes password-based messages both directions (unsigned and signed, binary and armored) and wrong-password rejection |
| TPM 2.0 hardware check (v2.6.0 release binary, local) | **12/12** passed; not run in hosted CI |
| Build-time provenance (pre-release exercise) | Before the release, `gh attestation verify` passed for 7 CI-built ZIPs / 6 platform labels on commit `0f4a82a`; runs `52231390878` (platform-build), `52231391169` (Linux ARM64), `52231390977` (Windows ARM64), `52233700013` (macOS native + Intel). The first macOS attempt (`52231421815`) was cancelled after 15 min for lack of a macOS arm64 runner. This exercise is historical; the v2.4.0 tag evidence is the next row |
| Build-time provenance (v2.4.0 tag) | `gh attestation verify` passed for 7 CI-built ZIPs / 6 platform labels with `--source-ref refs/tags/v2.4.0 --source-digest 53cc788…`; signer workflows `platform-build.yml`, `linux-arm64.yml`, `windows-arm64.yml`, `macos-v240.yml` show `@refs/tags/v2.4.0`; runs `52239654997`, `52239658121`, `52239661735`, `52239665115`. The locally built Windows GNU package and combined release files are release-file attested only |
| Build-time provenance (v2.5.0 tag) | `gh attestation verify` passed for 7 CI-built ZIPs / 6 platform labels with `--source-ref refs/tags/v2.5.0 --source-digest 564ed75…`; signer workflows `platform-build.yml` (run `52253382023`), `linux-arm64.yml` (`52253385595`), `windows-arm64.yml` (`52253389643`) and `macos-v250.yml` (`52265372070`) show `@refs/tags/v2.5.0`. The locally built Windows GNU package and combined release files are release-file attested only |
| Hosted Windows reproducibility | GNU-host Rust 1.100.0 pinned; blocking. v2.5.0 run `52249657570`: two builds byte-identical (`f59f72c5…`, 8,808,448 B); it differs from the local controlled build (`45bd23f9…`, 8,800,256 B) and equality is not claimed. v2.4.0 run `52236092574` (`eed91ead…`, 8,773,120 B); v2.3.0 run `52211372969` (`b32327fe…`); v2.2.0 run `52094140380` (`6d62866a…`) |
| v2.5.0 tag CI | run `52249657570` success on commit `564ed75` (all ten jobs: `cargo-deny`, tests, age testkit 128 passed / 19 skipped, GnuPG OpenPGP interop `failures=0` with 81 PASS checks, Test Me 86, blocking Windows reproducibility, formal, audit, OSV). An earlier CI run on `cda6cfb` failed only in the two new Unix OpenPGP tests because their passphrase files were not owner-only; the fix (private test passphrase writer) landed in `564ed75` |
| v2.4.0 tag CI | run `52236092574` success on commit `53cc788` (all ten jobs: `cargo-deny`, tests, age testkit 128 passed / 19 skipped, GnuPG OpenPGP interop `failures=0`, Test Me 86, blocking Windows reproducibility, formal, audit, OSV) |
| v2.3.0 main CI | run `52211372969` success (includes `cargo-deny`, tests, age testkit 128 passed / 19 PQ skipped, GnuPG OpenPGP interop, Test Me 86 and blocking Windows reproducibility) |
| v2.1.0 tag CI | run `52111447244` success (includes blocking Windows reproducibility) |
| v2.2.0 main CI | run `52192706401` success (includes `cargo-deny`, tests and blocking Windows reproducibility) |
| v2.1.1 main CI | run `52184299250` success (includes `cargo-deny`, tests and blocking Windows reproducibility) |
| Linux ARM64 v2.1 | run `52118810566` success (cross-built, Test Me v11 under QEMU) |
| macOS Intel v2.1 | run `52119437025` success (x86_64-apple-darwin on macos-15, Rosetta smoke + Test Me v11) |
| Release provenance (v2.1.1) | run `52189017031` success; GitHub/Sigstore SLSA provenance v1 for all 16 release files; `gh attestation verify` OK; not code signing |
| Release provenance (v2.2.0) | run `52196658239` success; SLSA provenance v1 for all 16 release files; `gh attestation verify` OK; not code signing |
| Release provenance (v2.3.0) | run `52212942501` success; SLSA release-file provenance v1 for all 16 release files; `gh attestation verify` OK; not code signing |
| Release provenance (v2.4.0) | run `52242109579` success; all 16 release files carry GitHub/Sigstore SLSA release-file provenance v1 and `gh attestation verify` passed for all 16 with signer `attest-release.yml`; not code signing |
| Release provenance (v2.5.0) | run `52267171807` success; all 16 release files carry GitHub/Sigstore SLSA release-file provenance v1 and `gh attestation verify` passed for all 16 with signer `attest-release.yml`; not code signing |
| v2.2.0 builds | platform `52192708944`; Linux ARM64 `52192744504`; Windows ARM64 `52193078207`; macOS arm64 + Intel `52192774805` — success |
| Installer smoke (v2.2.0) | run `52196872621` — all six jobs passed |
| v2.3.0 builds | platform `52211411091`; Linux ARM64 `52211375568`; Windows ARM64 `52211375627`; macOS arm64 + Intel `52211496221` — success |
| Installer smoke (v2.3.0) | run `52213016460` — all six jobs passed |
| v2.4.0 builds | platform `52239654997`; Linux ARM64 `52239658121`; Windows ARM64 `52239661735`; macOS arm64 + Intel `52239665115` — success, at the `v2.4.0` tag |
| Installer smoke (v2.4.0) | run `52242113420` — all six jobs passed on attempt 3: `install.sh` on Linux x86_64/ARM64 and macOS arm64/Intel, `install.ps1` on Windows x64/ARM64. Attempts 1 and 2 lost the macOS ARM64 job to runner unavailability (cancelled after 15 min each) |
| v2.5.0 builds | platform `52253382023`; Linux ARM64 `52253385595`; Windows ARM64 `52253389643`; macOS arm64 + Intel `52265372070` — success, at the `v2.5.0` tag. macOS was retried after runner-capacity cancellations (`52253393381`, `52257841314`, `52260252444`, `52262755502`, each cancelled after 15 min) |
| Installer smoke (v2.5.0) | run `52271630169` — all six jobs passed on attempt 2: `install.sh` on Linux x86_64/ARM64 and macOS arm64/Intel, `install.ps1` on Windows x64/ARM64. Earlier run `52267176119` lost both macOS jobs to runner unavailability (cancelled after 15 min on attempts 1 and 2) |
| v2.0.1 tag CI | run `52107783436` success (includes blocking Windows reproducibility) |
| v2.0 tag CI | run `52102736771` success (includes blocking Windows reproducibility) |
| CLI binary | `sable` (crate package: `sable-cli`) |

The v2.6.0 controlled check produced `52c616ed…` (8,869,376 bytes); the full hash is in
the table above. See the v2.5.0 release notes for the full scope.

Local verification commands:

```powershell
cargo fmt --check
cargo clippy --all-targets --locked --offline -- -D warnings
cargo test --all-targets --locked --offline
cargo test --doc --locked --offline
python scripts/test_me.py --binary target/repro-a/release/sable.exe
python scripts/check_reproducible.py --offline
python scripts/check_docs.py
python scripts/trust_store.py --self-test
python scripts/validate_sbom.py --sbom sbom.cdx.json
```

`check_reproducible.py` is a same-machine controlled check, not a cross-environment
guarantee. Hosted and local hashes are not claimed equal. See
[RELEASE_PROCESS](RELEASE_PROCESS.en.md).

## crates.io and distribution status

- The crates.io name **`sable` is already owned by an unrelated game engine**; this
  project cannot publish `cargo install sable` under that name.
- **`sable-cli` v2.5.0 is published on crates.io** (publish workflow run
  `52254688873` — success; dry run `52254213764`). Earlier runs: v2.4.0
  `52242359100`, v2.3.0 `52211940189`, v2.2.0 `52196655179`, v2.1.1 `52184790171`,
  v2.1.0 `52182405473`. It installs the `sable` binary. Verified from crates.io:
  `cargo install sable-cli --version 2.5.0 --locked` installed `sable 2.5.0 (Beta /
  Experimental)` (local source build, 80.9 s on Windows GNU; it needed `dlltool` on
  PATH).
- `cargo binstall sable-cli --version 2.5.0` first compiled from source (83.8 s)
  because it ran before the v2.5.0 GitHub release existed; after publication the retry
  used the GitHub-release metadata and installed the prebuilt v2.5.0 ZIP in **3.7 s**
  (no source compile), reporting `sable 2.5.0 (Beta / Experimental)`. v2.4.0 took
  2.9 s, v2.3.0 3.1 s and v2.2.0 3.5 s; the v2.1.0 run fell back to source because that
  version had no binstall metadata.
- Other no-clone options remain the release installers (`install.sh` / `install.ps1`),
  the live Homebrew tap, and
  `cargo install --git https://github.com/Edipcm-hash/sable --locked --bin sable`.
- `cargo install --path . --locked --offline` was verified locally for v2.2.0; the
  v2.5.0 Windows GNU release binary passed Test Me v11 (86 checks).
- The manual, opt-in workflow (`.github/workflows/publish-crates.yml`)
  packages/publishes with the `CARGO_REGISTRY_TOKEN` secret. v2.5.0's dry run
  (`52254213764`) and real publish (`52254688873`) both succeeded; v2.1.0, v2.1.1,
  v2.2.0, v2.3.0 and v2.4.0 were published through the same workflow after crates.io e-mail
  verification (the first real run failed with "verified email required" before upload).
- The Homebrew tap is **live** at https://github.com/Edipcm-hash/homebrew-sable
  (v2.5.0; tap commit `247a4c1`). For v2.5.0 the Linux tap CI passed in run
  `52267213102` and macOS 15 Apple Silicon passed in `52267213053`
  (`brew audit --strict --online`/install/smoke). v2.4.0 passed on Linux
  (`52242200522`) and macOS 15 Apple Silicon (`52242200459`); v2.3.0 on Linux
  (`52212988332`) and macOS (`52212988319`); v2.2.0 on Linux (`52196682359`) and macOS
  (`52196682406`). `brew trust` is required for third-party taps.
- winget manifests for `Edipcm.Sable` 2.5.0 are in `packaging/winget/`, pass local
  `winget validate`, and are open as **microsoft/winget-pkgs#519604**. The first
  validation run failed URLs Validation with `NotFound` because the PR was opened
  before the v2.5.0 release was published; the manifest description was updated after
  publication and validation was re-run. At the time of writing checks 01–07 had
  passed; 08–10 (Installation Validation, Installer Metadata Validation, Validation
  Completed) were pending. The
  2.4.0 manifest is **#519512**, the 2.3.0 manifest **#519378** and the 2.1.1 manifest
  **#519258**; all three completed validation checks and CLA and await external review.
  None was merged at the time of writing.
- All seven packages are published for v2.5.0: Linux x86_64/ARM64, macOS Apple
  Silicon/Intel, Windows x64 MSVC/GNU and Windows ARM64 MSVC. v2.5.0 builds: platform
  `52253382023`; Linux ARM64 `52253385595`; Windows ARM64 `52253389643`; macOS
  arm64 + Intel `52265372070` (after runner-capacity retries: `52253393381`,
  `52257841314`, `52260252444`, `52262755502` were cancelled after 15 minutes each).
  The release set is 16 files; all 16 hashes were verified from a fresh download
  (`target/release-v250-download`) and all 16 passed `gh attestation verify` with
  signer `attest-release.yml` (run `52267171807`). Installer smoke run `52271630169`
  passed all six jobs on attempt 2: `install.sh` on Linux x86_64/ARM64 and macOS
  arm64/Intel, `install.ps1` on Windows x64/ARM64. The earlier run `52267176119` lost
  both macOS jobs to runner unavailability (cancelled after 15 minutes on attempts 1
  and 2). The locally built
  Windows GNU package is `bb81b862…` (3,468,214 B) from the reproducible binary
  `45bd23f9…` (8,800,256 B) at tag commit `564ed75…` with a clean tree; it and the
  combined release files are release-file attested only. The six CI-built packages
  carry build-time provenance bound to `refs/tags/v2.5.0`.

## What is in and what is not

**In v2.6.0:** hybrid post-quantum recipient encryption for Sable recipients (X25519 + ML-KEM-768),
hybrid sender signatures (Ed25519 + ML-DSA-65), Argon2id identity protection, chunked
AES-256-GCM, ASCII armor, **classical-only SSH Ed25519 recipients (`-R` / `--ssh-key`, suite 2;
no ML-KEM)**, parallel bounded chunk streaming, `sable rekey`, `sable passwd`, a native
age v1 bridge for classical X25519, scrypt and `ssh-ed25519` recipients with strict
ASCII armor, a classical OpenPGP public-key encrypt/decrypt/verify bridge (rpgp 0.23.1;
explicit certificates only) now including `openpgp-sign` (detached, clearsigned and
signed-only), `openpgp-encrypt --sign-key` signed+encrypted messages and password-based
(symmetric) messages with optional signatures (`--symmetric`), an optional TPM
2.0-sealed passphrase (`tpm-seal`, Windows/Linux), a key-escrow/recovery runbook and
offline N-of-K threshold recovery shares for the identity passphrase (`recovery-split` /
`recovery-combine`; Shamir over GF(256); not a recovery service), build-time SLSA
provenance for the six CI-built platform packages
plus release-file attestations for combined files, local trust store, doctor/quickstart,
deterministic KATs, fuzz targets, SBOM and multi-platform packages.

**Not in v2.6.0:** independent audit/external testing; v3 format with metadata
privacy/forward secrecy/anti-replay; KMS/HSM/ssh-agent integration or hardware-backed
Sable keys; a managed recovery/escrow service, hardware-protected recovery shares,
share refresh or share revocation; production-hardened GUI;
code signing or notarization; a reliable 80% performance target. The age bridge does not
support `age1pq1`, `ssh-rsa` or plugins. OpenPGP web of trust, revocation/expiry policy,
clearsigned plaintext extraction, multiple signers, Argon2 S2K, OpenPGP AEAD/SEIPD v2,
mixed symmetric+recipient messages, smartcard/gpg-agent and RFC 9980 post-quantum
OpenPGP are not supported; the symmetric S2K is iterated-and-salted SHA-256 and is not
memory-hard. Build-time
provenance does not cover the locally built Windows GNU package or combined release
files. TPM sealing is hardware-possession only (no PIN/biometric/PCR policy) and not
hardware-backed Sable keys. SSH recipients exist only as classical-only suite 2 (no
ML-KEM); see
[SSH_KEYS](SSH_KEYS.en.md), [V3_DECISION](V3_DECISION.en.md),
[AGE_INTEROP](AGE_INTEROP.en.md), [OPENPGP_INTEROP](OPENPGP_INTEROP.en.md),
[TPM](TPM.en.md) and the [threat model](THREAT_MODEL.en.md).

## Release history

| Release | Nickname | Notes |
|---|---|---|
| v2.6.0 Beta / Experimental | Zatanna — Threshold Recovery Release | Offline N-of-K threshold recovery shares for the identity passphrase; Shamir over GF(256); independent Python cross-check |
| v2.5.0 Beta / Experimental | Killer Frost — OpenPGP Symmetric Messages Release | Password-based (symmetric) OpenPGP messages with optional signatures; GnuPG 2.4.9 interop |
| v2.4.0 Beta / Experimental | Jericho — OpenPGP Signing & Provenance Release | OpenPGP signing and signed+encrypted messages; build-time SLSA provenance for CI-built platform packages |
| v2.3.0 Beta / Experimental | Blue Beetle — Key Management & Interoperability Release | `passwd`, age scrypt/ssh-ed25519/armor, OpenPGP encrypt/decrypt/verify, TPM-sealed passphrase, TPM/escrow docs |
| v2.2.0 Beta / Experimental | Nightwing — Parallel & age Interop Release | parallel chunk streaming, `rekey`, native age v1 classical X25519 bridge, SLSA release attestation |
| v2.1.1 Beta / Experimental | Bumblebee — Windows ARM64 & dependency refresh | `field-offset 0.3.8`; Windows ARM64; `install.ps1` architecture; binstall metadata |
| v2.1.0 Beta / Experimental | Bumblebee — SSH Classical Recipient Release | `-R`/`--ssh-key` classical-only X25519-SSH suite 2; `ssh-key` dependency; no ML-KEM claim |
| v2.0.1 Beta / Experimental | Terra — ASCII Armor hotfix | armor temp-file fix when system TEMP is unavailable |
| v2.0.0 Beta / Experimental | Terra — Distribution & ASCII Armor Release | armor, Beta label, installers, README/story refresh |
| v1.9.0 Format-Frozen, Unaudited | Speedy — Verification & Prototype Release | memory/cold-cache, pqfe, GUI prototype, fuzz, blocking repro fix |
| v1.8.0 Format-Frozen, Unaudited | Kid Flash — Dependency Migration | rand 0.10 / aes 0.9 / aes-gcm 0.11 / argon2 0.6 |
| v1.7.0 Format-Frozen, Unaudited | Aqualad — Maintenance Release | CI, tooling, benchmark, docs, platform packages |
| v1.6.0 Format-Frozen, Unaudited | Beast Boy — Decision Release | v3 deferred, maintenance mode |
| v1.5.0 Format-Frozen, Unaudited | Cyborg | interop decision, benchmark baseline |
| v1.4.0 Format-Frozen, Unaudited | Starfire | local trust store, `--trusted` |
| v1.3.0 Format-Frozen, Unaudited | Raven | `doctor`, `quickstart`, Test Me #4 |
| v1.2.0 Format-Frozen, Unaudited | Buttercup — Security Update | passphrase/DACL hardening, `--require-signature` |
| v1.1.0 Stable Untested | Blossom | licenses, SMT framing, multi-OS fuzz |
| v1.0.0 Stable Untested | Robin | frozen format/API/JSON baseline |
| vB-0.1–vB-0.9 Beta | Mordecai … Johnny Bravo | beta train; see release notes |
| v0.1.0–v0.9.0 alpha | Finn … Bubbles | MVP → verify/JSON |

All release notes: [release-notes/README](../release-notes/README.en.md). Historical
notes keep the label that applied at that release.

## Historical notes

- Historical research and verification records: [docs/research](research/README.en.md).
- The repository no longer contains a `lab/` directory. The experimental SL-128
  research lives in [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab)
  and is not linked into Sable.
- See [BENCHMARK](BENCHMARK.en.md) for v1.8 measurements and memory/cold-cache checks,
  and [TEST_ME](TEST_ME.en.md) for the functional smoke-test scope.
