# Sable release process — v2.6.0 (Zatanna — Threshold Recovery Release)

> [Türkçe](RELEASE_PROCESS.md) | **English**

This document describes how the Sable v2.6.0 release is validated, packaged and
published. **Beta / Experimental: there is no independent external audit; do not use
in production.** Checksums and manifests help with integrity checking. Current release
assets are not code-signed; see §4.

## 1. Release identity and source state

- Visible name: `v2.6.0 Beta / Experimental (Zatanna — Threshold Recovery Release)`.
  Earlier names remain in historical notes (v2.3.0 Blue Beetle, v2.2.0 Nightwing,
  v2.1.1/v2.1 Bumblebee, v2.0.x Terra, v1.8 Kid Flash, v1.7 Aqualad, v1.6 Beast Boy,
  v1.5 Cyborg, v1.4
  Starfire, v1.3 Raven, v1.2 Buttercup, v1.1 Blossom, v1.0 Robin).
- Git tag: `v2.6.0`; the release commit and tag must point to the same commit.
- Cargo version: `2.6.0`; `package_release.py` checks the tag mapping.
- Release notes: `release-notes/RELEASE_NOTES_v2.6.0.md` and `.en.md`; index
  `release-notes/README(.en).md` is the ordered catalog of every release (v2.x, v1.x,
  then the vB-0.x-beta betas and v0.x.0-alpha.1 alphas). GitHub's Releases page lists
  releases by the tag's creation date, not by semantic version, and the API has no
  reorder control; recreating a release does not change that order.
- The working tree must be clean. Build from a checked-out tag or a commit whose
  `Cargo.toml` version matches the tag.

## 2. Verification

```powershell
cargo fmt --check
cargo clippy --all-targets --offline -- -D warnings
cargo test --all-targets --offline --locked
cargo test --doc --offline --locked
cargo deny check
cargo deny --manifest-path fuzz/Cargo.toml check
python scripts/generate_sbom.py --output sbom.cdx.json
python scripts/validate_sbom.py --sbom sbom.cdx.json
python scripts/check_docs.py
python scripts/trust_store.py --self-test
python scripts/check_reproducible.py --offline
python scripts/test_me.py --binary target/repro-a/release/sable.exe
python scripts/check_age_testkit.py --binary target/repro-a/release/sable.exe
python scripts/check_openpgp_interop.py --sable target/repro-a/release/sable.exe --gpg <gpg>
python scripts/check_tpm.py --sable target/repro-a/release/sable.exe   # local TPM 2.0 only
```

- SBOM: CycloneDX 1.5; `validate_sbom.py` checks structural consistency (root Cargo
  version, unique `bom-ref`, a dependency node for every component, no unknown target,
  valid JSON types, non-empty components and root reachability). Optional
  `--schema <bom-1.5.schema.json>` applies the official JSON Schema (requires the
  `jsonschema` Python package).
- `check_reproducible.py` compares two release builds on the same machine and
  toolchain; it is not a cross-environment guarantee. With
  `--bundle-dir <dir>` it also checks LF `SHA256SUMS`, the manifest binary hash/size,
  and that the archive's binary, SBOM and manifest match the checked build.
- `check_docs.py` checks local Markdown links, Cargo/SBOM/Test Me version agreement,
  current Test Me count mentions, the SECURITY support tables and the STATUS
  reproducible-hash claim.
- CI runs: `test` (fmt, docs check, trust-store self-test, Python helper checks,
  clippy, tests, doc tests, release build, Test Me, SBOM generation/validation,
  packaging smoke, age 1.4 interop, C2SP/CCTV testkit and GnuPG OpenPGP interop),
  `windows-test` (MSVC host), `audit`, `deny`, `formal`, `timing-probes` (indicative,
  non-blocking), `reproducible`, `reproducible-windows` (GNU-host Rust 1.100.0 pinned;
  blocking), `osv-scan`, and the separate multi-OS `fuzz` workflow. TPM hardware tests
  are local only; hosted runners generally lack a TPM.
- The age 1.4 binary interop and C2SP/CCTV testkit (pinned tarball) and GnuPG 2.4.9
  OpenPGP interop are engineering checks, not external audits.
- `platform-build.yml` builds and smoke-tests Linux x86_64 GNU, macOS native and
  Windows x86_64 MSVC packages. For a release, dispatch it at the release tag with
  `release_tag=v2.6.0`; its artifacts are promoted to release assets.
- The v2.6.0 package build workflows emit build-time provenance for their artifacts (see
  [PROVENANCE](PROVENANCE.en.md)); the published v2.3.0 assets carry release-file
  attestations only.

## 3. Packaging and checksums

**Windows x86_64 GNU (primary package, controlled local build):**

```powershell
python scripts/package_release.py --tag v2.6.0 `
  --binary target/repro-a/release/sable.exe --target-label windows-x86_64-gnu
