# v1.0 Stable Untested — Release Roadmap

> [Türkçe](ROADMAP_v1.0_STABLE_UNTESTED.md) | **English**

**Planned name:** `Sable v1.0 Stable Untested`
**Prerequisite:** `vB-0.9 Beta` must be complete and released.
**Status:** v1.0 Stable Untested release candidate; entry-gate evidence is recorded in `docs/V1_RELEASE_CHECKLIST.en.md`, and release-day steps are in section 5 of that document. This is not a security approval.

> **Honesty framework:** The name of this release is deliberately ambitious. **Stable**
> means the goal of freezing formats, APIs and release discipline; **Untested** means
> the release has not undergone an external independent security audit or
> comprehensive external evaluation. "Stable" does not mean safe or production-ready.
> If there is no independent external report, the label **always remains Untested** and
> production use is not recommended.

## 1. Path from the beta train to v1.0

Character names are chosen at each beta release as a new, real/popular Cartoon Network
character; the themes below are target scope, not a calendar.

| Release | Main focus | Exit evidence |
|---|---|---|
| **vB-0.4 Beta (Benson)** | Gather release notes in `release-notes/`; **Test Me** roadmap and external-evaluator smoke script; this v1.0 roadmap; Lab scheduled-decrypt regression test | Test Me script passes; zero broken relative links; independent verification |
| **vB-0.5 Beta** | Robustness and fuzz depth: longer fuzz runs, malformed-input/error-contract regressions, case minimisation and corpus | Fuzz smoke green; new regressions in tests; known findings closed |
| **vB-0.6 Beta** | Supply chain and release: SBOM validation, `cargo deny`, reproducible builds, release artifacts/checksums; evaluate build provenance if feasible | Two builds identical; artifact/checksum comparison documented |
| **vB-0.7 Beta** | Side channels and memory: expand DudeCT probes, document uncertainty of measurements, review short-lived locked-memory scope | Measurement report; "not proof" limit explicit |
| **vB-0.8 Beta** | API/format freeze candidate: CLI JSON contract tests, backward-compatibility matrix, Test Me v2, documentation freeze; call for external feedback | Freeze-candidate tests green; open compatibility risks listed |
| **vB-0.9 Beta** | Final beta / release candidate: no new features, fixes and hardening only; all regressions; freeze known limits and final release notes | All CI jobs green; Test Me passes again; release checklist complete |

At every beta exit: bilingual docs, SBOM, independent verification report, and
simultaneous tags/releases for both repositories (Sable + Sable Lab) are mandatory.

## 2. v1.0 entry gate

If any of the following is missing, the release is **not published** or its label is
re-evaluated:

- All beta exit criteria through vB-0.9 are complete; no new features are added.
- Windows and Unix test suites are green; ACVP vectors pass; deterministic KATs
      and the Test Me smoke pass.
- Compatibility matrix for wire v1/v2, identity v1/v2 and CLI/JSON contracts is
      written; after the freeze, changes only in a new version.
- No known critical/high-severity open issues in the project's own tests; remaining
      known issues are listed by severity in the release notes. (This is not an
      independent audit.)
- Independent verification report and the "not externally audited" warning are in
      the release notes.
- SBOM current and schema-validated; `cargo deny` passes; lockfiles current.
- Controlled reproducible-build check passes; SHA-256 values and provenance of
      produced artifacts are documented.
- All release notes orderly under `release-notes/`; Test Me, ROADMAP, THREAT_MODEL,
      SECURITY and README current; zero broken relative links.
- Test Me v2 published; invitation and feedback channels for external testers open.
- Release title is `Sable v1.0 Stable Untested`; body explicitly states "not
      externally tested; do not use in production".

## 3. Release-day checklist

1. **Freeze:** only release notes/docs and final fixes on `main`; no new features. The
   commit/tag signing method is documented that day; if there is no signed release,
   say so explicitly.
2. **Artifacts:** release builds for supported platforms; binary SHA-256; SBOM; source
   archive. Note platform/compiler versions and the reproducibility environment.
3. **Final validation:** `cargo test --all-targets`, `cargo test --doc`, clippy
   `-D warnings`, fmt, `cargo deny check`, SBOM drift, Linux-target `cargo check`,
   `scripts/check_reproducible.py --offline`, Test Me smoke.
4. **Documentation:** v1.0 release note (`release-notes/RELEASE_NOTES_v1.0.md` and
   `.en.md`), `CHANGELOG`, `ROADMAP`, `SECURITY`, `THREAT_MODEL`, `TEST_ME` and README
   updates; `release-notes/README` index.
5. **Publish:** visible name `Sable v1.0 Stable Untested`; tag `v1.0.0`; release note
   states "no independent audit / no external testing"; Test Me invitation; known
   limits. A normal (non-prerelease) GitHub release channel may be used, but this is
   not a security endorsement and the title keeps **Untested**.
6. **After release:** record independent evaluation/audit results in this roadmap and
   later release notes; if a new finding appears, evaluate withdrawing/yanking the
   release.

## 4. Risk register and stop conditions

- **No external testing:** the "Stable" label may remain, but "Untested" cannot be
  removed and the "do not use in production" warning is mandatory. Without an
  independent external audit, no "audited", "safe" or "production-ready" claim may be
  written.
- **Open critical/high finding:** do not release; document the finding and impact,
  verify the fix in the next beta/candidate.
- **Format/API freeze broken:** do not use the v1.0 tag; require a new major-version
  plan and a backward-compatibility/migration document.
- **Reproducibility or SBOM drift:** hold the release until evidence is updated; state
  it is a controlled-environment check, not a cross-environment guarantee.
- **Time pressure:** there is no calendar commitment; release dates are not pulled
  forward to manufacture a security claim.

## 5. After v1.0

- v1.0 is a **starting point** for independent evaluation, not the evaluation itself.
- [Test Me](TEST_ME.en.md) level L7: external testers, other platforms, longer fuzzing
  and expert review; findings go into release notes and later versions.
- Backward compatibility and release discipline for 1.0.x fixes; no security
  certification or production-suitability **claim** is made.
- Any next major step (e.g. independent audit, signed release, KMS/HSM) is announced
  only when evidence, scope and documentation are complete.

**This roadmap is a statement of intent; it is not a security, schedule or suitability
guarantee.**
