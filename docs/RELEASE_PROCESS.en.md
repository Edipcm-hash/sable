# Sable release process — v1.6 (Beast Boy — Decision Release)

> [Türkçe](RELEASE_PROCESS.md) | **English**

This document describes how a Sable release is validated, packaged and published.
**Format-Frozen, Unaudited: there is no independent external audit; do not use in
production.** Checksums and a manifest help with integrity checking. Current release
assets are not code-signed; see §4.

## 1. Release identity and source state

- Visible name: `v1.6 Format-Frozen, Unaudited (Beast Boy — Decision Release)`
  (earlier names remain in historical notes: v1.5 Cyborg, v1.4 Starfire, v1.3 Raven,
  v1.2 Buttercup, v1.1 Blossom, v1.0 Robin).
- Git tag: `v1.6.0`; the release commit and tag must point to the same commit.
- Cargo version: `1.6.0`; `package_release.py` checks the tag mapping.
- Release notes: `release-notes/RELEASE_NOTES_v1.6.md` and `.en.md`; index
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
- CI runs: `test` (fmt, docs check, clippy, tests, doc tests, release build, Test Me,
  SBOM generation/validation, packaging smoke), `windows-test` (MSVC host),
  `audit`, `deny`, `formal`, `timing-probes` (indicative, non-blocking),
  `reproducible`, `reproducible-windows` (hosted runner showed differing hashes and is
  non-blocking/diagnostic), `osv-scan`, and the separate multi-OS `fuzz` workflow.
- `platform-build.yml` builds and smoke-tests Linux x86_64, macOS native and Windows
  MSVC binaries and uploads them as CI artifacts. They are not release assets unless a
  release explicitly promotes them with their own manifest and checksums.

## 3. Packaging and checksums

The published v1.6 artifact is the Windows x86_64 GNU package, produced at the release
commit:

```powershell
python scripts/package_release.py --tag v1.6.0 `
  --binary target/repro-a/release/sable.exe --target-label windows-x86_64-gnu
```

Outputs under `target/release-artifacts/`:

- `sable-v1.6.0-windows-x86_64-gnu.zip`: `sable.exe`, `sbom.cdx.json`,
  `RELEASE_MANIFEST.json`, README (EN/TR), SECURITY (TR/EN), `LICENSE-MIT`,
  `LICENSE-APACHE`, and release notes if present.
- `RELEASE_MANIFEST.json`: tag, Cargo version, commit, target, rustc version,
  binary/SBOM SHA-256 values and warning.
- `sbom.cdx.json`: copy for the release.
- `SHA256SUMS`: LF, ASCII, `sha256sum -c` compatible lines for the archive, SBOM and
  manifest.

By default `package_release.py` requires the tag to exist, point at HEAD, and the
working tree to be clean; the CI packaging smoke uses `--allow-untagged`.
`--allow-dirty` is only for local trials and is recorded as `working_tree_dirty: true`
in the manifest. The ZIP uses fixed timestamps (1980-01-01) and sorted entries.

**Signing status:** v1.2 release artifacts were SSH-signed with
`release-keys/sable-release.pub`; that was integrity evidence for that release, not
code signing or SLSA. The current v1.6 release assets are the ZIP, `SHA256SUMS`,
`RELEASE_MANIFEST.json` and `sbom.cdx.json`; they do not include a signature bundle.
Do not describe them as SSH-signed, code-signed or SLSA-attested.

## 4. Adding to the GitHub release

1. Push the release commit and annotated tag `v1.6.0`.
2. Do not publish before the required CI jobs are green. The non-blocking
   `reproducible-windows` job is diagnostic only.
3. Create the normal (not prerelease) v1.6 release from
   `release-notes/RELEASE_NOTES_v1.6.md`; the title includes
   `Format-Frozen, Unaudited (Beast Boy — Decision Release)`.
4. Attach: ZIP, `SHA256SUMS`, `RELEASE_MANIFEST.json`, `sbom.cdx.json`.
5. Verify the published assets:

```powershell
gh release view v1.6.0 --json assets --jq '.assets[].name'
Get-FileHash -Algorithm SHA256 .\target\release-artifacts\sable-v1.6.0-windows-x86_64-gnu.zip
Get-Content .\target\release-artifacts\SHA256SUMS
```

On Linux: `cd <artifacts> && sha256sum -c SHA256SUMS`. After packaging, run
`python scripts/check_reproducible.py --offline --bundle-dir target/release-artifacts`
and verify downloaded assets again.

## 5. Scope and limits

- The published release archive contains only the **Windows x86_64 GNU** binary.
  Linux x86_64, macOS native and Windows MSVC builds exist as CI artifacts from
  `platform-build.yml`; they are not attached to releases yet.
- There is no code signing, SLSA/build provenance, independent rebuild or external
  audit. v1.2's SSH signatures were specific to that release's assets.
- `RELEASE_MANIFEST.json` records the environment and hashes; it does not by itself
  prove the artifact came from a trusted source.
- Checksum verification checks download integrity only; it does not protect against a
  malicious publisher.
- A controlled local rebuild is byte-identical. The hosted Windows GNU
  reproducibility job produced different hashes on the GitHub runner and is kept
  non-blocking. Local controlled builds use LLVM dlltool while the runner copies
  MSYS2 GNU dlltool; that difference has not been isolated as the cause. Do not claim
  cross-environment reproducibility on Windows.

## 6. Relation to v1.6

v1.6 closes the 24-week plan: v1/v2 formats stay frozen, v3 is deferred and the
project moves to maintenance mode. The v1.6 decision and v3 reopening conditions are
in [V3_DECISION.en.md](V3_DECISION.en.md) and
[ROADMAP_NEXT.en.md](ROADMAP_NEXT.en.md). External audit, comprehensive external
testing and expert review remain absent; `Format-Frozen, Unaudited` does not cover
them.

See also: [README](../README.md), [SECURITY](../SECURITY.en.md),
[COMPATIBILITY](COMPATIBILITY.en.md), [BENCHMARK](BENCHMARK.en.md).
