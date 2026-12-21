# Sable release process — v1.1 Stable Untested (Blossom)

> [Türkçe](RELEASE_PROCESS.md) | **English**

This document describes the steps for validating, packaging and publishing a Sable
release in a reproducible way. **Stable Untested — no independent external audit; do not use in production.**
Artifacts and checksums help with integrity checking; since v1.2 the checksums and
the archive also carry SSH signatures (see §3 and §4), but these are not an
independent security approval or SLSA provenance.

## 1. Release identity and source state

- Visible name: `v1.1 Stable Untested (Blossom)` (beta names remain in historical notes)
- Git tag and branch: `v1.1.0` (main is tagged; a matching release branch may be created)
- Cargo version: `1.0.0`; the tag mapping is checked by `package_release.py`.
- Release notes: `release-notes/RELEASE_NOTES_v1.1.md` and `.en.md`; index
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
  version, unique `bom-ref`, a dependency node for every component, no unknown target,
  valid JSON types, non-empty components and root reachability).
  Optional `--schema <bom-1.5.schema.json>` also applies the official JSON Schema
  (requires the `jsonschema` Python package); this passed in local validation.
- `check_reproducible.py` compares two release builds on the same machine/toolchain; it
  is not a cross-environment guarantee. With `--bundle-dir target/release-artifacts` it
  also checks LF `SHA256SUMS`, the manifest binary hash/size and that the archive's
  binary, SBOM and manifest are byte-identical to the checked build and files.
- CI runs test, Test Me smoke, SBOM generation/diff, SBOM consistency validation,
  official CycloneDX 1.5 JSON-Schema validation, packaging smoke, `cargo deny`,
  audit and reproducible jobs on Linux. The Windows CI job runs tests on
  `windows-latest` (MSVC host); the published artifact is built separately in the
  local development environment for the `x86_64-pc-windows-gnu` target.

## 3. Packaging and checksums

The Windows x86_64 GNU artifact is produced in this development environment:

```powershell
python scripts/package_release.py --tag v1.1.0 `
  --binary target/repro-a/release/sable.exe --target-label windows-x86_64-gnu
```

Outputs under `target/release-artifacts/`:

By default `package_release.py` requires the tag to exist, point at HEAD, and the
working tree to be clean; the CI packaging smoke intentionally uses
`--allow-untagged`. `--allow-dirty` is only for local trials and is recorded as
`working_tree_dirty: true` in the manifest.

- `sable-v1.1.0-windows-x86_64-gnu.zip` — `sable.exe`, `sbom.cdx.json`,
  `RELEASE_MANIFEST.json`, README (EN/TR), SECURITY (TR/EN), `LICENSE-MIT`,
  `LICENSE-APACHE`, and release notes if present.
- `RELEASE_MANIFEST.json` — tag, Cargo version, commit, target, rustc version,
  binary/SBOM SHA-256 values and warning.
- `sbom.cdx.json` — copy for the release.
- `SHA256SUMS` — LF, ASCII, `sha256sum -c` compatible lines for the archive, SBOM and
  manifest (all three are required).

The ZIP is written with fixed timestamps (1980-01-01) and sorted entries; this makes
reproduction easier but is not a cross-platform guarantee. Since v1.2, `SHA256SUMS`
and the ZIP are SSH-signed: the signer runs
`ssh-keygen -Y sign -f <private-key> -n file <file>` to produce `SHA256SUMS.sig` and
`<zip>.sig`, and the `.sig` files are uploaded to the GitHub release. The public key
is committed as `release-keys/sable-release.pub`. To verify, put the line
`* <content of release-keys/sable-release.pub>` into an `allowed_signers` file and run
`ssh-keygen -Y verify -f allowed_signers -I <identity> -n file -s <file>.sig < <file>`
(the identity is the key comment, e.g. `sable-release-signing`). This is integrity
evidence, not code signing or SLSA provenance.

## 4. Adding to the GitHub release

1. Push the commit and annotated tag: `v1.1.0` (and a matching branch if used).
2. Do not publish before CI is green.
3. Create the normal (not prerelease) v1.1 release with
   `release-notes/RELEASE_NOTES_v1.1.md`; title keeps `Stable Untested`.
4. Attach artifacts: zip, `SHA256SUMS`, `RELEASE_MANIFEST.json`, `sbom.cdx.json`.
5. Sign the artifacts with the release SSH key and attach the signatures:
   `ssh-keygen -Y sign -f <private-key> -n file <file>` for `SHA256SUMS` and the zip
   (`release-keys/sable-release.pub` is committed in the repository), then upload
   `SHA256SUMS.sig` and `<zip>.sig` to the release.
6. Verify the published assets:

```powershell
gh release view v1.1.0 --json assets --jq '.assets[].name'
Get-FileHash -Algorithm SHA256 .\target\release-artifacts\sable-v1.1.0-windows-x86_64-gnu.zip
Get-Content .\target\release-artifacts\SHA256SUMS
```

On Linux: `cd <artifacts> && sha256sum -c SHA256SUMS`. After packaging, run
`python scripts/check_reproducible.py --offline --bundle-dir target/release-artifacts`
and verify downloaded assets again.

## 5. Scope and limits

- The archive contains only the **Windows x86_64 GNU** binary; other platforms need
  separate builds/artifacts.
- Code signing, SLSA/build provenance, independent rebuilds and external audit are
  **not** present. SSH-signed checksums/archives are integrity evidence, not code
  signing. These remain under evaluation in the v1.0 roadmap.
- `RELEASE_MANIFEST.json` records the environment and hashes; it does not by itself
  prove that the artifact came from a trusted source.
- Checksum verification only checks download integrity; it does not protect against a
  malicious publisher.

## 6. Relation to v1.1

This process implements the v1.1 supply-chain steps of the
`v1.1 Stable Untested (Blossom)` roadmap ([ROADMAP_v1.0_STABLE_UNTESTED.en.md](ROADMAP_v1.0_STABLE_UNTESTED.en.md)).
External audit, comprehensive external testing and expert review remain absent; the
`Stable Untested` label does not cover them.
