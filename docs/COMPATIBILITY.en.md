# Compatibility matrix — v1.1 Stable Untested (Blossom) (frozen)

> [Türkçe](COMPATIBILITY.md) | **English**

This document summarises the **frozen format and CLI compatibility contract** for
v1.1 Stable Untested (Blossom). "Frozen" is a release-discipline target: 1.x fixes must
preserve formats and CLI JSON, and any change to them requires a new major version.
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

- `inspect --json`, `verify --json` and `identity --json` field sets/types are freeze
  candidates in [JSON_CONTRACT.en.md](JSON_CONTRACT.en.md) / [Türkçe](JSON_CONTRACT.md).
- Successful machine output is a single JSON object on stdout; on error the exit code
  is non-zero, explanation goes to stderr and stdout is empty.
- `inspect` reads only the header and does not verify signatures (`signature_verified`
  is always `false`); `verify` verifies only the signature transcript; `decrypt`
  performs password/key and AEAD verification.
- Human-readable output is not an automation contract; automation must use JSON.
- Existing output is refused without `--force`; if `--force` fails, the previous output
  is restored on a best-effort basis.

## 3. Rust library and versioning

- Cargo version: `1.1.0`; visible name `v1.1 Stable Untested (Blossom)`.
- v1.0 froze the existing format/CLI JSON contract and v1.1 keeps it frozen. Before 1.0 no
  backward-compatibility guarantee existed; changes to frozen formats/CLI require a new major version.
- v0.1–v0.9 alpha formats and vB-0.1–vB-0.9 beta behavior remain historical in this
  matrix; old release tags are not modified.
- Removal/renaming should be announced in a new version, preferably with a transition
  period and a read path that preserves previous behavior. No silent breaks.

## 4. Out of scope

- Cryptographic primitive/parameter security, constant-time behavior and side-channel
  evaluation are outside this matrix.
- There is no independent audit, official ACVP/FIPS certification, signed release or
  SLSA provenance.
- This document is not a warranty or legal commitment; see
  [ROADMAP_v1.0_STABLE_UNTESTED.en.md](ROADMAP_v1.0_STABLE_UNTESTED.en.md) and
  [THREAT_MODEL.en.md](THREAT_MODEL.en.md).
