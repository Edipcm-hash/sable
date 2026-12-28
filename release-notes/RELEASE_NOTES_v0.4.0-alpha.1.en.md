# Sable v0.4.0-alpha.1 (Gumball Watterson) — ALPHA release notes

> [Türkçe](RELEASE_NOTES_v0.4.0-alpha.1.md) | **English**

**Date:** 20 December 2026
**Tag:** `v0.4.0-alpha.1`
**Status:** **ALPHA — not independently audited, do not use in production.**

v0.4 does not change the cryptographic format, identity format or CLI. This release
focuses on the **bilingual documentation set**, **CycloneDX SBOM generation** and a
**Unix file-permission regression**.

## 1. Bilingual documentation

The complete documentation set is available in English and Turkish counterparts. Every
page starts with a link to the other language.

Coverage:

- README (English `README.md`, Turkish `README.tr.md`)
- security policy, changelog and all release notes
- architecture, wire format, threat model, roadmap
- Sable Lab README, analysis notes, design and research plan
- seven research notes and four independent verification reports
- fuzz and ACVP vector READMEs

Turkish documents remain the primary record; English counterparts are `*.en.md` files
(`RELEASE_NOTES_v0.4.0-alpha.1.md` → `RELEASE_NOTES_v0.4.0-alpha.1.en.md`).
README, the fuzz README and the vector README use an English base file plus a `.tr.md`
Turkish counterpart. Local document links in English documents point to English
counterparts.

The READMEs also include a bilingual v2 container diagram:
`docs/assets/sable-container-v2.en.svg` and `docs/assets/sable-container-v2.tr.svg`.

Translations are informational; technical values, commands, constants, hashes, KAT/ACVP
counts and security warnings are kept identical to the source. If a discrepancy appears,
the current version's source document is authoritative.

## 2. CycloneDX SBOM

- `scripts/generate_sbom.py` generates a **CycloneDX 1.5** JSON SBOM from Cargo
  metadata: the root component, all Cargo dependencies, license expressions, PURLs and
  the dependency graph.
- `sbom.cdx.json` is the committed snapshot generated for v0.4.0-alpha.1.
- `.github/workflows/ci.yml` regenerates the SBOM and uploads it as the
  `sable-cyclonedx-sbom` artifact.
- To regenerate:

  ```powershell
  python scripts/generate_sbom.py --output sbom.cdx.json
  ```

The presence of this SBOM is not a supply-chain guarantee; a `cargo deny` policy,
signed release and reproducible build are still absent.

## 3. Unix file-permission regression

`write_identity_file` already created `.sdrk` with mode `0600` on Unix. v0.4 adds a test
protecting this (`tests/roundtrip.rs`,
`#[cfg(unix)] identity_file_permissions_are_private_on_unix`). Windows ACL hardening is
still absent in this release.

## 4. Tests and verification status

| Check | Result |
|---|---|
| Production tests | **31 on Windows, 32 on Unix** (one Unix-only permission test) |
| ACVP vectors | **115 cases** (ML-KEM-768 60, ML-DSA-65 55) |
| Sable Lab tests | **14/14** |
| Clippy (`-D warnings`) / fmt | production + lab clean |
| GitHub CI | test, lab, release build, audit and SBOM artifact steps |
| Independent verification | [independent-verification-v0.4.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.4.en.md) |

The independent verification report was added before release. Passing tests, ACVP
vectors or the presence of an SBOM are not a security proof.

## 5. Compatibility

- Wire format, cryptographic construction, key format and CLI are unchanged from
  v0.3.0-alpha.1.
- Containers and identity files created by v0.1/v0.2/v0.3 remain readable.
- New files are SBOM (`sbom.cdx.json`), the SBOM script and translations; they do not
  change application behavior.

## 6. Known limitations

- **ALPHA; no independent audit.**
- No side-channel/timing measurement, `mlock`/`VirtualLock`, Windows ACL/DPAPI/TPM/HSM
  integration.
- No `cargo deny`, signed release, reproducible build or comprehensive fuzz campaign.
- ACVP validation consists of partial vector tests; it is not a claim of FIPS 140-3 or
  full FIPS 203/204 compliance.
- Sender signing is optional; without `--from` or an out-of-band-verified `.sigpub`,
  ownership of the signing key is not proven. Unsigned v1 containers are accepted.
- The SL-128 laboratory track is outside production and unchanged in v0.4.

## 7. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [scripts/generate_sbom.py](../scripts/generate_sbom.py)
- [lab/docs/research/independent-verification-v0.4.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.4.en.md)

**This software is provided as-is; no express or implied warranty is given.**
