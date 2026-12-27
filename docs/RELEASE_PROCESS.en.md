# Sable release process — v2.1 (Bumblebee — SSH Classical Recipient Release)

> [Türkçe](RELEASE_PROCESS.md) | **English**

This document describes how a Sable release is validated, packaged and published.
**Beta / Experimental: there is no independent external audit; do not use in
production.** Checksums and manifests help with integrity checking. Current release
assets are not code-signed; see §4.

## 1. Release identity and source state

- Visible name: `v2.1 Beta / Experimental (Bumblebee — SSH Classical Recipient Release)`.
  Earlier names remain in historical notes (v2.0.1 Terra, v1.8 Kid Flash, v1.7 Aqualad, v1.6 Beast Boy, v1.5 Cyborg, v1.4 Starfire,
  v1.3 Raven, v1.2 Buttercup, v1.1 Blossom, v1.0 Robin).
- Git tag: `v2.1.0`; the release commit and tag must point to the same commit.
- Cargo version: `2.1.0`; `package_release.py` checks the tag mapping.
- Release notes: `release-notes/RELEASE_NOTES_v2.1.md` and `.en.md`; index
  `release-notes/README(.en).md`.
- The working tree must be clean. Build from a checked-out tag or a commit whose
  `Cargo.toml` version matches the tag.

## 2. Verification

```powershell
.\scripts\build.ps1 fmt
.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings
.\scripts\build.ps1 test --offline --locked --quiet
cargo test --doc --offline --locked
cargo check --all-targets --target x86_64-unknown-linux-gnu --offline
cargo deny check
python scripts/generate_sbom.py --output sbom.cdx.json
git diff --exit-code -- sbom.cdx.json
python scripts/validate_sbom.py --sbom sbom.cdx.json
python scripts/check_docs.py
python scripts/trust_store.py --self-test
python scripts/check_reproducible.py --offline
cargo build --release --locked --offline
python scripts/test_me.py --binary target/release/sable.exe
```

- SBOM: CycloneDX 1.5; `validate_sbom.py` checks structural consistency (root Cargo
  version, unique `bom-ref`, a dependency node for every component, no unknown target,
  valid JSON types, non-empty components and root reachability). Optional
  `--schema <bom-1.5.schema.json>` applies the official JSON Schema (requires the
  `jsonschema` Python package).
- `check_reproducible.py` compares two release builds on the same machine and
  toolchain; it is not a cross-environment guarantee. With
  `--bundle-dir target/release-artifacts` it also checks LF `SHA256SUMS`, the manifest
  binary hash/size, and that the archive's binary, SBOM and manifest match the checked
  build.
- `check_docs.py` checks local Markdown links, Cargo/SBOM/Test Me version agreement,
  current Test Me count mentions, the SECURITY support tables and the README
  reproducible-hash claim.
- CI runs: `test` (fmt, docs check, trust-store self-test, Python helper checks,
  clippy, tests, doc tests, release build, Test Me, SBOM generation/validation,
  packaging smoke), `windows-test` (MSVC host), `audit`, `deny`, `formal`,
  `timing-probes` (indicative, non-blocking), `reproducible`, `reproducible-windows`
  (GNU-host Rust 1.100.0 pinned; blocking; the two hosted builds are byte-identical
  in run `52094140380`), `osv-scan`, and the separate multi-OS `fuzz` workflow.
- `platform-build.yml` builds and smoke-tests Linux x86_64 GNU, macOS native and
  Windows x86_64 MSVC packages. For a release, dispatch it at the release tag with
  `release_tag=<tag>`; its artifacts are promoted to release assets.

## 3. Packaging and checksums

**Windows x86_64 GNU (primary package, controlled local build):**

```powershell
python scripts/package_release.py --tag v2.1.0 `
  --binary target/repro-a/release/sable.exe --target-label windows-x86_64-gnu
