# Sable vB-0.7 Beta (Ed) — BETA release notes

> [Türkçe](RELEASE_NOTES_vB-0.7-beta.md) | **English**

**Date:** 21 December 2026
**Tag:** `vB-0.7-beta`
**Cargo version:** `0.7.0-beta.1`
**Status:** **BETA — not independently audited, do not use in production.**

The seventh beta release. The wire format, identity format, cryptographic construction
and CLI behavior are unchanged. This is the **side channel and memory** step of the
v1.0 roadmap: two new exploratory DudeCT probes and a new note documenting measurement
uncertainty.

## 1. Side-channel probes — new coverage

- [`examples/timing_probe.rs`](../examples/timing_probe.rs) now contains four probes:
  - `x25519_scalar_bit3` (existing)
  - `mlkem_decapsulation_valid_vs_invalid` (existing)
  - **`aes256gcm_tag_valid_vs_invalid` (new):** compares a valid tag with a tag whose
    first bit is flipped over a fixed AES-256-GCM ciphertext.
  - **`ed25519_verify_valid_vs_invalid` (new):** compares a valid signature with a
    signature whose first bit is flipped for a fixed Ed25519 key and message.
- New [`docs/SIDE_CHANNEL.en.md`](../docs/SIDE_CHANNEL.en.md) /
  [`Türkçe`](../docs/SIDE_CHANNEL.md): what the probes do, run commands, vB-0.7 local
  observations and firm limits.
- Local observation (same Windows x64 GNU machine, release, **three runs each**, not
  proof):

| Probe | max t | tau (approx.) | n |
|---|---|---|---:|
| AES-256-GCM tag | +1.48 · +11.77 · +12.83 | 0.010 · 0.083 · 0.091 | ~0.020M |
| Ed25519 verify | +72.45 · −74.90 · −62.18 | ≈0.68–0.90 | ~0.007–0.008M |

- **Interpretation:** the Ed25519 probe operates on public signature/message data; a
  valid/invalid signature difference is not a secret-key difference and may come from
  the verification-result branch. The AES-GCM probe also compares public tags; its t
  values varied between runs. A higher |t| is not by itself a vulnerability proof; a
  low t is not a proof of safety. These probes must not be used for constant-time
  claims.
- These probes do not run in CI; power/EM, cache, speculative execution and OS effects
  are out of scope. Long/multiple measurements, independent hardware and expert review
  have not been done.

## 2. Memory scope — review

- No new locked-memory claim was added in vB-0.7.
- Short-lived chunk plaintext and identity-secret serialization stay in `LockedBuffer`
  (64 KiB); transient CEK/KEK stays in `LockedKey` (4 KiB usable payload). Locking is
  best-effort and `zeroize` still runs on drop when locking fails.
- Known unlocked areas: long-lived `Identity`/signing keys, Argon2id working memory,
  `shared_x`/`shared_ml`/`ikm` intermediates and dependency copies. Hibernation, core
  dumps and privileged memory access are out of scope.
- Constant-time behavior and memory zeroization are separate concepts; this release
  proves neither.

## 3. Sable Lab vB-0.7

- `sl128/tests/sl128.rs`: added `byte_codecs_roundtrip_and_use_little_endian_words`; it
  verifies the little-endian word layout and round-trip of the 16-byte block and
  32-byte key codecs.
- Lab test count **18** (7 library + 11 integration); Python reference 9/9. The `sl128`
  crate version 0.2.2 and SL-128 v0.2 design are unchanged.
- The Lab release is published in sync with the same `vB-0.7-beta` tag:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.7-beta>

## 4. Release name

- vB-0.7 Beta character: **Ed** (Ed, Edd n Eddy).
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby),
  vB-0.3 (Darwin Watterson), vB-0.4 (Benson), vB-0.5 (Courage), vB-0.6 (Bloo) and
  vB-0.7 (Ed) names are preserved.
- Nicknames are fan-chosen; no affiliation with or endorsement by Cartoon Network or
  Warner Bros. Discovery is implied.

## 5. Tests and verification status

