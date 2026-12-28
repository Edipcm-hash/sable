# Sable v0.6.0-alpha.1 (Ben Tennyson) — ALPHA release notes

> [Türkçe](RELEASE_NOTES_v0.6.0-alpha.1.md) | **English**

**Date:** 20 December 2026
**Tag:** `v0.6.0-alpha.1`
**Status:** **ALPHA — not independently audited, do not use in production.**

v0.6 does not change the wire format, identity format or CLI. This release adds a
**controlled reproducible-build check** and **fuzz coverage for the identity header**.

## 1. Reproducible release check

- `scripts/check_reproducible.py` builds the release binary from scratch in two separate
  target directories (`target/repro-a`, `target/repro-b`).
- `RUSTFLAGS` gets `--remap-path-prefix=<repo>=/sable` and `SOURCE_DATE_EPOCH=0` is set,
  so the checkout path and timestamp do not vary between the two builds.
- The SHA-256 digest and size of both binaries are compared; the script fails on a
  difference.
- CI has a separate `reproducible` job (Ubuntu): `python3
  scripts/check_reproducible.py`.
- A local Windows x64 GNU run produced byte-identical release binaries (1,347,072 bytes).

This is a **controlled** same-machine/same-toolchain check. Byte identity is not
guaranteed across operating systems, compilers, libraries or environment variables; this
is not independent reproduction or a signed release.

## 2. Identity-header fuzz coverage

- New public API: `sable::identity::inspect_identity_header(&[u8])`. It validates the
  magic, version, KDF/AEAD identifiers and Argon2id parameters from a raw `.sdrk`
  header of at least 50 bytes without a passphrase; extra bytes are ignored. It does
  not open the encrypted secret or the AEAD tag.
- `inspect_identity_file` reads the file and uses this parser.
- New libFuzzer target: `fuzz/fuzz_targets/identity.rs`.
- Direct unit test for the new parser: short input, extra bytes, invalid
  magic/version/KDF/AEAD and out-of-range parameters.
- The `fuzz.yml` smoke job now runs `inspect`, `decrypt`, `public_keys`, `identity`.
- Fuzz READMEs (English/Turkish) were updated with the new target.

Adding the fuzz target is not a comprehensive fuzzing campaign or independent audit.
`cargo check --manifest-path fuzz/Cargo.toml --bins` succeeds in the local Windows GNU
environment; the libFuzzer smoke run is performed on GitHub Actions Ubuntu.

## 3. Tests and verification status

| Check | Result |
|---|---|
| Production tests | **35 on Windows, 36 on Unix** (11 unit; includes the new header-parser test) |
| ACVP vectors | **115 cases** (ML-KEM-768 60, ML-DSA-65 55) |
| Sable Lab tests | **14/14** |
| Clippy (`-D warnings`) / fmt | clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| `scripts/check_reproducible.py` | two release builds byte-identical (local Windows) |
| GitHub CI | test, audit, deny and reproducible jobs |
| Independent verification | [independent-verification-v0.6.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.6.en.md) |

The independent verification report was added before release. Passing tests, ACVP
vectors, `cargo deny` or the reproducibility check is not a security proof.

## 4. Compatibility and dependencies

- Wire format, identity format, cryptographic construction and CLI are the same as
  v0.5.0-alpha.1.
- No new normal or dev dependencies; the SBOM root version becomes `0.6.0-alpha.1`
  (CycloneDX 1.5, 139 components, 140 dependency nodes).
- New public API: `sable::identity::inspect_identity_header`. Existing
  `inspect_identity_file` behavior is preserved; for short files the read error is
  still produced by `read_exact`.
- Added a separate CI `reproducible` job; test, audit, deny and SBOM drift steps remain.
- Added the `identity` binary to the fuzz crate.

## 5. Known limitations

- **ALPHA; no independent audit.**
- Reproducibility was verified only in a controlled same environment; there is no
  cross-environment guarantee, signed release or independent reproduction.
- No comprehensive side-channel measurement, masking review or independent evaluation;
  `examples/timing_probe.rs` is exploratory.
- Memory locking is limited to short-lived buffers and is best-effort; there is no
  Windows ACL/DPAPI/TPM/HSM support or long-lived key locking.
- No comprehensive libFuzzer campaign; four targets and a smoke job exist.
- `cargo deny` only warns about duplicate versions.
- Sender signing is optional; without `--from` or an out-of-band-verified `.sigpub`,
  ownership of the signing key is not proven.
- The SL-128 laboratory track is outside production and unchanged in v0.6.

## 6. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md) / [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [scripts/check_reproducible.py](../scripts/check_reproducible.py)
- [fuzz/README.md](../fuzz/README.md) / [fuzz/README.tr.md](../fuzz/README.tr.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [lab/docs/research/independent-verification-v0.6.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.6.en.md)

**This software is provided as-is; no express or implied warranty is given.**
