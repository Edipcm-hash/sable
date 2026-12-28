# Sable v1.6 Format-Frozen, Unaudited (Beast Boy — Decision Release) — release notes

> [Türkçe](RELEASE_NOTES_v1.6.md) | **English**

**Date:** 27 December 2026
**Tag:** `v1.6.0`
**Cargo version:** `1.6.0`
**Status:** **Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**

**Decision release.** The close of the 24-week roadmap without independent testing: v1.6
records the v3 decision, refreshes the visuals and announces the move to maintenance mode.
Wire format, v1/v2 containers, identity format and the CLI JSON contract are unchanged.

## 0. Release name

- Nickname: **Beast Boy** (Teen Titans) — **Decision Release**.
- Fan-chosen; no affiliation with or endorsement by DC Comics or Warner Bros. Discovery
  is implied.
- Previous names: v1.5 **Cyborg**, v1.4 **Starfire**, v1.3 **Raven**, v1.2 **Buttercup**, v1.1 **Blossom**.

## 1. Decision: v3 is not implemented in this period

Full decision record: [docs/V3_DECISION.en.md](../docs/V3_DECISION.en.md) /
[Türkçe](../docs/V3_DECISION.md).

- **Decision:** v3 features (metadata privacy, key commitment, multi-factor recipients,
  anti-replay/freshness, algorithm agility, age/OpenPGP bridge) are **not implemented**
  in this period.
- **Rationale:** independent testing/audit is out of scope; a new envelope requires a
  spec + KAT + migration/rollback plan + independent format review; concrete external
  demand is not yet demonstrated; v1/v2 maintenance and security have higher priority;
  interop is a separate integration decision.
- **Reopen if:** funded independent evaluation, concrete demand from at least 3 external
  users, a mandatory integration contract, a new standard/regulation, or an unacceptable
  v1/v2 finding. First step on reopen: design + threat model + KAT + migration plan.
- **Next horizon:** maintenance mode (dependency/security fixes, docs, community).

## 2. Visuals refreshed for v1.6

- [test-summary-v1.6.en.png](../docs/assets/test-summary-v1.6.en.png) /
  [test-summary-v1.6.tr.png](../docs/assets/test-summary-v1.6.tr.png)
  - **67 Windows / 69 Unix** Rust tests, **86 Test Me** checks, **115 ACVP**, **19/19 Lab**
  - **140 components / 141 nodes SBOM**, **1,550,336 B** binary, 7 fuzz targets, 7 SMT
  - **Beast Boy — Decision Release** identity
- [fuzz-targets-v1.6.en.png](../docs/assets/fuzz-targets-v1.6.en.png) /
  [fuzz-targets-v1.6.tr.png](../docs/assets/fuzz-targets-v1.6.tr.png)
  - 7 targets: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations`,
    `valid_structural`
- [sable-container-v2.en.png](../docs/assets/sable-container-v2.en.png) /
  [sable-container-v2.tr.png](../docs/assets/sable-container-v2.tr.png)
  - v1.6 / Beast Boy / 27 December 2026 badge and footer
- README (EN/TR) "Test snapshot" sections now point to v1.6 visuals.

## 3. What was delivered in this period?

| Release | Name | Contribution |
|---|---|---|
| v1.3 | Raven | `sable doctor`, `sable quickstart`, Test Me v4 (70), delivery tests |
| v1.4 | Starfire | Local trust store (`sable trust`), `--trusted` verify/decrypt, Test Me v5 (86), trust tests |
| v1.5 | Cyborg | [INTEROP](../docs/INTEROP.en.md) decision note, [BENCHMARK](../docs/BENCHMARK.en.md) baseline, Test Me v6 |
| v1.6 | Beast Boy | v3 decision record, visual refresh, `CREDITS`, closure |

- **67 tests Windows / 69 Unix**, **Test Me v7: 86 checks**, 115 ACVP, 7 SMT, 7 fuzz targets.
- SBOM root `sable@1.6.0`, 140 components / 141 nodes.
- Reproducible binary (this environment): `01d2f1709fd86a25640de791e8fd0b812d29397d05ae484877b45ef0a09142c3`
  — **1,550,336 B**.

## 4. Not delivered

- age 1.4 / RFC 9980 bridge: **none** (v1.5 decision note; deferred).
- KMS/HSM, hardware keys, GUI prototype, parallel streaming, 10 GiB tests: **none**.
- Comparative benchmark (age/jfcrypt/fcrypt/pqfe/pqcrypt): **none**; only the in-memory
  `transform_bench` baseline exists.
- Metadata privacy, key commitment, multi-factor recipients, forward secrecy: **none**
  (v3 decision).
- Independent audit/external testing/certification/code signing/SLSA: **none**.

## 5. Credits / acknowledgements

[CREDITS.en.md](../CREDITS.en.md) / [Türkçe](../CREDITS.md):

- v1.0 is retroactively named **Robin** for naming consistency (27 Dec 2026; original tag/artifacts unchanged).
- **Team Lead:** Edipcm ([GitHub: Edipcm-hash](https://github.com/Edipcm-hash))
- **Community support and feedback:** Xander1, GLoi, OneOneCat, SinaiT, Valar1, NeoCode, Andar, IstariDAT
- **Additional community support and feedback:** DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard, DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid, B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon, Vo1dWalker
- The 21 English names are kept separate as release-name muses; they are not project
  developers and carry no claim of real contribution. The real contributor list is
  limited to commit history and GitHub contributions.

## 6. Verification summary

| Check | Result |
|---|---|
| Sable Rust tests | **67 Windows / 69 Unix** (unchanged) |
| Test Me v7 | **86 checks** PASS |
| ACVP | **115 cases** |
| Formal | 7 SMT obligations (model-level) |
| Fuzz | 7 targets; multi-OS workflow; no new change |
| SBOM | CycloneDX 1.5, root `sable@1.6.0`, **140 components / 141 nodes** |
| Reproducible binary (this environment) | `01d2f1709fd86a25640de791e8fd0b812d29397d05ae484877b45ef0a09142c3` — **1,550,336 B** |
| Visuals | test summary, fuzz map, container — v1.6 TR/EN updated |
| Independent audit/external testing | **Not performed (out of scope)** |

## 7. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [docs/V3_DECISION.en.md](../docs/V3_DECISION.en.md) / [Türkçe](../docs/V3_DECISION.md)
- [docs/INTEROP.en.md](../docs/INTEROP.en.md) / [Türkçe](../docs/INTEROP.md)
- [docs/BENCHMARK.en.md](../docs/BENCHMARK.en.md) / [Türkçe](../docs/BENCHMARK.md)
- [docs/ROADMAP_NEXT.en.md](../docs/ROADMAP_NEXT.en.md) / [Türkçe](../docs/ROADMAP_NEXT.md)
- [CREDITS.en.md](../CREDITS.en.md) / [Türkçe](../CREDITS.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Türkçe](../CHANGELOG.md#turkce)
- [v1.5 release notes](RELEASE_NOTES_v1.5.en.md) / [Türkçe](RELEASE_NOTES_v1.5.md)

**This software is provided as-is under the terms of MIT OR Apache-2.0.**
