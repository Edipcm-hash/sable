# Sable v1.0 Stable Untested (Robin) — release notes

> [Türkçe](RELEASE_NOTES_v1.0.md) | **English**

**Date:** 21 December 2026
**Tag:** `v1.0.0`
**Cargo version:** `1.0.0`
**Status:** **Stable Untested — not externally tested or independently audited; do not use in production.**

**Nickname (retroactive):** **Robin** (Teen Titans). Added on 27 December 2026 for naming
consistency; the original v1.0.0 tag and artifacts are unchanged. The nickname is
fan-chosen; no affiliation with or endorsement by DC Comics or Warner Bros. Discovery is
implied.

The first stable-version release after vB-0.9 Beta. "Stable" is the target of freezing
wire/identity formats, the CLI JSON contract and release discipline; "Untested" means
there has been no independent external security audit or comprehensive external
evaluation. **This is not a security approval or a production-readiness claim.**

## 1. Freeze and compatibility

- Wire format v1/v2, identity format v1/v2, CLI commands and the
  `inspect/verify/identity --json` field sets are **frozen in v1.0**. 1.0.x fixes keep
  these formats; a change requires a new major version.
- No new command, format, primitive or JSON field was added. v1.0 changes are fixes,
  hardening, performance and documentation.
- Detailed contracts: [COMPATIBILITY.en.md](../docs/COMPATIBILITY.en.md) /
  [Türkçe](../docs/COMPATIBILITY.md) and [JSON_CONTRACT.en.md](../docs/JSON_CONTRACT.en.md) /
  [Türkçe](../docs/JSON_CONTRACT.md).

## 2. Performance and memory optimization

- Decrypt now reuses one `LockedBuffer` for all chunks; ciphertext is read directly into
  that locked buffer, the AES-256-GCM tag lives on a separate stack array and chunk
  verification/decryption happens **in place**. Plaintext is no longer copied through an
  ordinary heap `Vec`.
- Encrypt encrypts plaintext in place in the locked buffer; the separate ciphertext
  `Vec` and copy are gone. The 5-byte chunk frame is written as one buffer.
- Per-chunk AAD reuses one `Vec`; `verify_signature` allocates its receive buffer once.
  Nonce/AAD/transcript/KDF/KEM parameters are unchanged.
- **Controlled A/B result** (Windows 11, Intel Core Ultra 7 265F, rustc 1.100.0,
  x86_64-pc-windows-gnu, in-memory API, 7 alternating process pairs, 1–32 MiB):
  - Encrypt: **+3.5% – +10.1%**
  - Decrypt: **+33.3% – +135.3%** (baseline decrypt was noisy due to per-chunk locked
    buffer allocation/locking; optimized decrypt is ~1.8 GiB/s)
- Raw data, method and limits:
  [v1.0-performance-notes.en.md](../docs/research/v1.0-performance-notes.en.md) /
  [Türkçe](../docs/research/v1.0-performance-notes.md). One machine/in-memory only;
  signed containers, Argon2id and CLI I/O are outside the measurement.

## 3. Security/hardening fixes

- **`--force` safety:** if an existing output path is not a regular file (directory,
  symlink, etc.) it is now rejected both at start and at commit; the old output is not
  backed up and replaced by a file. Directory contents are preserved; regression tests
  cover encrypt+decrypt.
- **Memory hygiene:** Argon2id working blocks are now caller-owned `Vec<Block>` and are
  zeroized on success/error paths. The `aes` crate's `zeroize` feature wipes AES round
  keys; a compile-time `ZeroizeOnDrop` assertion guards this. GHASH/Polyval, HKDF/HMAC
  internal state and dependency copies are not guaranteed wiped; docs corrected.
- **Key writers:** `write_identity_file`, `write_public_key_file` and
  `write_signer_public_file` no longer overwrite existing files (`persist_noclobber`);
  keygen's check-then-write race is closed.
- **Packaging:** the binary is read once for archive/manifest/checksum; the archive is
  built in memory and checksums are computed from the written bytes. `SHA256SUMS` is
  written with **LF** line endings on Windows too. Tag/version checking supports final
  tags such as `v1.0.0`; the v1.0 manifest warning is `Stable Untested`.
- **SBOM validation:** wrong JSON types now produce a controlled error instead of a
  traceback; the component list cannot be empty and every component must be reachable
  from the root.
- **Reproducibility:** `check_reproducible.py --bundle-dir` verifies LF checksums,
  manifest binary hash/size and byte-equality of the archive's binary/SBOM/manifest.
- Detailed review findings and remaining risks are in section 6.

## 4. Verification summary