```

Outputs under `target/release-artifacts/`: `sable-v2.1.0-windows-x86_64-gnu.zip`,
`RELEASE_MANIFEST.json`, `sbom.cdx.json` and `SHA256SUMS`. The ZIP contains
`sable.exe`, `sbom.cdx.json`, `RELEASE_MANIFEST.json`, README (EN/TR), SECURITY
(TR/EN), `LICENSE-MIT`, `LICENSE-APACHE` and the release notes.

**Other platforms (CI artifacts):**

```powershell
gh workflow run platform-build.yml --ref v2.1.0 -f release_tag=v2.1.0
```

Each artifact directory (`sable-build-linux-x86_64-gnu`, `sable-build-macos-native`,
`sable-build-windows-x86_64-msvc`) contains its own
`sable-v2.1.0-<target>.zip`, `RELEASE_MANIFEST.json`, `sbom.cdx.json` and
`SHA256SUMS`. Each package has the same layout as the Windows GNU ZIP.

**Release assets:** attach all four ZIPs, the Windows GNU `RELEASE_MANIFEST.json`,
per-platform manifests renamed `RELEASE_MANIFEST-<target>.json`,
`sbom.cdx.json`, and one top-level `SHA256SUMS` covering the attached files. Update
`SHA256SUMS` after combining the platform outputs. `--allow-untagged` is used only by
CI smoke builds; `--allow-dirty` is only for local trials and is recorded as
`working_tree_dirty: true`. ZIPs use fixed timestamps (1980-01-01) and sorted entries.

**Signing status:** v1.2 release artifacts were SSH-signed with
`release-keys/sable-release.pub`; that was integrity evidence for that release, not
code signing or SLSA. The v2.0 assets include no signature bundle. Do not describe them
as SSH-signed, code-signed or SLSA-attested.

## 4. Publishing the GitHub release

1. Push the release commit and annotated tag `v2.1.0`.
2. Wait until required CI jobs are green.
3. Dispatch `platform-build.yml` at `v2.1.0` with `release_tag=v2.1.0`; download the
   three platform artifacts and build the Windows GNU package locally at the tag.
4. Create the normal (not prerelease) v2.1 release from
   `release-notes/RELEASE_NOTES_v2.1.md`; the title includes
   `Beta / Experimental (Terra — Distribution & ASCII Armor Release)`.
5. Attach the four ZIPs, manifests, `sbom.cdx.json` and combined `SHA256SUMS`.
6. Verify:

```powershell
gh release view v2.1.0 --json assets --jq '.assets[].name'
Get-FileHash -Algorithm SHA256 .\target\release-artifacts\sable-v2.1.0-windows-x86_64-gnu.zip
Get-Content .\target\release-artifacts\SHA256SUMS
```

On Linux: `cd <artifacts> && sha256sum -c SHA256SUMS`. Run
`python scripts/check_reproducible.py --offline --bundle-dir target/release-artifacts`
before uploading, and verify downloaded assets again.

## 5. Scope and limits

- v2.1 publishes four packages: Windows x86_64 GNU, Linux x86_64 GNU, macOS native and
  Windows x86_64 MSVC. The Windows GNU package is built in the controlled local
  environment; the other three are built by GitHub Actions on their respective
  runners.
- There is no code signing, SLSA/build provenance, independent rebuild or external
  audit. v1.2's SSH signatures were specific to that release's assets.
- Manifests record the environment and hashes; they do not by themselves prove the
  artifact came from a trusted source. Checksum verification checks download integrity
  only; it does not protect against a malicious publisher.
- A controlled local Windows GNU rebuild is byte-identical. The hosted Windows GNU
  job pins GNU-host Rust 1.100.0; its two builds are byte-identical. The earlier
  differing hashes (24 bytes: PE TimeDateStamp, repeated timestamps and the RSDS PDB
  GUID) were traced to the default MSVC-host toolchain targeting windows-gnu. The
  hosted hash (`6d62866a…`) is not claimed to equal the local controlled hash
  (`f505ad50…`); cross-environment hash equality is not claimed.
- macOS artifacts are native (`macos-native`) runner builds and are not universal
  binaries. Windows MSVC is not the controlled reproducible GNU package.

## 6. Relation to v1.6 / v2.1

v1.6 closed the 24-week plan: v1/v2 formats stay frozen, v3 is deferred and the
project moved to maintenance mode. v1.7 was the first maintenance release; v1.8
migrated the crypto and RNG dependencies (rand 0.10, aes 0.9, aes-gcm 0.11, argon2
0.6, ghash 0.6, polyval 0.7); v2.1 adds explicit classical-only SSH Ed25519 recipients; v2.0 added bounded-memory/cold-cache checks, the pqfe
benchmark, a Tkinter GUI prototype, a fuzz run and the Windows reproducibility fix.
None adds wire, identity, CLI or JSON changes. The v3 reopening conditions are in
[V3_DECISION.en.md](V3_DECISION.en.md) and [ROADMAP_NEXT.en.md](ROADMAP_NEXT.en.md).
External audit, comprehensive external testing and expert review remain absent;
`Beta / Experimental` does not cover them.

See also: [README](../README.md), [SECURITY](../SECURITY.en.md),
[COMPATIBILITY](COMPATIBILITY.en.md), [BENCHMARK](BENCHMARK.en.md).
