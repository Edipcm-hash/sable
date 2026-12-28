# Compatibility matrix — v2.1 Beta / Experimental (Bumblebee — SSH Classical Recipient Release)

> [Türkçe](COMPATIBILITY.md) | **English**

This document summarises the **current format and CLI compatibility contract** for
v2.1 Beta / Experimental (Bumblebee — SSH Classical Recipient Release). The
Format-Frozen label is retired; while Beta / Experimental is active the format and CLI
JSON may change with external feedback. The v1/v2 containers remain readable here,
and no wire change was made in v2.1 except the explicit classical-only suite 2.
v1.2 changes none of the wire formats or identity formats listed here. `decrypt --json`
is added in v1.2 as a new, separate field set; the only deliberate JSON contract
change in v1.2 is the **value** of `inspect --json`'s `signature_verified`, which now
reports `null` (not checked) instead of `false` — the field set itself is unchanged
(see [JSON_CONTRACT.en.md](JSON_CONTRACT.en.md)).
It is not a security or production-suitability claim.

## 1. Formats and read/write support

| Item | Version | Read | Write | Notes |
|---|---|---|---|---|
| Container `.sdr` | 1 (unsigned) | `decrypt`, `inspect` | `encrypt` (unsigned) | `verify` rejects v1 (no signature) |
| Container `.sdr` | 2 (signed) | `decrypt`, `inspect`, `verify` | `encrypt --sign` | ed25519 + ML-DSA-65 signature footer required |
| Secret identity `.sdrk` | 1 | `decrypt`, `encrypt --sign` **no** | — (legacy file) | v1 identity has no signing key; create a new identity to upgrade |
| Secret identity `.sdrk` | 2 | `decrypt`, `encrypt --sign` | `keygen` | current default production |
| Recipient public key `.sdrpub` | text `sable-pub-v1:` | `encrypt --to`, `identity` | `.sdrpub` | 1216-byte raw + hex text |
| Signer public key `.sigpub` | text `sable-sign-pub-v1:` | `verify --from`, `identity` | `.sigpub` | 1984-byte raw + hex text |

- v1 containers are unsigned; `--from` requires a v2 signature. A missing or corrupt
  v2 footer is rejected.
- `keygen` always creates a v2 identity. v1 identities remain readable; `encrypt --sign`
  is not possible with a v1 identity.
- Supported chunk size is 65536 bytes and suite is 1; `inspect` reports this as
  `chunk_size=65536`, `suite=1`. Other version/suite values are rejected.

## 2. CLI behavior and JSON contract

- The `inspect --json`, `verify --json` and `identity --json` field sets/types are
  frozen in [JSON_CONTRACT.en.md](JSON_CONTRACT.en.md) / [Türkçe](JSON_CONTRACT.md);
  `decrypt --json` was added in v1.2 as a new, separate field set.
- Successful machine output is a single JSON object on stdout; on error the exit code
  is non-zero, explanation goes to stderr and stdout is empty.
- `inspect` reads only the header and does not verify signatures (`signature_verified`
  is `null`, not checked); `verify` verifies only the signature transcript; `decrypt`
  performs password/key and AEAD verification.
- Human-readable output is not an automation contract; automation must use JSON.
- Existing output is refused without `--force`; if `--force` fails, the previous output
  is restored on a best-effort basis.

## 3. Rust library and versioning

- Cargo version: `2.2.0`; visible name `v2.1 Beta / Experimental (Bumblebee — SSH Classical Recipient Release)`.
- v1.0 froze the existing format/CLI JSON contract; v1.1–v1.9 kept it frozen and the
  v1/v2 containers remain readable in v2.0. v2.0 retires **Format-Frozen** and adopts
  **Beta / Experimental**: backward compatibility of the wire format and JSON is no
  longer guaranteed while that label is active. Current containers may still change
  with external feedback.
  v1.2 changed only the inspect `signature_verified` value semantics (`false` →
  `null`). v1.3–v1.6 added CLI commands (`doctor`, `quickstart`, `trust`, `--trusted`)
  without changing wire formats. v1.8 updated crypto/RNG dependencies; v1.9 added
  verification helpers, a GUI prototype and the Windows reproducibility fix. v2.0
  adds ASCII armor, distribution/install tooling and a new label; wire v1/v2 and the
  existing JSON field sets are unchanged. Before 1.0 no backward-compatibility
  guarantee existed.
- v0.1–v0.9 alpha formats and vB-0.1–vB-0.9 beta behavior remain historical in this
  matrix; old release tags are not modified.
- Removal/renaming should be announced in a new version, preferably with a transition
  period and a read path that preserves previous behavior. No silent breaks.

## 4. Out of scope

- Cryptographic primitive/parameter security, constant-time behavior and side-channel
  evaluation are outside this matrix.
- There is no independent audit, official ACVP/FIPS certification or SLSA provenance.
  v1.2 release artifacts were SSH-signed (`release-keys/sable-release.pub`). The
  current v2.0 release assets ship checksums, SBOM and manifest but no signature
  bundle. This is not code signing or SLSA.
- This document is not a warranty or legal commitment; see
  [ROADMAP_v1.0_STABLE_UNTESTED.en.md](ROADMAP_v1.0_STABLE_UNTESTED.en.md) and
  [THREAT_MODEL.en.md](THREAT_MODEL.en.md).
