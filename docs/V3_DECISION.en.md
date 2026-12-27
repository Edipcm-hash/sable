# v3 decision record — Beast Boy / v1.6 Decision Release

> [Türkçe](V3_DECISION.md) | **English**

**Date:** 27 December 2026
**Release:** v1.6 Format-Frozen, Unaudited (Beast Boy — Decision Release)
**Decision:** **Wire format v3 will not be implemented in this horizon; v1/v2 stay frozen.**
**Review trigger:** independent evaluation or sufficient external user demand.

## 1. Decision summary

As of Sable v1.6, **v1 and v2 wire formats remain unchanged**. The following v3
candidates were **not implemented** in this horizon:

- Optional metadata privacy (file names, recipient identifiers)
- Key commitment and context binding
- Multi-factor recipients (passphrase + key) and enterprise approval flow
- Anti-replay/freshness and forward secrecy
- Algorithm agility / a new primitive profile
- Direct bridge to age 1.4 or OpenPGP/RFC 9980

This does not mean "these features are unnecessary". The rationale and reopening
conditions are below.

## 2. Rationale

1. **Independent testing/audit is outside this horizon.** Changes carrying a security
   claim — a new encrypted envelope, metadata privacy, key commitment — must not ship
   without independent evaluation. v1.6 has no such evaluation, so the format surface
   is not expanded.
2. **A format change is not a release on its own.** v3 requires a new specification,
   KAT vectors, dual-read for v1/v2, a migration/rollback plan, threat model and
   independent format review. Those are not complete in this horizon.
3. **User demand is not yet verified.** There is no concrete external request for
   metadata privacy or key commitment. First, the "signed delivery" and trust-store
   flows must prove value in real use.
4. **Maintenance and security take priority.** Readability of v1/v2, tests, current
   dependencies and usability are more important than trying a new envelope.
5. **Interoperability is a separate decision.** The age/OpenPGP bridge is an
   integration item independent of v3; the v1.5 INTEROP note keeps it separate, and no
   compatibility claim is made without official test vectors.

## 3. What does not change

- v1/v2 container format, v1/v2 identity format and the CLI JSON contract stay frozen.
- `doctor`, `quickstart`, `trust`, `--trusted`, `verify`, `decrypt` and `inspect`
  behave as in v1.4/v1.5.
- Release label is `Format-Frozen, Unaudited`; there is no independent audit/external test.
- Without independent testing, we do not say "audited", "production-ready" or "FIPS compliant".

## 4. Reopening conditions

v3 research is reopened if at least one of these happens:

- Funded independent evaluation/audit with a publishable scope
- Concrete metadata privacy/key commitment/anti-replay demand from at least 3 external users
- An integration or user contract that requires an age/OpenPGP bridge
- A new standards/regulatory requirement
- An unacceptable v1/v2 finding in cryptographic review (an emergency fix path is
  evaluated separately)

When reopened, the first step is a design document + threat model + KAT vectors +
migration plan; no direct code.

## 5. Next horizon

- After v1.6: **maintenance mode** — dependency/security fixes, documentation,
  usability and community feedback.
- Separate optional items: age-plugin PoC, OpenPGP/RFC 9980 bridge, KMS/HSM, GUI,
  hardware keys, independent evaluation.
- The v3 decision is recorded here; exceptions require a new decision record.

## 6. References

- [ROADMAP_NEXT.en.md](ROADMAP_NEXT.en.md) / [Türkçe](ROADMAP_NEXT.md)
- [INTEROP.en.md](INTEROP.en.md) / [Türkçe](INTEROP.md)
- [BENCHMARK.en.md](BENCHMARK.en.md) / [Türkçe](BENCHMARK.md)
- [v1.6 release notes](../release-notes/RELEASE_NOTES_v1.6.en.md) / [Türkçe](../release-notes/RELEASE_NOTES_v1.6.md)
