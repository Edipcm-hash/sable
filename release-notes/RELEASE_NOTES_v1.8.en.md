# Sable v1.8 Format-Frozen, Unaudited (Kid Flash — Dependency Migration) — release notes

> [Türkçe](RELEASE_NOTES_v1.8.md) | **English**

**Date:** 27 December 2026  
**Tag:** `v1.8.0`  
**Cargo version:** `1.8.0`  
**Status:** **Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**

**Nickname:** **Kid Flash** (Teen Titans) — **Dependency Migration**. Fan-chosen name; no
affiliation with or endorsement by DC Comics or Warner Bros. Discovery is implied.

## 1. Summary

v1.8 is the dependency-migration release after v1.7. It updates the crypto and RNG
stack to current major versions and adapts Sable's code to their APIs. Wire v1/v2,
identity v1/v2, CLI behaviour and the JSON contract do not change; the formats stay
frozen and v3 remains deferred. The deterministic known-answer vectors are unchanged.

## 2. What changed since v1.7

- **Crypto/RNG dependencies:** `rand 0.8 → 0.10.5`, `aes 0.8 → 0.9.4`,
  `aes-gcm 0.10 → 0.11.1`, `argon2 0.5 → 0.6.0`, `ghash 0.5 → 0.6.0` and
  `polyval 0.6 → 0.7.3`. No change to algorithms, parameters, key derivation,
  nonces, framing or signatures.
- **Code migration:** `RngCore` → `Rng` / `TryRng` + `TryCryptoRng`; OS entropy uses
  `SysRng` through an infallible `UnwrapErr` adapter; AES-GCM uses `AeadInOut` with
  `InOutBuf`; `Nonce`/`Tag` conversions use `From`/`TryFrom`. The deterministic test
  RNG and `examples/timing_probe.rs` were updated too.
- **Dependency tree:** the SBOM shrinks from **140 components / 141 nodes** to
  **130 components / 131 nodes**; duplicate-version exemptions for the old digest,
  `cpufeatures`, `getrandom` and `rand_core` lines were removed from `deny.toml` and
  `fuzz/deny.toml`.
- **Verification:** all 66 Rust tests plus the doc test and the deterministic KATs pass;
  clippy with `-D warnings` passes; `cargo deny check` passes without skip warnings.
- **Benchmark (v1.8, same machine):** at 64/128/1024 MiB (3 runs, medians), Sable
  encrypts at 908.1 / 978.0 / 991.3 MiB/s and decrypts at 752.3 / 867.1 / 1017.0 MiB/s.
  That is 77.7% / 77.4% / 74.9% of age 1.4.0 encrypt speed and 62.9% / 66.0% / 74.5%
  of its decrypt speed. A one-run 10 GiB cached/sparse check measured 1,390.4 MiB/s
  encrypt and 1,556.3 MiB/s decrypt (age: 1,415.2 / 1,341.2). See
  [BENCHMARK](../docs/BENCHMARK.en.md); these are single-machine figures, not a
  guarantee, and the 1 GiB 80%-of-age target remains unmet.
- **No change:** test count (67 Windows / 69 Unix, 86 Test Me checks), ACVP 115, SMT 7,
  fuzz targets 7, CLI/JSON contract, format version. The fuzz campaign was not rerun
  for this dependency update; the v1.7 180 s/target × 7 targets × 3 OS run predates it.

## 3. Verification summary

| Check | Result |
|---|---|
| Sable Rust tests | **67 Windows / 69 Unix** (unchanged) |
| Test Me v9 | **86 checks**, PASS |
| ACVP vectors | 115 |
| SMT framing checks | 7 |
| Fuzz targets | 7; no new campaign for v1.8 |
| SBOM | CycloneDX 1.5, root `sable@1.8.0`, 130 components / 131 nodes |
| Reproducible binary (controlled local environment) | `d6fe3df82961e35c77a09f84eb1e50487c9111041391948f3dae3027b26268ef` — **1,605,632 B** |

The release has **no** independent security audit, no external testing and no
certification. Passing tests, ACVP vectors, SMT checks and fuzz runs are not a
security proof.

## 4. Assets

- `sable-v1.8.0-windows-x86_64-gnu.zip` (primary Windows GNU package)
- `sable-v1.8.0-linux-x86_64-gnu.zip`
- `sable-v1.8.0-macos-native.zip`
- `sable-v1.8.0-windows-x86_64-msvc.zip`
- `SHA256SUMS` (checksums for the published artifacts), `RELEASE_MANIFEST.json`
  (Windows GNU manifest), per-platform manifest files and `sbom.cdx.json`

Each ZIP contains its binary, SBOM, release manifest, README, SECURITY, licenses and
these release notes. Linux/macOS builds are CI artifacts; the Windows GNU package is
produced in the controlled local environment and is the binary covered by the
reproducible hash above.

Signing status: v1.2 release artifacts were SSH-signed; v1.8 assets do **not** include
a signature bundle. There is no code signing or SLSA provenance.

## 5. Not delivered / limits

- No independent security audit or external testing.
- No OpenPGP/RFC 9980 support; age 1.4 has only the assisted conversion helper.
- No v3 format, metadata privacy, key commitment, forward secrecy or anti-replay.
- No KMS/HSM/TPM, hardware key, smart card, Windows Hello/passkey or GUI.
- No parallel chunk streaming, low-memory limit test or cold-cache benchmark.
- No key recovery, escrow, PKI, automatic rotation or revocation list.
- No official full ACVP/FIPS validation, SLSA provenance, code signing or independent
  rebuild.
- `pqfe` and `jfcrypt` are not in the benchmark set; jfcrypt 1.0.0 did not build for
  Windows in this environment.
- Windows hosted-runner reproducibility still differs and its job is non-blocking;
  only the controlled local rebuild is byte-identical.
- No guarantee that every report receives a response within a given time; see
  [SUPPORT.md](../SUPPORT.md).

## 6. Credits

Team Lead: Edipcm. Community support and feedback: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. Open-source cryptography and tooling acknowledgements are in
[CREDITS.en.md](../CREDITS.en.md).

## 7. Links

- [README](../README.md)
- [Test snapshot v1.8 (EN)](../docs/assets/test-summary-v1.8.en.png) /
  [TR](../docs/assets/test-summary-v1.8.tr.png)
- [Benchmark](../docs/BENCHMARK.en.md)
- [Key management](../docs/KEY_MANAGEMENT.en.md)
- [Security policy](../SECURITY.en.md)
- [Compatibility matrix](../docs/COMPATIBILITY.en.md)
- [v3 decision](../docs/V3_DECISION.en.md)
- [Roadmap closure](../docs/ROADMAP_NEXT.en.md)
- [v1.7 release notes](RELEASE_NOTES_v1.7.en.md)
