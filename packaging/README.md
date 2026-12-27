# Packaging templates

These files are **templates**, not published package-manager entries. v2.0 ships the
GitHub release binaries, `install.sh`/`install.ps1` and the prepared `sable-cli`
Cargo package; Homebrew and winget submissions are follow-up work.

- `homebrew/sable.rb.template`: formula skeleton for a future tap. It needs the real
  source URLs, SHA-256 values and macOS architecture verification before use.
- `winget`: no manifest is submitted yet. To submit, create the multi-file manifest
  for `Edipcm.Sable` (version `2.0.0`, installer type `zip`, `Installers` entries for
  `windows-x86_64-msvc.zip` with `NestedInstallerType: portable`, `Commands: [sable]`)
  and open a PR to `microsoft/winget-pkgs`. Validate with `winget validate` and
  `winget install --manifest` first.

## crates.io

The Cargo package is prepared as `sable-cli` (binary `sable`) because the crates.io
name `sable` is already owned by an unrelated game engine. A maintainer with a
crates.io API token must run `cargo publish`; no token was available in this
environment, so publication has **not** happened. `install.sh`/`install.ps1`
remain the working one-line installers until then.

## Release checklist

1. Tag `vX.Y.Z`, build local Windows GNU + dispatch `platform-build.yml` with
   `release_tag=vX.Y.Z`.
2. Attach the four ZIPs, manifests, `sbom.cdx.json` and combined `SHA256SUMS`.
3. Verify `install.sh` and `install.ps1` against the published release.
4. Only after a successful crates.io publish, update the README wording from
   "prepared" to "available" and fill the Homebrew/winget checksums.
