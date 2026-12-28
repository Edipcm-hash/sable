# Sable v1.3 Format-Frozen, Unaudited (Raven) — release notes

> [Türkçe](RELEASE_NOTES_v1.3.md) | **English**

**Date:** 27 December 2026
**Tag:** `v1.3.0`
**Cargo version:** `1.3.0`
**Status:** **Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**

The first release of the 24-week [roadmap without independent testing](https://github.com/Edipcm-hash/sable/blob/main/docs/ROADMAP_NEXT.en.md).
Theme: **Delivery** — make it easier for a new user to install the tool and produce a
safe, signed, verified file. The wire format, v1/v2 containers, identity format and CLI
JSON contract are unchanged; independent audit remains out of scope and the release label
is unchanged.

## 0. Release name

- Nickname: **Raven** (Teen Titans).
- Fan-chosen; no affiliation with or endorsement by DC Comics or Warner Bros. Discovery
  is implied.
- Previous names are preserved: v1.1 **Blossom**, v1.2 **Buttercup**.

## 1. New: `sable doctor`

Quickly inspect setup and environment problems:

```powershell
sable doctor
sable doctor --json
sable doctor --passphrase-file pass.txt --json
```

Checks: version/status, platform, writable temporary directory, and (when supplied)
passphrase-file permission/DACL checks (contents are never printed). Any failed check
produces a non-zero exit code; `--json` output is machine-readable.

## 2. New: `sable quickstart`

```powershell
sable quickstart
```

Runs a complete tour in a temporary directory: generate identity → encrypt a sample file
for the recipient and sign it → verify the signature with `--from` → decrypt with
`--require-signature` → compare contents. The directory is removed afterwards. This is
**demo data**; use `sable keygen` for real use.

## 3. Test Me v4 and tests

- `scripts/test_me.py` **v4**: **70 checks**. New checks cover `doctor` (JSON, human,
  passphrase file, version/status), the `quickstart` flow and help command visibility.
- New `tests/delivery.rs`: doctor JSON/health, missing/bad-permission passphrase file and
  quickstart full signed-flow tests.
- Total: **65 tests on Windows / 67 on Unix** (previous 62/64 + 3 new delivery tests;
  includes one Unix-only permission test).
- The version string is now derived from the Cargo package version (`sable --version`
  format unchanged).

## 4. Roadmap status

Completed in this release:

- `sable doctor`, `sable quickstart`, Test Me v4, delivery tests, internal link audit
- Publication of [ROADMAP_NEXT.en.md](../docs/ROADMAP_NEXT.en.md); link scan reports 0 missing

Not yet done / planned for later releases:

- Windows MSVC/signed install, winget/scoop/brew, Linux/macOS packages
- Local keyring/trust, revocation/rotation (W3)
- age 1.4 / RFC 9980 bridges (W4)
- Benchmark, parallel chunk streaming (W6); KMS/HSM, GUI (W7); **v3 decision research** (W9)

24-week plan and acceptance criteria: [ROADMAP_NEXT.en.md](../docs/ROADMAP_NEXT.en.md) /
[Türkçe](../docs/ROADMAP_NEXT.md).

## 5. Verification summary

| Check | Result |
|---|---|
| Sable Rust tests | **65 Windows / 67 Unix** (3 new delivery tests) |
| Test Me v4 | **70 checks** PASS |
| ACVP | **115 cases** (unchanged) |
| SBOM | CycloneDX 1.5, root `sable@1.3.0`, **140 components / 141 nodes**, schema validation |
| Reproducible binary (this environment) | `fa4ba87bdd623b9d0067b4f7e7ee7cd31450fdca131e424b512c2438397c6ee7` — **1,497,600 B** |
| Formal | 7 SMT obligations (model-level, unchanged) |
| Fuzz | 7 targets; multi-OS workflow; 60 s smoke (no change) |
| Independent audit/external testing | **Not performed (out of scope)** |

Internal verification reports are not independent audits; we do not claim "audited",
"production-ready" or FIPS compliance.

## 6. Known limits

- No independent audit, external testing, certification, code signing/SLSA provenance.
- Only the Windows x86_64 GNU artifact is published; other platforms need separate builds.
- `quickstart` is a demo; real key management, trust store, KMS/HSM, hardware keys, GUI and
  age/OpenPGP bridges are not present yet.
- No absolute guarantee for OS/allocator/compiler/dependency copies, long-lived keys, or
  aarch64 GHASH/Polyval zeroize; no masking/DPA resistance.
- v1.3 is not a security approval; it is a starting point for independent evaluation.

## 7. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [ROADMAP_NEXT.en.md](../docs/ROADMAP_NEXT.en.md) / [Türkçe](../docs/ROADMAP_NEXT.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Türkçe](../CHANGELOG.md#turkce)
- [docs/TEST_ME.en.md](../docs/TEST_ME.en.md) / [Türkçe](../docs/TEST_ME.md)
- [release-notes/README.en.md](README.en.md) / [Türkçe](README.md)
- [v1.2 release notes](RELEASE_NOTES_v1.2.en.md) / [Türkçe](RELEASE_NOTES_v1.2.md)

**This software is provided as-is under the terms of MIT OR Apache-2.0.**
