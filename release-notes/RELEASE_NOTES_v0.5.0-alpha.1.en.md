# Sable v0.5.0-alpha.1 (Garnet) — ALPHA release notes

> [Türkçe](RELEASE_NOTES_v0.5.0-alpha.1.md) | **English**

**Date:** 20 December 2026
**Tag:** `v0.5.0-alpha.1`
**Status:** **ALPHA — not independently audited, do not use in production.**

v0.5 does not change the wire format, identity format or CLI. This release brings
**memory hardening**, a **supply-chain policy** and **an exploratory starting point for
side-channel measurement**.

## 1. Short-lived locked buffers

- `src/mem.rs`: page-aligned 64 KiB `LockedBuffer`. `mlock` (Unix) / `VirtualLock`
  (Windows) are called through the safe API of the `region 4.0.2` crate;
  `#![forbid(unsafe_code)]` is preserved.
- Uses:
  - the serialized identity secret while creating or opening an identity file,
  - the short-lived plaintext buffer during chunk encryption/decryption.
- The buffer is `zeroize`d before it is released; the memory lock is then dropped.
- Locking is **best-effort**: if the operating system refuses it (e.g. a low
  `RLIMIT_MEMLOCK`), the buffer remains usable and is still zeroized on drop. In that
  case the pages are not guaranteed to stay in RAM.
- 3 new unit tests.

Out of scope: long-lived key objects, Argon2id memory, password buffers, core dumps,
hibernation, cold-boot attacks and copies made inside dependent libraries.

CEK/KEK, shared secrets, temporary keys, password buffers and Argon2id memory are
`zeroize`d but not locked. The first temporary plaintext `Vec` returned by the library
during encryption/decryption is also not locked; it is zeroized after being copied into
the locked buffer. The 16 KiB alignment targets 4 KiB/16 KiB page sizes; on a platform
with 64 KiB pages `region::lock` may round into adjacent pages.

## 2. Supply-chain policy

- `deny.toml`: advisory, license, ban and source policy for `cargo deny check`.
  - RustSec advisories are denied.
  - License allow-list: MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception,
    BSD-2-Clause, BSD-3-Clause, Unicode-3.0. The root package has
    `publish = false`, so it is ignored as a private package in the license check.
  - Wildcard version requirements are denied; duplicate versions are warnings.
  - Only the crates.io registry is allowed; unknown git sources are denied.
- Separate CI `deny` job: `EmbarkStudios/cargo-deny-action@v2.1.5`, `command: check`,
  `rust-version: "1.87"` (matching the project MSRV).
- Added `dudect-bencher 0.7.0` as a dev dependency; regenerated `sbom.cdx.json`
  (139 components, 140 dependency nodes from Cargo metadata).
- `cargo deny check` passed locally with `cargo-deny 0.22.3`; only duplicate-version
  warnings remain (e.g. `rand` 0.8 and 0.10, `sha2` 0.10 and 0.11).

## 3. Exploratory start for side-channel measurement

`examples/timing_probe.rs` contains two timing probes using `dudect-bencher 0.7.0`:

- `x25519_scalar_bit3`: bit 3 of random X25519 scalars is 0 (Left) or 1 (Right); fixed
  basepoint. The scalar is clamped by X25519; the probe still looks for a timing
  difference between the two bit patterns.
- `mlkem_decapsulation_valid_vs_invalid`: a valid ML-KEM-768 ciphertext (Left) versus a
  one-bit-flipped ciphertext taking the implicit-rejection path (Right).

Run:

```powershell
cargo run --release --example timing_probe -- --filter x25519
cargo run --release --example timing_probe -- --filter mlkem
```

**One local run (Windows x64 GNU, release, 20 December 2026):**

| Probe | Samples (approx.) | max \|t\| | max tau |
|---|---:|---:|---:|
| `x25519_scalar_bit3` | 49,000 | 2.09 | -0.00949 |
| `mlkem_decapsulation_valid_vs_invalid` | 20,000 | 1.55 | 0.01101 |

The conventional DudeCT threshold is `|t| > 5`; the values from this single run are
below the threshold. **This is not a constant-time proof.** There is one sample set,
one machine and only two chosen input distributions; other distributions, CPUs,
compilers and operating systems may produce different results. This probe is not a
side-channel audit, masking review or independent evaluation.

## 4. Tests and verification status

| Check | Result |
|---|---|
| Production tests | **34 on Windows, 35 on Unix** (10 unit, 5 ACVP, 4 CLI, 2 robustness, 9 end-to-end + 1 Unix-only permission test, 3 signed, 1 documentation) |
| ACVP vectors | **115 cases** (ML-KEM-768 60, ML-DSA-65 55) |
| Sable Lab tests | **14/14** |
| Clippy (`-D warnings`) / fmt | production + lab + timing probe clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| GitHub CI | test, separate deny, audit and SBOM artifact steps |
| Independent verification | [independent-verification-v0.5.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.5.en.md) |

The independent verification report was added before release. Passing tests, ACVP
vectors, `cargo deny` or a DudeCT run is not a security proof.

## 5. Compatibility and dependencies

- Wire format, identity format, cryptographic construction and CLI are the same as
  v0.4.0-alpha.1.
- New normal dependency: `region 4.0.2` (MIT; `mach2 0.7.0` on macOS).
- New dev dependency: `dudect-bencher 0.7.0` (MIT OR Apache-2.0).
- SBOM updated: CycloneDX 1.5, root `sable@0.5.0-alpha.1`; the component count grows
  from the previous SBOM because of the new dev dependencies.
- Added a separate CI `deny` job; the test job and SBOM drift check are preserved.

## 6. Known limitations

- **ALPHA; no independent audit.**
- Memory locking is limited to the short-lived buffers above and is best-effort; there
  is no Windows ACL/DPAPI/TPM/HSM support.
- No comprehensive side-channel measurement, masking review or independent evaluation;
  the timing probe is exploratory.
- No signed release or reproducible build. `cargo deny` only warns about duplicate
  versions; those are not vulnerability findings.
- No comprehensive libFuzzer campaign; targets and a CI fuzz smoke job exist.
- Sender signing is optional; without `--from` or an out-of-band-verified `.sigpub`,
  ownership of the signing key is not proven.
- The SL-128 laboratory track is outside production and unchanged in v0.5.

## 7. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md) / [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [examples/timing_probe.rs](../examples/timing_probe.rs)
- [deny.toml](../deny.toml)
- [sbom.cdx.json](../sbom.cdx.json)
- [lab/docs/research/independent-verification-v0.5.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.5.en.md)

**This software is provided as-is; no express or implied warranty is given.**
