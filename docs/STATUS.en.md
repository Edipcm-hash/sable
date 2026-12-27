# Sable — engineering status

> [Türkçe](STATUS.md) | **English**

**Status:** **v2.1.1 Beta / Experimental (Bumblebee — Windows ARM64 & dependency refresh)**.
Not independently audited or externally tested; do not use for production secrets.
The v1.0–v1.9 "Format-Frozen, Unaudited" label is historical; the format may change
while the Beta / Experimental label is active.

The user-facing quickstart is in the [README](../README.md). This page is the
engineering evidence and release history that used to sit in the README.

## Current checks (v2.1.1)

| Check | Result |
|---|---|
| Rust tests | **71 Windows / 73 Unix** (three Unix-only; includes 2 armor unit tests) |
| Test Me v11 smoke | 86 checks |
| ACVP vectors | 115 partial NIST projections (not a certification) |
| SMT framing checks | 7 (Z3 model level) |
| Fuzz v2.1.1 | 120 s/target × 7 targets; Ubuntu + Windows run `52119427857`, macOS-15 run `52123744570` — all passed |
| Fuzz (v1.8 deps) | 180 s/target × 7 targets × 3 OS; run `52090590125` passed |
| SBOM | CycloneDX 1.5, root `sable-cli@2.1.1`, 142 components / 143 nodes |
| Controlled local binary | `9e36cce368d304cc96b91d48d399385b75841e01b72e64037e815727732951de` — 1,922,560 B |
| Hosted Windows reproducibility | GNU-host Rust 1.100.0 pinned; two builds byte-identical in run `52094140380` (`6d62866a…`); blocking |
| v2.1.0 tag CI | run `52111447244` success (includes blocking Windows reproducibility) |
| Linux ARM64 v2.1 | run `52118810566` success (cross-built, Test Me v11 under QEMU) |
| macOS Intel v2.1 | run `52119437025` success (x86_64-apple-darwin on macos-15, Rosetta smoke + Test Me v11) |
| v2.0.1 tag CI | run `52107783436` success (includes blocking Windows reproducibility) |
| v2.0 tag CI | run `52102736771` success (includes blocking Windows reproducibility) |
| CLI binary | `sable` (crate package: `sable-cli`) |

The v2.0 controlled check produced `9e36cce3…` (1,922,560 bytes); the full hash is in
the table above. See the v2.0 release notes for the full scope.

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
- **`sable-cli` v2.1.1 is published on crates.io** (created 27 December 2026 UTC;
  28 December local; publish workflow run `52182405473` — success). It installs the
  `sable` binary. Verified from crates.io: `cargo install sable-cli --version 2.1.1`
  installed `sable 2.1.1 (Beta / Experimental)`. `cargo binstall sable-cli` was not
  separately exercised.
- Other no-clone options remain the release installers (`install.sh` / `install.ps1`),
  the live Homebrew tap, and
  `cargo install --git https://github.com/Edipcm-hash/sable --locked --bin sable`.
- `cargo install --path . --locked --offline` was verified locally: it installed
  `sable.exe` and reports `sable 2.1.1 (Beta / Experimental)` (v2.0.1 was also verified earlier).
- `cargo publish --dry-run --allow-dirty` on v2.1.1 packaged 306 files and verified the
  package (v2.0.0 dry-run: 287 files, 8.8 MiB). The manual, opt-in workflow
  (`.github/workflows/publish-crates.yml`) packages/publishes with the
  `CARGO_REGISTRY_TOKEN` secret; after crates.io email verification it published
  v2.1.1 (the first real run failed with "verified email required" before upload).
- The Homebrew tap is **live** at https://github.com/Edipcm-hash/homebrew-sable
  (v2.1.1, macOS arm64/Intel + Linux x86_64/arm64); CI run `52120932699` passed
  `brew audit --strict --online`, installed from the tap and smoke-tested
  `sable 2.1.1 (Beta / Experimental)` on Linux. `brew trust` is required for
  third-party taps. winget manifests for `Edipcm.Sable` 2.1.1 are in
  `packaging/winget/` and pass local `winget validate`; **not submitted** to
  `microsoft/winget-pkgs` yet. See [packaging](../packaging/README.md).
- Both macOS Apple Silicon and macOS Intel packages are now published (Intel cross-built
  and Rosetta-tested, run `52119437025`), as is Linux ARM64 (run `52118810566`). The
  Windows installer was exercised against the published
  v2.1.1 MSVC asset and installed `sable 2.1.1 (Beta / Experimental)`; the published
  v2.1.1 binary passed Test Me v11 (86 checks) and a signed+armored SSH recipient
  encrypt → verify → decrypt flow with `--ssh-key` and `ssh-keygen`-generated Ed25519 keys.
  `install.sh` was tested on Ubuntu against v2.1.1 (run `52120961924`, success; also
  `52119166449`); it now
  selects Linux ARM64 on `aarch64` and macOS Intel on `Darwin:x86_64`; v2.0.1 was tested
  earlier (run `52110260382`).

## What is in and what is not

**In:** hybrid post-quantum recipient encryption for Sable recipients (X25519 + ML-KEM-768),
hybrid sender signatures (Ed25519 + ML-DSA-65), Argon2id identity protection, chunked
AES-256-GCM, ASCII armor, **classical-only SSH Ed25519 recipients (`-R` / `--ssh-key`, suite 2;
no ML-KEM)**, local trust store, doctor/quickstart, deterministic KATs, fuzz targets,
SBOM and multi-platform packages.

**Not in v2.1:** independent audit/external testing, OpenPGP/RFC 9980, v3 format with
metadata privacy/forward secrecy/anti-replay, KMS/HSM/TPM integration, parallel chunk
streaming, key recovery/escrow, production-hardened GUI. SSH recipients exist only as
classical-only suite 2 (no ML-KEM); see [SSH_KEYS](SSH_KEYS.en.md),
[V3_DECISION](V3_DECISION.en.md) and the [threat model](THREAT_MODEL.en.md).

## Release history

| Release | Nickname | Notes |
|---|---|---|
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

- The repository no longer contains a `lab/` directory. The experimental SL-128
  research lives in [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab)
  and is not linked into Sable.
- See [BENCHMARK](BENCHMARK.en.md) for v1.8 measurements and memory/cold-cache checks,
  and [TEST_ME](TEST_ME.en.md) for the functional smoke-test scope.