| Check | Result |
|---|---|
| Production tests (Sable Rust) | **37 on Windows, 38 on Unix** (12 unit + 1 deterministic KAT; Unix-only permission test included); unchanged |
| Test Me smoke | **43 checks** (`scripts/test_me.py`) |
| ACVP vectors | **115 cases** |
| Sable Lab tests | **18/18** (7 library + 11 integration); Python reference 9/9 |
| Side channel | Four exploratory DudeCT probes; the two new ones were run three times locally; not proof |
| SBOM | CycloneDX 1.5; 139 components / 140 nodes; structural + schema validation; root `0.7.0-beta.1` |
| Packaging | `sable-vB-0.7-beta-windows-x86_64-gnu.zip`, `RELEASE_MANIFEST.json`, `SHA256SUMS`, SBOM (with the release) |
| Fuzz targets | Six: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations` |
| Clippy (`-D warnings`) / fmt | Sable and Lab clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| `scripts/check_reproducible.py` | two release builds byte-identical (controlled environment) |
| GitHub CI (Sable) | test, audit, deny, reproducible, windows-test; SBOM schema/packaging smoke |
| GitHub CI (sable-lab) | fmt, clippy, tests, Python reference, link check |
| Independent verification | [docs/research/independent-verification-vB-0.7.en.md](../docs/research/independent-verification-vB-0.7.en.md) |

## 6. Compatibility and dependencies

- Wire format, identity format and cryptographic construction are the same as vB-0.6
  Beta.
- No new normal or dev dependencies; the `sbom.cdx.json` root is `0.7.0-beta.1`
  (CycloneDX 1.5, 139 components, 140 dependency nodes).
- Test counts: Sable Rust 37/38 and Test Me 43 unchanged; Lab 17 → **18**.
- `verify_signature`, JSON outputs, deterministic KATs, fuzz targets, `cargo deny`,
  SBOM validation/packaging and the `reproducible` CI job remain.
- The vB-0.7 release will attach the Windows x86_64 GNU archive, SBOM, manifest and
  `SHA256SUMS`; there is no code signing or SLSA provenance.

## 7. Known limitations

- **BETA; no independent audit.** The beta label is a release-train name, not a security
  certification.
- Side-channel probes are exploratory: one machine/compiler, short duration, limited
  samples. Results are not constant-time proof, vulnerability proof or a complete
  evaluation. There is no independent measurement or expert review.
- Memory locking covers only short-lived buffers and is best-effort; long-lived keys,
  Argon2id memory and shared/IKM intermediates are not locked.
- The published artifact contains only the Windows x86_64 GNU binary; other platforms
  need separate builds. There is no code signing, signed checksum or SLSA provenance.
- Reproducibility was verified only in a controlled same environment; not a
  cross-environment guarantee.
- The new fuzz target deepens coverage; no comprehensive/long fuzz campaign exists.
- The Test Me script is a narrow black-box smoke test, not a security audit.
- v1.0 Stable Untested is only a roadmap; "Untested" explicitly states no independent
  external testing has been done.
- KATs are deterministic regression vectors; not a security proof or official ACVP
  certification.
- Performance numbers are approximate, noisy and single-machine; not a formal benchmark
  or cross-platform guarantee.

## 8. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.en.md](README.en.md) / [release-notes/README.md](README.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/SIDE_CHANNEL.en.md](../docs/SIDE_CHANNEL.en.md) / [Türkçe](../docs/SIDE_CHANNEL.md)
- [docs/RELEASE_PROCESS.en.md](../docs/RELEASE_PROCESS.en.md) / [Türkçe](../docs/RELEASE_PROCESS.md)
- [docs/TEST_ME.en.md](../docs/TEST_ME.en.md) / [docs/TEST_ME.md](../docs/TEST_ME.md)
- [docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md) /
  [Turkish](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md)
- [examples/timing_probe.rs](../examples/timing_probe.rs)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.7-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.7-beta)
- [Independent verification report](../docs/research/independent-verification-vB-0.7.en.md)

**This software is provided as-is; no express or implied warranty is given.**