```

Outputs under `target/release-artifacts-v260/`: `sable-v2.6.0-windows-x86_64-gnu.zip`,
`RELEASE_MANIFEST.json`, `sbom.cdx.json` and `SHA256SUMS`. The ZIP contains
`sable.exe`, `sbom.cdx.json`, `RELEASE_MANIFEST.json`, README (EN/TR), SECURITY
(TR/EN), `LICENSE-MIT`, `LICENSE-APACHE` and the release notes.

**Other platforms (CI artifacts):**

```powershell
gh workflow run platform-build.yml --ref v2.6.0 -f release_tag=v2.6.0
gh workflow run linux-arm64.yml --ref main
gh workflow run windows-arm64.yml --ref main
# macOS native and Intel: push the release commit to branch macos-v260 (workflow macos-v260.yml)
```

| Target label | Source workflow | Notes |
|---|---|---|
| `linux-x86_64-gnu` | `platform-build.yml` | Ubuntu runner |
| `linux-aarch64-gnu` | `linux-arm64.yml` | Cross-built; Test Me v11 under QEMU |
| `windows-x86_64-msvc` | `platform-build.yml` | Windows MSVC runner |
| `windows-aarch64-msvc` | `windows-arm64.yml` | `windows-11-arm` runner |
| `macos-native` | `platform-build.yml` or `macos-v260` | Apple Silicon runner build |
| `macos-x86_64` | `macos-v260` | Intel build on `macos-15`, Rosetta smoke |
| `windows-x86_64-gnu` | controlled local build | Primary reproducible package |

Each artifact directory (`sable-build-<target>`) contains its own
`sable-v2.6.0-<target>.zip`, `RELEASE_MANIFEST.json`, `sbom.cdx.json` and
`SHA256SUMS`. Each package has the same layout as the Windows GNU ZIP. macOS artifacts
are native architecture builds, not universal binaries.

**Release assets:** attach all seven ZIPs, the Windows GNU `RELEASE_MANIFEST.json`,
per-platform manifests renamed `RELEASE_MANIFEST-<target>.json` for the other six
platforms, `sbom.cdx.json`, and one top-level `SHA256SUMS` covering the attached
files (16 files total). Update `SHA256SUMS` after combining the platform outputs.
`--allow-untagged` is used only by CI smoke builds; `--allow-dirty` is only for local
trials and is recorded as `working_tree_dirty: true`. ZIPs use fixed timestamps
(1980-01-01) and sorted entries.

**Signing status:** v1.2 release artifacts were SSH-signed with
`release-keys/sable-release.pub`; that was integrity evidence for that release, not
code signing or SLSA. v2.6.0 CI-built packages carry **build-time SLSA provenance**
from their build workflows and the combined release files carry a **release-file
attestation** generated after upload; run IDs are recorded in
[PROVENANCE](PROVENANCE.en.md). The locally built Windows GNU package is release-file
attested. Do not describe any asset as code-signed or notarized.

**Build-time provenance in v2.6.0:** the `platform-build.yml`,
`linux-arm64.yml`, `windows-arm64.yml` and `macos-v260.yml` workflows now call
`actions/attest-build-provenance` after packaging. Dispatch them at the tag and verify
each CI-built package with the build workflow as the required signer
(`--signer-workflow`). The locally built Windows GNU package and the combined release
files remain release-file attested; see [PROVENANCE](PROVENANCE.en.md) for test runs,
coverage and limits.

## 4. Publishing the GitHub release

1. Push the release commit and annotated tag `v2.6.0`.
2. Wait until required CI jobs are green, including blocking Windows reproducibility.
3. Dispatch `platform-build.yml` at `v2.6.0` with `release_tag=v2.6.0`; dispatch
   `linux-arm64.yml`, `windows-arm64.yml` and `macos-v260.yml` at `v2.6.0`; build the
   Windows GNU package locally from the tag. The build workflows emit build-time
   provenance for their packages.
4. Create the normal (not prerelease) v2.6.0 release from
   `release-notes/RELEASE_NOTES_v2.6.0.en.md`; the title includes
   `Beta / Experimental (Zatanna — Threshold Recovery Release)`. Generate the release
   body with `python scripts/fix_release_body.py --notes-file
   release-notes/RELEASE_NOTES_v2.6.0.en.md --tag v2.6.0 --output
   target/release-body-v2.6.0.md` and pass that file to `gh release create/edit
   --notes-file`. A release body is rendered as if it sat at the repository root, so
   the relative links that work in the repository (`Türkçe`, `../docs/...`) 404 on the
   release page unless they are rewritten to absolute tag URLs.
5. Attach the seven ZIPs, six per-platform manifests, `RELEASE_MANIFEST.json`,
   `sbom.cdx.json` and combined `SHA256SUMS`.
6. Verify:

```powershell
gh release view v2.6.0 --json assets --jq '.assets[].name'
Get-FileHash -Algorithm SHA256 .\target\release-artifacts-v260\sable-v2.6.0-windows-x86_64-gnu.zip
Get-Content .\target\release-artifacts-v260\SHA256SUMS
```

On Linux: `cd <artifacts> && sha256sum -c SHA256SUMS`. Run
`python scripts/check_reproducible.py --offline --bundle-dir <windows-gnu-bundle>` before
uploading, and verify downloaded assets again.

7. Publish `sable-cli` 2.6.0 with the manual `.github/workflows/publish-crates.yml`
   (`dry_run=false`); verify `cargo install` and `cargo binstall` from crates.io.
8. Update the Homebrew tap formula/checksums for v2.6.0 and run its Linux/macOS
   validation. Update the winget manifest (the 2.3.0 PR #519378 may still be open).
9. Dispatch `attest-release.yml` with `tag=v2.6.0` for the combined release files; for
   packages from the build workflows, also verify build-time provenance with
   `gh attestation verify <file> --repo Edipcm-hash/sable --signer-workflow <workflow>`,
   and record the run IDs in [PROVENANCE](PROVENANCE.en.md).
10. Dispatch `installer-smoke.yml` against the published release and verify all six
    installer jobs.
11. Update [STATUS](STATUS.en.md) with build, CI, crates.io, binstall, tap, installer
    and attestation run IDs; commit with `[skip ci]`.

## 5. Scope and limits

- v2.6.0 publishes seven packages: Windows x86_64 GNU, Linux x86_64 GNU, macOS native,
  macOS Intel, Linux ARM64, Windows x86_64 MSVC and Windows ARM64 MSVC. The Windows GNU
  package is built in the controlled local environment; the other six are built by
  GitHub Actions on their respective runners.
- v2.6.0 has no code signing, notarization, independent rebuild or external audit.
  Build-time provenance binds the six CI-built platform packages to their build
  workflows, source commit/ref and run; it does not prove reproducible builds or
  absence of defects. The locally built Windows GNU package and combined release files
  remain release-file attested. v1.2's SSH signatures were specific to that release's
  assets. See [PROVENANCE](PROVENANCE.en.md).
- Manifests record the environment and hashes; they do not by themselves prove the
  artifact came from a trusted source. Checksum verification checks download integrity
  only; it does not protect against a malicious publisher.
- A controlled local Windows GNU rebuild is byte-identical (`52c616ed…`, 8,869,376 B).
  The hosted Windows GNU job pins GNU-host Rust 1.100.0 and requires its two builds to
  be byte-identical. Hosted and local hashes are not claimed equal; cross-environment
  hash equality is not claimed.
- macOS artifacts are native runner builds and are not universal binaries. Windows MSVC
  and ARM64 are not the controlled reproducible GNU package.
- OpenPGP support is a classical SEIPD v1 bridge with explicit-certificate verification;
  `openpgp-sign` (detached, clearsigned and signed-only) and `openpgp-encrypt --sign-key`
  (signed+encrypted messages) shipped in v2.4.0; password-based (symmetric) messages
  with optional signatures shipped in v2.5.0. There is no web of trust,
  revocation/expiry policy, Argon2 S2K, OpenPGP AEAD/SEIPD v2 or RFC 9980 PQ. The
  symmetric S2K is iterated-and-salted SHA-256 and is not memory-hard.
  The age bridge is classical (X25519, scrypt, ssh-ed25519), with no `age1pq1`,
  `ssh-rsa` or plugins. TPM support seals a passphrase at rest only (hardware possession
  only), not hardware-backed Sable keys, KMS, HSM or ssh-agent. Offline N-of-K
  threshold recovery shares for the identity passphrase shipped in v2.6.0; they are not
  a recovery service, escrow, hardware protection or KMS/HSM integration. See
  [RECOVERY](RECOVERY.en.md).

## 6. Relation to earlier releases

v1.6 closed the post-v1.2 plan: v1/v2 formats stay compatible, v3 is deferred and the
project moved to maintenance mode. v1.7 was the first maintenance release; v1.8
migrated the crypto and RNG dependencies; v1.9 added verification/bounded-memory
checks; v2.0 opened distribution (Beta label, ASCII armor, installers); v2.1 added
classical-only SSH Ed25519 recipients; v2.1.1 added Windows ARM64 and dependency
refresh; v2.2.0 added parallel streaming, `rekey`, the age v1 X25519 bridge and SLSA
  release-file attestation; v2.3.0 adds `passwd`, the expanded age bridge, the classical
  OpenPGP bridge and TPM-sealed passphrases; v2.4.0 adds OpenPGP signing,
  signed+encrypted messages and build-time provenance; v2.5.0 adds password-based
  (symmetric) OpenPGP messages with optional signatures; v2.6.0 adds offline N-of-K
  threshold recovery shares for the identity passphrase. None changes the Sable v1/v2
  wire format.
The v3 reopening conditions are in [V3_DECISION.en.md](V3_DECISION.en.md) and
[ROADMAP_NEXT.en.md](ROADMAP_NEXT.en.md). External audit, comprehensive external
testing and expert review remain absent; `Beta / Experimental` does not cover them.

See also: [README](../README.md), [SECURITY](../SECURITY.en.md),
[COMPATIBILITY](COMPATIBILITY.en.md), [PROVENANCE](PROVENANCE.en.md),
[BENCHMARK](BENCHMARK.en.md).
