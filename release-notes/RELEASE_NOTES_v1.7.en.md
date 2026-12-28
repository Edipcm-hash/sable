# Sable v1.7 Format-Frozen, Unaudited (Aqualad — Maintenance Release) — release notes

> [Türkçe](RELEASE_NOTES_v1.7.md) | **English**

**Date:** 27 December 2026  
**Tag:** `v1.7.0`  
**Cargo version:** `1.7.0`  
**Status:** **Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**

**Nickname:** **Aqualad** (Teen Titans) — **Maintenance Release**. Fan-chosen name; no
affiliation with or endorsement by DC Comics or Warner Bros. Discovery is implied.

## 1. Summary

v1.7 is the first maintenance release after the v1.6 decision release. It does not
change wire v1/v2, identity v1/v2, CLI behaviour or the JSON contract. The formats stay
frozen; v3 remains deferred. The release packages the post-v1.6 CI, tooling, benchmark
and documentation work as a new binary and adds Linux, macOS and Windows MSVC builds
alongside the Windows GNU package.

## 2. What changed since v1.6

- **CI:** the `osv-scan` job now passes with justified, time-limited suppressions for
  the dev-only `dudect-bencher -> clap 2 -> atty/ansi_term` chain. The Windows
  reproducibility job uses the runner's LLVM `llvm-dlltool` instead of MSYS2 GNU
  dlltool; both produced differing hashes, so the job remains non-blocking/diagnostic.
  GitHub Actions pins were refreshed (checkout v7.0.1, upload-artifact
  v7.0.2, osv-scanner v2.8.1), monthly Dependabot was configured for minor/patch
  updates, and CI now cancels superseded runs on the same ref.
- **Platform builds:** `platform-build.yml` builds Linux x86_64 GNU, macOS native and
  Windows x86_64 MSVC packages; v1.7 publishes those platform artifacts together with
  the Windows GNU package.
- **Tooling:** `scripts/trust_store.py` (checked trust-store validation, export and
  merge/replace import), `scripts/interop_age.py` (assisted single-file Sable ↔ age
  1.4 conversion through private temporary plaintext) and `scripts/bench_age.py`
  (rerunnable Sable vs age CLI comparison). These are helpers, not new format support.
- **Verification:** `scripts/check_docs.py` checks links, versions, Test Me counts,
  support tables and the README hash claim; CI also runs the trust-store self-test and
  Python syntax/help checks.
- **Documentation and community:** new key-management guide, updated release process
  for v1.6/v1.7 assets and signing status, support policy, issue-template contact
  links, scripts index; many stale version/count/status claims corrected; v1.2
  Buttercup name restored.
- **Security process:** GitHub private vulnerability reporting is enabled and linked
  from SECURITY.md/.en.md.
- **Benchmark:** comparisons with age 1.4.0, fcrypt 0.3.8 and pqcrypt 0.2.0 at 64/128
  MiB, 1 GiB and one-run 10 GiB; OS-reported peak working set at 1 and 10 GiB.
- **Fuzz:** the 180 s/target × 7 targets × 3 OS run passed; the fuzz workspace
  `cargo-deny` policy was fixed.

## 3. Verification summary

| Check | Result |
|---|---|
| Sable Rust tests | **67 Windows / 69 Unix** (unchanged) |
| Test Me v8 | **86 checks**, PASS |
| ACVP vectors | 115 |
| SMT framing checks | 7 |
| Fuzz targets | 7; 180 s/target × 3 OS run passed on 27 Dec 2026 |
| SBOM | CycloneDX 1.5, root `sable@1.7.0`, 140 components / 141 nodes |
| Reproducible binary (controlled local environment) | `98aaab70eb5681ff3ae966e533c15caa0bceabb01c164cdd35be0ca48637d90e` — **1,550,336 B** |

The release has **no** independent security audit, no external testing and no
certification. Passing tests, ACVP vectors, SMT checks and fuzz runs are not a
security proof. A short fuzz run is not a continuous campaign.

## 4. Assets

- `sable-v1.7.0-windows-x86_64-gnu.zip` (primary Windows GNU package)
- `sable-v1.7.0-linux-x86_64-gnu.zip`
- `sable-v1.7.0-macos-native.zip`
- `sable-v1.7.0-windows-x86_64-msvc.zip`
- `SHA256SUMS` (checksums for the published artifacts), `RELEASE_MANIFEST.json`
  (Windows GNU manifest), per-platform manifest files and `sbom.cdx.json`

Each ZIP contains its binary, SBOM, release manifest, README, SECURITY, licenses and
these release notes. Linux/macOS builds are CI artifacts; the Windows GNU package is
produced in the controlled local environment and is the binary covered by the
reproducible hash above.

Signing status: v1.2 release artifacts were SSH-signed; v1.7 assets do **not** include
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
- [Test snapshot v1.7 (EN)](../docs/assets/test-summary-v1.7.en.png) /
  [TR](../docs/assets/test-summary-v1.7.tr.png)
- [Benchmark](../docs/BENCHMARK.en.md)
- [Key management](../docs/KEY_MANAGEMENT.en.md)
- [Security policy](../SECURITY.en.md)
- [Compatibility matrix](../docs/COMPATIBILITY.en.md)
- [v3 decision](../docs/V3_DECISION.en.md)
- [Roadmap closure](../docs/ROADMAP_NEXT.en.md)
- [v1.6 release notes](RELEASE_NOTES_v1.6.en.md)
