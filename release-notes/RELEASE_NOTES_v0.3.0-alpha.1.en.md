# Sable v0.3.0-alpha.1 (Dexter) — ALPHA release notes

> [Türkçe](RELEASE_NOTES_v0.3.0-alpha.1.md) | **English**

**Date:** 20 December 2026
**Tag:** `v0.3.0-alpha.1`
**Status:** **ALPHA — no independent audit, do not use in production.**

v0.3 does not change the encryption format or CLI of previous releases. This release
focuses on **verification, robustness, fuzzing infrastructure, and CI** work.

## 1. NIST ACVP vector tests

`tests/acvp.rs` tests the two primitives Sable uses against official NIST ACVP vectors.
The vectors were taken from the `internalProjection.json` files of the
`usnistgov/ACVP-Server` repository at commit `c719d09ba78c58c8a2083f0967c23fafb2e088bc`
and filtered to ML-KEM-768 and ML-DSA-65 groups only.

| File | Coverage | Cases |
|---|---|---:|
| `tests/vectors/ml_kem_768_acvp.json` | ML-KEM-768 keyGen (25), encapsulation (25), decapsulation (10; including implicit rejection) | **60** |
| `tests/vectors/ml_dsa_65_acvp.json` | ML-DSA-65 keyGen (25), deterministic pure external sigGen (15), pure external sigVer (15; valid + corrupted signature/message) | **55** |

In total, **115 ACVP cases** are tested:

- ML-KEM: equality of `dk/ek` generation from `d,z` seeds with the official values;
  equality of `c/k` in deterministic encapsulation with `m`; obtaining the expected shared
  secret when decapsulating with the official `dk` and `c` (including implicit rejection
  on malformed ciphertexts).
- ML-DSA: generation of `pk` from the official `seed`; with the official expanded `sk`,
  the deterministic pure ML-DSA signature with context equals the official signature; in
  `sigVer` vectors, valid signatures are accepted and corrupted signatures are rejected.

The test code directly tests Sable's `ml-kem 0.2.3` and `ml-dsa 0.1.3` dependencies; this
is **implementation verification** of the libraries for the tested profile, not an
independent audit, FIPS 140-3 certification, or ACVP compliance for all FIPS 203/204
profiles.

- Source, filters, and SHA-256 digests: [tests/vectors/README.md](../tests/vectors/README.md)
- For `ml-kem`, the `deterministic` Cargo feature enables the KAT API; it does not change
  the normal random key generation and encapsulation path. `serde_json` is only a
  dev-dependency.

## 2. Robustness tests

`tests/robustness.rs` adds a deterministic regression net to ensure no panics on untrusted
inputs:

- 1500 mutated signed v2 containers (bit flips, truncation, insertion, deletion, slice
  copying, multiple corruptions, emptying),
- 600 random inputs of 0–599 bytes,
- 2000 malformed public-key strings and random raw keys of various lengths.

Each input is passed to `inspect`, `decrypt_with_info`, or the public-key decoders; the
test fails on a panic or unexpected crash. These tests are a fast regression net and do
not replace coverage-guided fuzzing.

## 3. Fuzzing infrastructure

cargo-fuzz/libFuzzer targets were added under `fuzz/`:

- `inspect` — container header parsing,
- `decrypt` — decrypting v1/v2 containers with a valid recipient identity,
- `public_keys` — recipient and signature public-key raw/text decoders.

The `.github/workflows/fuzz.yml` manual workflow installs nightly + cargo-fuzz on Ubuntu
and runs a time-limited smoke run for each target. `fuzz/README.md` explains usage and the
local limitation.

**No long/coverage-guided fuzz campaign was completed in this release.** The development
environment is `x86_64-pc-windows-gnu`; cargo-fuzz/libfuzzer-sys cannot link on this target
(ASan/linker limitation). The targets were added to be run on Linux/macOS or a Windows MSVC
environment; deterministic robustness tests were run locally.

## 4. CI and supply chain

- `.github/workflows/ci.yml` (Ubuntu): `cargo fmt --check`, `cargo clippy --all-targets
  -- -D warnings`, production tests, documentation tests, lab fmt/clippy/tests, release
  build, and dependency security advisory scanning with RustSec `audit-check`.
- `.github/workflows/fuzz.yml`: manual fuzz smoke workflow.
- This provides continuous CI and audit visibility; there is still no SBOM, `cargo deny`
  policy file, signed release, reproducible build, or independent audit.

### Dependency security fix

