# Sable — engineering status

> [Türkçe](STATUS.md) | **English**

**Status:** **v2.3.0 Beta / Experimental (Blue Beetle — Key Management & Interoperability Release)**.
Not independently audited or externally tested; do not use for production secrets.
The v1.0–v1.9 "Format-Frozen, Unaudited" label is historical; the format may change
while the Beta / Experimental label is active.

The user-facing quickstart is in the [README](../README.md). This page is the
engineering evidence and release history that used to sit in the README.

> **Unreleased on main after v2.3.0:** `openpgp-sign` (detached, clearsigned and
> signed-only) and signed+encrypted messages (`openpgp-encrypt --sign-key`), with their
> Rust/CLI/GnuPG interoperability coverage, are on main. They are not in the published
> v2.3.0 artifacts; the v2.3.0 rows and release history below remain the release
> evidence. Main CI run `52228319903` (code commit `39f2d08`) is green across all ten
> jobs; the Unix test job ran 100 Rust tests including doctest and reported
> `openpgp interop: failures=0`, `age testkit: passed=128 skipped=19`, and Test Me 86.

> **Unreleased build-time provenance (after v2.3.0):** the package build workflows now
> emit build-time SLSA provenance for their artifacts (see
> [PROVENANCE](PROVENANCE.en.md)). On commit `0f4a82a`, `platform-build.yml` run
> `52231390878` (Linux x86_64 GNU, macOS native, Windows x86_64 MSVC),
> `linux-arm64.yml` run `52231391169` and `windows-arm64.yml` run `52231390977` all
> succeeded. The first `macos-v230.yml` attempt (`52231421815`) was cancelled after 15
> minutes because GitHub could not allocate a macOS arm64 runner; retry `52233700013`
> succeeded. `gh attestation verify` passed for all seven CI-built ZIPs (six target
> labels) and showed the build workflow as `buildSignerURI` with `buildSignerDigest`
> `0f4a82a`. The locally built Windows GNU package and combined release files remain
> release-file attested.

## Current checks (v2.3.0)

| Check | Result |
|---|---|
| Rust tests | **93 Windows / 96 Unix** (three Unix-only) |
| Test Me v11 smoke | 86 checks |
| ACVP vectors | 115 partial NIST projections (not a certification) |
| SMT framing checks | 7 (Z3 model level) |
| Fuzz v2.2.0 | 120 s/target × 7 targets; Ubuntu + Windows passed in run `52119427857` (macOS job cancelled there) and macOS-15 passed on rerun `52123744570`; no new v2.3.0 campaign for rpgp/TPM paths |
| Fuzz (v1.8 deps) | 180 s/target × 7 targets × 3 OS; run `52090590125` passed |
| SBOM | CycloneDX 1.5, root `sable-cli@2.3.0`, 255 components / 256 nodes |
| Controlled local binary | `78049f5e36c7b4552e7c7fd0456a1f587321635ca89b96ebec89209290f396e3` — 8,363,008 B |
| Hosted Windows reproducibility | GNU-host Rust 1.100.0 pinned; blocking. v2.3.0 run `52211372969`: two builds byte-identical (`b32327fe…`, 8,370,688 B); v2.2.0 run `52094140380` (`6d62866a…`) |
| v2.3.0 main CI | run `52211372969` success (includes `cargo-deny`, tests, age testkit 128 passed / 19 PQ skipped, GnuPG OpenPGP interop, Test Me 86 and blocking Windows reproducibility) |
| v2.1.0 tag CI | run `52111447244` success (includes blocking Windows reproducibility) |
| v2.2.0 main CI | run `52192706401` success (includes `cargo-deny`, tests and blocking Windows reproducibility) |
| v2.1.1 main CI | run `52184299250` success (includes `cargo-deny`, tests and blocking Windows reproducibility) |
| Linux ARM64 v2.1 | run `52118810566` success (cross-built, Test Me v11 under QEMU) |
| macOS Intel v2.1 | run `52119437025` success (x86_64-apple-darwin on macos-15, Rosetta smoke + Test Me v11) |
| Release provenance (v2.1.1) | run `52189017031` success; GitHub/Sigstore SLSA provenance v1 for all 16 release files; `gh attestation verify` OK; not code signing |
| Release provenance (v2.2.0) | run `52196658239` success; SLSA provenance v1 for all 16 release files; `gh attestation verify` OK; not code signing |
| Release provenance (v2.3.0) | run `52212942501` success; SLSA release-file provenance v1 for all 16 release files; `gh attestation verify` OK; not code signing |
| v2.2.0 builds | platform `52192708944`; Linux ARM64 `52192744504`; Windows ARM64 `52193078207`; macOS arm64 + Intel `52192774805` — success |
| Installer smoke (v2.2.0) | run `52196872621` — all six jobs passed |
| v2.3.0 builds | platform `52211411091`; Linux ARM64 `52211375568`; Windows ARM64 `52211375627`; macOS arm64 + Intel `52211496221` — success |
| Installer smoke (v2.3.0) | run `52213016460` — all six jobs passed |
| v2.0.1 tag CI | run `52107783436` success (includes blocking Windows reproducibility) |
| v2.0 tag CI | run `52102736771` success (includes blocking Windows reproducibility) |
| CLI binary | `sable` (crate package: `sable-cli`) |

