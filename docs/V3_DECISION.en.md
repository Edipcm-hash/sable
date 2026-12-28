# v3 decision

> [Türkçe](V3_DECISION.md) | **English**

**Date:** 27 December 2026
**Release:** v2.0 (Terra — Distribution & ASCII Armor Release)
**Decision:** Wire format v3 will not be implemented now. v1/v2 remain the current wire versions.
**Review:** when independent evaluation or sufficient external demand exists.

**Current status:** this decision record was written for v2.0; no v3 work had started
as of v2.6.0.

Sable v2.0 leaves the v1 and v2 wire formats unchanged. These v3 candidates were not
implemented: metadata privacy (file names, recipient identifiers), key commitment,
multi-factor recipients, anti-replay/freshness, forward secrecy, algorithm agility and
a direct bridge to age 1.4 or OpenPGP/RFC 9980.

## Why not now

Independent testing/audit was outside this period. A new encrypted envelope, metadata
privacy or key commitment carries a security claim and should not ship without
independent evaluation. A v3 format is also not a single release: it needs a new
specification, KAT vectors, dual-read for v1/v2, a migration and rollback plan, a
threat model and format review. None of that was completed.

There was no concrete external request for metadata privacy or key commitment either.
The priorities were readability of v1/v2, tests, current dependencies, and proving the
signed-delivery flow in real use. The age/OpenPGP bridge is an integration item
separate from v3; the v1.5 [INTEROP](INTEROP.en.md) note keeps it separate.

## What stays the same

v1/v2 container and identity formats, the CLI JSON contract, `doctor`, `quickstart`,
`trust`, `--trusted`, `verify`, `decrypt` and `inspect` behave as before. The release
label is `Beta / Experimental`; there is no independent audit or external test.
We do not say "audited", "production-ready" or "FIPS compliant".

## When would it reopen?

- Funded independent evaluation with a publishable scope
- Concrete metadata privacy, key commitment or anti-replay demand from at least three
  external users
- An integration contract that requires an age/OpenPGP bridge
- A new standards or regulatory requirement
- An unacceptable cryptographic finding in v1/v2 (emergency fixes handled separately)

If reopened, the first step is a design document, threat model, KAT vectors and
migration plan. No code first.

## Afterwards

v1.6 moved the project to maintenance mode; v1.7 was the first maintenance release,
v1.8 the dependency migration and v2.0 the verification/prototype release. Priorities
stay dependency and security fixes,
documentation, bug reports. An age-plugin, OpenPGP/RFC 9980 bridge, KMS/HSM, GUI,
hardware key or independent evaluation would be separate work. An exception to this
decision needs a new decision record.

Sources: [ROADMAP_NEXT](ROADMAP_NEXT.en.md), [INTEROP](INTEROP.en.md),
[BENCHMARK](BENCHMARK.en.md), [v2.0 release notes](../release-notes/RELEASE_NOTES_v2.0.en.md).