The RustSec scan in the first CI run warned about `RUSTSEC-2026-0620` (AVX-512 backend
scalar multiplication bug) for `curve25519-dalek 4.1.3`. Dependencies were upgraded to
patched versions:

- `ed25519-dalek 2.2.0 → 3.0.0`
- `x25519-dalek 2.0.1 → 3.0.0`
- `curve25519-dalek 4.1.3 → 5.1.0` (RustSec `patched >=5.1.0`)

Although the X25519 x-only multiplication is not affected by this bug, the entire
dependency tree was moved to the patched version. RNG usage was adapted to the new dalek
API; the wire format and generated cryptographic outputs did not change, and tests and
ACVP vectors gave the same results.

## 5. Test and verification status

| Check | Result |
|---|---|
| Production tests | **31/31**: 7 unit, 5 ACVP, 4 CLI, 2 robustness, 9 end-to-end, 3 signed container, 1 documentation |
| ACVP vectors | **115 cases** (ML-KEM-768 60, ML-DSA-65 55) — official NIST ACVP-Server filter |
| Sable Lab tests | **14/14** |
| Clippy (`-D warnings`) / fmt | production + lab clean |
| Independent verification | [independent-verification-v0.3.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.3.en.md) |
| Fuzz targets | 3 targets added; no libFuzzer campaign was run on local Windows-GNU |
| CI | workflows added; first-run results on GitHub are on the workflow page |

The independent verification report was added before release; it contains its findings
and remaining risks. Passing tests or ACVP vectors is not a security proof.

## 6. Compatibility and upgrade

- In v0.3.0-alpha.1, the wire format, cryptographic construction, identity format, KAT
  values, and CLI did not change. v1/v2 containers and identity files produced with
  v0.2.0-alpha.1 are compatible.
- The new `tests/acvp.rs`, `tests/robustness.rs`, `tests/vectors/`, `fuzz/`, and
  `.github/workflows/` are test/CI assets; they do not change application behavior.
- The `ml-kem` `deterministic` feature only adds a test API; the production RNG path is
  the same.

## 7. Known limitations / not done

- No independent cryptographic/code review or penetration testing.
- No FIPS 140-3, Common Criteria, or full ACVP certification; only partial ACVP vector
  verification.
- Coverage-guided fuzz campaign, `cargo deny`, SBOM, signed release, reproducible build,
  and supply-chain hardening have not been completed.
- No side-channel/timing measurement (`dudect`), constant-time proof,
  `mlock`/`VirtualLock`, Windows ACL/DPAPI/TPM/HSM integration, or secure memory locking.
- The sender signature is still optional; without `--from` or an out-of-band verified
  `.sigpub`, ownership of the signature key is not proven. v1 unsigned containers are
  accepted.
- The SL-128 laboratory line is non-production and was not changed in v0.3.
- This is an **ALPHA** release; it cannot be used for production data or real secrets.

## 8. Quick commands

```powershell
# Production tests (31) and lint
.\scripts\build.ps1 test --offline --quiet
.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings
.\scripts\build.ps1 fmt --check

# Only ACVP and robustness tests
cargo test --test acvp --offline --quiet
cargo test --test robustness --offline --quiet

# Lab
cd lab\sl128
cargo test --offline --quiet

# Fuzz (Linux/macOS or Windows MSVC; nightly + cargo-fuzz)
cd ..\..
cargo install cargo-fuzz --locked
cargo +nightly fuzz run inspect
```

## 9. References and documentation

- [README.md](../README.md) (English), [README.tr.md](../README.tr.md) (Turkish)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md), [docs/ARCHITECTURE.en.md](../docs/ARCHITECTURE.en.md),
  [docs/FORMAT.en.md](../docs/FORMAT.en.md), [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md)
- [tests/vectors/README.md](../tests/vectors/README.md) — ACVP source and filters
- [fuzz/README.md](../fuzz/README.md)
- [Changelog (English)](../CHANGELOG.md#english), [SECURITY.en.md](../SECURITY.en.md)
- NIST ACVP-Server: <https://github.com/usnistgov/ACVP-Server>
- FIPS 203: <https://csrc.nist.gov/pubs/fips/203/final>; FIPS 204:
  <https://csrc.nist.gov/pubs/fips/204/final>; RFC 8032: <https://www.rfc-editor.org/rfc/rfc8032>

**This software is provided as is; no express or implied warranty is given. To report
bugs privately, see [SECURITY.en.md](../SECURITY.en.md).**