The v2.3.0 controlled check produced `78049f5e…` (8,363,008 bytes); the full hash is in
the table above. See the v2.3.0 release notes for the full scope.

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
- **`sable-cli` v2.3.0 is published on crates.io** (publish workflow run
  `52211940189` — success; v2.2.0 was `52196655179`, v2.1.1 `52184790171`, v2.1.0
  `52182405473`). It installs the `sable` binary. Verified from crates.io:
  `cargo install sable-cli --version 2.3.0` installed `sable 2.3.0 (Beta /
  Experimental)` (local source build, 1m 21s).
- `cargo binstall sable-cli --version 2.3.0` used the GitHub-release metadata and
  installed the prebuilt v2.3.0 ZIP in **3.1 s** (no source compile), reporting `sable
  2.3.0 (Beta / Experimental)`. v2.2.0 took 3.5 s; the v2.1.0 run fell back to source
  because that version had no binstall metadata.
- Other no-clone options remain the release installers (`install.sh` / `install.ps1`),
  the live Homebrew tap, and
  `cargo install --git https://github.com/Edipcm-hash/sable --locked --bin sable`.
- `cargo install --path . --locked --offline` was verified locally for v2.2.0; the
  v2.3.0 release binary passed Test Me v11.
- The manual, opt-in workflow (`.github/workflows/publish-crates.yml`)
  packages/publishes with the `CARGO_REGISTRY_TOKEN` secret. v2.3.0's dry run
  (`52211589921`) and real publish (`52211940189`) both succeeded; v2.1.0, v2.1.1 and
  v2.2.0 were published through the same workflow after crates.io e-mail verification
  (the first real run failed with "verified email required" before upload).
- The Homebrew tap is **live** at https://github.com/Edipcm-hash/homebrew-sable
  (v2.3.0). v2.3.0 tap CI passed on Linux (`52212988332`) and macOS 15 Apple Silicon
  (`52212988319`): `brew audit --strict --online`/install/smoke. v2.2.0 passed on Linux
  (`52196682359`) and macOS (`52196682406`). `brew trust` is required for third-party
  taps.
- winget manifests for `Edipcm.Sable` 2.3.0 are in `packaging/winget/`, pass local
  `winget validate`, and are open as **microsoft/winget-pkgs#519378**. The earlier
  2.1.1 manifest is **#519258** (CLA accepted and validation completed). Neither was
  merged at the time of writing.
- All seven packages are published for v2.3.0: Linux x86_64/ARM64, macOS Apple
  Silicon/Intel, Windows x64 MSVC/GNU and Windows ARM64 MSVC. v2.3.0 builds: platform
  `52211411091`; Linux ARM64 `52211375568`; Windows ARM64 `52211375627`; macOS
  arm64 + Intel `52211496221`. Installer smoke run `52213016460` passed all six jobs:
  `install.sh` on Linux x86_64/ARM64 and macOS arm64/Intel, `install.ps1` on Windows
  x64/ARM64. The published v2.3.0 binary passed Test Me v11 (86 checks); the SSH
  signed+armored flow remains covered by the same tests.

## What is in and what is not

**In v2.3.0:** hybrid post-quantum recipient encryption for Sable recipients (X25519 + ML-KEM-768),
hybrid sender signatures (Ed25519 + ML-DSA-65), Argon2id identity protection, chunked
AES-256-GCM, ASCII armor, **classical-only SSH Ed25519 recipients (`-R` / `--ssh-key`, suite 2;
no ML-KEM)**, parallel bounded chunk streaming, `sable rekey`, `sable passwd`, a native
age v1 bridge for classical X25519, scrypt and `ssh-ed25519` recipients with strict
ASCII armor, a classical OpenPGP public-key encrypt/decrypt/verify bridge (rpgp 0.23.1;
explicit certificates only), an optional TPM 2.0-sealed passphrase (`tpm-seal`,
Windows/Linux), a key-escrow/recovery runbook (not a recovery service), SLSA release-file
attestation, local trust store, doctor/quickstart, deterministic KATs, fuzz targets,
SBOM and multi-platform packages.

**Not in v2.3.0:** independent audit/external testing; v3 format with metadata
privacy/forward secrecy/anti-replay; KMS/HSM/ssh-agent integration or hardware-backed
Sable keys; passphrase recovery and a managed escrow service; production-hardened GUI;
code signing or notarization; a reliable 80% performance target. The age bridge does not
support `age1pq1`, `ssh-rsa` or plugins. OpenPGP signing and signed+encrypted messages
(added on main after v2.3.0), a web of trust, revocation/expiry policy, clearsigned
plaintext extraction, symmetric-only messages, smartcard/gpg-agent and RFC 9980
post-quantum OpenPGP are not in v2.3.0. TPM sealing is hardware-possession only (no
PIN/biometric/PCR policy) and not hardware-backed Sable keys. SSH recipients exist only
as classical-only suite 2 (no ML-KEM); see
[SSH_KEYS](SSH_KEYS.en.md), [V3_DECISION](V3_DECISION.en.md),
[AGE_INTEROP](AGE_INTEROP.en.md), [OPENPGP_INTEROP](OPENPGP_INTEROP.en.md),
[TPM](TPM.en.md) and the [threat model](THREAT_MODEL.en.md).

## Release history

| Release | Nickname | Notes |
|---|---|---|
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
