# Sable v1.9 Format-Frozen, Unaudited (Speedy — Verification & Prototype Release) — release notes

> [Türkçe](RELEASE_NOTES_v1.9.md) | **English**

**Date:** 27 December 2026  
**Tag:** `v1.9.0`  
**Cargo version:** `1.9.0`  
**Status:** **Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**

**Nickname:** **Speedy** (Teen Titans) — **Verification & Prototype Release**. Fan-chosen
name; no affiliation with or endorsement by DC Comics or Warner Bros. Discovery is implied.

## 1. Summary

v1.9 is the verification and prototype release after v1.8. It closes verification gaps
left after the dependency migration and fixes the hosted Windows reproducibility job.
Wire v1/v2, identity v1/v2, CLI behaviour and the JSON contract do not change; the
formats stay frozen and v3 remains deferred.

## 2. What changed since v1.8

- **Windows reproducibility — root cause fixed.** Diagnostic binaries differed in only
  24 bytes: PE `TimeDateStamp`, three repeated timestamps and the `RSDS` PDB GUID. The
  runner's default MSVC-host toolchain emitted these when targeting `windows-gnu`.
  Pinning GNU-host Rust `1.100.0-x86_64-pc-windows-gnu` makes the two hosted builds
  byte-identical (`6d62866a…`, run `52094140380`). The job is now **blocking**; CI run
  `52096025710` is green with it. Hosted and local hashes are not claimed equal.
- **Bounded memory and cold cache.** New `scripts/bench_memory.py`:
  - Windows: 32 MiB Job Object limit, 256 MiB file; encrypt 0.263 s / 972.1 MiB/s,
    peak 6.8 MiB; decrypt 0.279 s / 919.0 MiB/s, peak 24.7 MiB; round-trip matched.
    At 8 MiB decrypt fails on the 19,922,944-byte Argon2id allocation, confirming
    enforcement.
  - Linux CI (`52090367120`): 96 MiB `RLIMIT_AS`, 512 MiB file; warm 342.0/352.0 MiB/s
    and cold-cache request 256.4/197.2 MiB/s; peaks 3.6/22.2 MiB.
- **pqfe 1.7.1 benchmark.** New `scripts/bench_pqfe.py`: 318.2/446.5/772.0 MiB/s
  encrypt, 305.5/443.6/745.2 MiB/s decrypt at 64/128/1024 MiB; one-run 10 GiB
  1,085.7/1,108.7 MiB/s. This is pqfe's **passphrase container** (Argon2id), not a
  public-key recipient envelope.
- **GUI prototype.** New `scripts/sable_gui.py` and `docs/GUI_PROTOTYPE(.en).md`:
  Tkinter prototype for keygen/encrypt/decrypt/verify. Passphrase uses a private
  temporary file (POSIX 0600, Windows current-user ACL) and is never logged. An
  offscreen keygen→encrypt→decrypt smoke passed. It is **not audited and not packaged**.
- **Fuzz rerun.** 180 s/target × 7 targets × 3 OS on the migrated dependencies: run
  `52090590125` passed on Ubuntu, Windows and macOS.
- **CI:** new `memory-check.yml` runs the Linux bounded-memory and cold-cache checks;
  the Windows reproducibility job now carries no diagnostic upload and is blocking.
- **Docs:** benchmark, roadmap closure, threat model, release process, scripts index
  and compatibility notes updated; history rows for v1.7/v1.8 restored.

## 3. Verification summary

| Check | Result |
|---|---|
| Sable Rust tests | **67 Windows / 69 Unix** (unchanged) |
| Test Me v10 | **86 checks**, PASS |
| ACVP vectors | 115 |
| SMT framing checks | 7 |
| Fuzz | 180 s/target × 7 targets × 3 OS run `52090590125` passed |
| SBOM | CycloneDX 1.5, root `sable@1.9.0`, 130 components / 131 nodes |
| Reproducible binary (controlled local environment) | `f648236a453adad411a91edd9f702ca32034d3e7739425468b536e604ef6a6f3` — **1,605,632 B** |
| Hosted Windows GNU | two builds byte-identical, `6d62866a…`, run `52094140380` |
| Final CI | run `52096025710` success (blocking reproducibility) |

The release has **no** independent security audit, no external testing and no
certification. Passing tests, ACVP vectors, SMT checks, fuzz runs and memory checks
are not a security proof.

## 4. Assets

- `sable-v1.9.0-windows-x86_64-gnu.zip` (primary Windows GNU package)
- `sable-v1.9.0-linux-x86_64-gnu.zip`
- `sable-v1.9.0-macos-native.zip`
- `sable-v1.9.0-windows-x86_64-msvc.zip`
- `SHA256SUMS`, `RELEASE_MANIFEST.json` (Windows GNU manifest), per-platform manifests
  and `sbom.cdx.json`

Each ZIP contains its binary, SBOM, release manifest, README, SECURITY, licenses and
these release notes. Linux/macOS builds are CI artifacts; the Windows GNU package is
produced in the controlled local environment and is the binary covered by the
reproducible hash above.

Signing status: v1.2 release artifacts were SSH-signed; v1.9 assets do **not** include
a signature bundle. There is no code signing or SLSA provenance.

## 5. Not delivered / limits

- No independent security audit or external testing.
- No OpenPGP/RFC 9980 support; age 1.4 has only the assisted conversion helper.
- No v3 format, metadata privacy, key commitment, forward secrecy or anti-replay.
- No KMS/HSM/TPM, hardware key, smart card, Windows Hello/passkey or keychain
  integration. The GUI is an unaudited Tkinter prototype, not a packaged product UI.
- No parallel chunk streaming. Bounded-memory runs exist (32 MiB Windows Job Object,
  96 MiB Linux RLIMIT_AS); Windows cold-cache and 10 GiB cold-cache were not run, and
  the Linux cold-cache request is best-effort.
- No key recovery, escrow, PKI, automatic rotation or revocation list.
- No official full ACVP/FIPS validation, SLSA provenance, code signing or independent
  rebuild.
- jfcrypt was not measured: its Windows build fails on Unix fd APIs. pqfe 1.7.1 was
  measured only as a passphrase container, not its recipient/hybrid API.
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
- [Test snapshot v1.9 (EN)](../docs/assets/test-summary-v1.9.en.png) /
  [TR](../docs/assets/test-summary-v1.9.tr.png)
- [Benchmark](../docs/BENCHMARK.en.md)
- [Key management](../docs/KEY_MANAGEMENT.en.md)
- [GUI prototype](../docs/GUI_PROTOTYPE.en.md)
- [Security policy](../SECURITY.en.md)
- [Compatibility matrix](../docs/COMPATIBILITY.en.md)
- [v3 decision](../docs/V3_DECISION.en.md)
- [Roadmap closure](../docs/ROADMAP_NEXT.en.md)
- [v1.8 release notes](RELEASE_NOTES_v1.8.en.md)