| Check | Result |
|---|---|
| Production tests (Sable Rust) | **38 Windows / 39 Unix** (12 unit + 5 ACVP + 4 CLI + 2 robustness + 9 end-to-end + 3 signed container + 1 deterministic KAT + 1 JSON contract + 1 doc; includes Unix-only permission test) |
| Test Me v2 smoke | **43 checks** PASS |
| ACVP vectors | **115 cases** |
| Sable Lab | **19/19** tests (7 library + 12 integration), Python 9/9 |
| SBOM | CycloneDX 1.5, root `sable@1.0.0`, 139 components / 140 nodes, structural + schema validation |
| Reproducible binary | `a14bdafe0e8c91027d1d92439b012153971ab05b73c665408b04bf32dbb80485` — 1,379,840 B; two builds byte-identical (controlled environment) |
| Packaging | `sable-v1.0.0-windows-x86_64-gnu.zip`, `RELEASE_MANIFEST.json`, `SHA256SUMS`, `sbom.cdx.json` (with the release) |
| Clippy (`-D warnings`) / fmt / Linux check / `cargo deny` | clean |
| GitHub CI (Sable) | test, audit, deny, reproducible, windows-test; SBOM schema/packaging smoke |
| GitHub CI (sable-lab) | fmt, clippy, tests, Python reference, link check |
| Independent verification | [docs/research/independent-verification-v1.0.en.md](../docs/research/independent-verification-v1.0.en.md) |
| Entry-gate evidence | [V1_RELEASE_CHECKLIST.en.md](../docs/V1_RELEASE_CHECKLIST.en.md) / [Türkçe](../docs/V1_RELEASE_CHECKLIST.md) |

## 5. Sable Lab v1.0

- Lab release ships on the same day with the `v1.0.0` tag; no new feature.
- `sl128` version 0.2.2 and SL-128 v0.2 design unchanged; Lab test count **19**,
  Python reference 9/9.
- SL-128 is experimental research; no security claim or production use.

## 6. Known limits and open risks

- **No license selected (`publish = false`, no `LICENSE`):** all rights reserved. A
  separate license decision is required before commercial/public use; this release
  grants no usage right.
- **No external test/audit:** no independent external evaluation, audit, external
  measurement or certification. "Stable Untested" is not a security approval.
- **No code signing/SLSA:** only the Windows x86_64 GNU artifact is published; other
  platforms need separate builds.
- **Side channel/memory:** DudeCT probes are exploratory; comprehensive measurement,
  masking and expert review are absent. Short-lived buffer locks are best-effort;
  long-lived keys, Argon2id memory and shared/IKM buffers are not locked.
- **Remaining memory limit:** GHASH/Polyval, HKDF/HMAC internal state and dependency
  copies have no wipe guarantee. See [SECURITY.en.md](../SECURITY.en.md) /
  [SECURITY.md](../SECURITY.md).
- **Scope:** no long/multi-environment fuzz campaign, SMT/formal verification, full
  ACVP/FIPS certification, Windows ACL/DPAPI/TPM/HSM.
- **Known technical debt:** `cargo deny` reports 12 duplicate warnings; performance
  numbers are one machine/in-memory API; Lab `sl128` is experimental.
- **v1.0.0 is a starting point:** a baseline for independent evaluation, not a security,
  suitability or production-readiness guarantee.

## 7. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.en.md](README.en.md) / [release-notes/README.md](README.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/V1_RELEASE_CHECKLIST.en.md](../docs/V1_RELEASE_CHECKLIST.en.md) / [Türkçe](../docs/V1_RELEASE_CHECKLIST.md)
- [docs/COMPATIBILITY.en.md](../docs/COMPATIBILITY.en.md) / [Türkçe](../docs/COMPATIBILITY.md)
- [docs/JSON_CONTRACT.en.md](../docs/JSON_CONTRACT.en.md) / [Türkçe](../docs/JSON_CONTRACT.md)
- [docs/RELEASE_PROCESS.en.md](../docs/RELEASE_PROCESS.en.md) / [Türkçe](../docs/RELEASE_PROCESS.md)
- [docs/research/v1.0-performance-notes.en.md](../docs/research/v1.0-performance-notes.en.md) / [Türkçe](../docs/research/v1.0-performance-notes.md)
- [docs/TEST_ME.en.md](../docs/TEST_ME.en.md) / [docs/TEST_ME.md](../docs/TEST_ME.md)
- [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md) / [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab v1.0.0](https://github.com/Edipcm-hash/sable-lab/releases/tag/v1.0.0)
- [Independent verification report](../docs/research/independent-verification-v1.0.en.md)

**This software is provided as-is; no express or implied warranty is given; no license has been selected.**
