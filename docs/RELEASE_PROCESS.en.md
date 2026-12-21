# Sable release process — v1.0 Stable Untested

> [Türkçe](RELEASE_PROCESS.md) | **English**

This document describes the steps for validating, packaging and publishing a Sable
release in a reproducible way. **Stable Untested — no independent external audit; do not use in production.**
Artifacts and checksums help with integrity checking; they are not an independent
security approval, digital signature or SLSA provenance.

## 1. Release identity and source state

- Visible name: `v1.0 Stable Untested` (beta names remain in historical notes)
- Git tag and branch: `vB-<x.y>-beta`
- Cargo version: `0.<x>.0-beta.1`; the tag mapping is checked by `package_release.py`.
- Release notes: `release-notes/RELEASE_NOTES_vB-<x.y>-beta.md` and `.en.md`; index
  `release-notes/README(.en).md`.
- The working tree must be clean; the release commit and tag must point to the same
  commit.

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
python scripts/check_reproducible.py --offline
cargo build --release --locked --offline
python scripts/test_me.py --binary target/release/sable.exe
```

- SBOM: CycloneDX 1.5; `validate_sbom.py` checks structural consistency (root Cargo
  version, unique `bom-ref`, a dependency node for every component, no unknown target).
  Optional `--schema <bom-1.5.schema.json>` also applies the official JSON Schema
  (requires the `jsonschema` Python package); this passed in local validation.
- `check_reproducible.py` compares two release builds on the same machine/toolchain; it
  is not a cross-environment guarantee.
- CI runs test, Test Me smoke, SBOM generation/diff, SBOM consistency validation,
  official CycloneDX 1.5 JSON-Schema validation, packaging smoke, `cargo deny`,
  audit and reproducible jobs on Linux. The Windows CI job runs tests on
  `windows-latest` (MSVC host); the published artifact is built separately in the
  local development environment for the `x86_64-pc-windows-gnu` target.

## 3. Packaging and checksums

The Windows x86_64 GNU artifact is produced in this development environment:

```powershell
python scripts/package_release.py --tag vB-0.6-beta `
  --binary target/release/sable.exe --target-label windows-x86_64-gnu
```

Outputs under `target/release-artifacts/`:

By default `package_release.py` requires the tag to exist, point at HEAD, and the
working tree to be clean; the CI packaging smoke intentionally uses
`--allow-untagged`. `--allow-dirty` is only for local trials and is recorded as
`working_tree_dirty: true` in the manifest.

- `sable-vB-0.6-beta-windows-x86_64-gnu.zip` — `sable.exe`, `sbom.cdx.json`,
  `RELEASE_MANIFEST.json`, README (EN/TR), SECURITY (TR/EN), and release notes if present.
- `RELEASE_MANIFEST.json` — tag, Cargo version, commit, target, rustc version,
  binary/SBOM SHA-256 values and warning.
- `sbom.cdx.json` — copy for the release.
- `SHA256SUMS` — `sha256sum -c` compatible lines for the archive, SBOM and manifest.

The ZIP is written with fixed timestamps (1980-01-01) and sorted entries; this makes
reproduction easier but is not a cross-platform guarantee. `SHA256SUMS` is **not
signed**; obtain it from a trusted channel.

## 4. Adding to the GitHub release

1. Push the commit and annotated tag: `vB-0.6-beta` / `refs/heads/vB-0.6-beta`.
2. Do not publish before CI is green.
3. Create the release with `--prerelease` and `release-notes/RELEASE_NOTES_vB-0.6-beta.md`.
4. Attach artifacts: zip, `SHA256SUMS`, `RELEASE_MANIFEST.json`, `sbom.cdx.json`.
5. Verify the published assets:

```powershell
gh release view vB-0.6-beta --json assets --jq '.assets[].name'
Get-FileHash -Algorithm SHA256 .\target\release-artifacts\sable-vB-0.6-beta-windows-x86_64-gnu.zip
Get-Content .\target\release-artifacts\SHA256SUMS
```

On Linux: `cd <artifacts> && sha256sum -c SHA256SUMS`.

## 5. Scope and limits

- The archive contains only the **Windows x86_64 GNU** binary; other platforms need
  separate builds/artifacts.
- Code signing, signed checksums, SLSA/build provenance, independent rebuilds and
  external audit are **not** present. These remain under evaluation in the v1.0 roadmap.
- `RELEASE_MANIFEST.json` records the environment and hashes; it does not by itself
  prove that the artifact came from a trusted source.
- Checksum verification only checks download integrity; it does not protect against a
  malicious publisher.

## 6. Relation to v1.0

This process implements the vB-0.6 supply-chain step of the
`v1.0 Stable Untested` roadmap ([ROADMAP_v1.0_STABLE_UNTESTED.en.md](ROADMAP_v1.0_STABLE_UNTESTED.en.md)).
v1.0 still needs external audit, comprehensive testing and human review; the
`Stable` label does not cover them.
