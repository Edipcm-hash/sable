# CLI JSON contract — v2.3.0 Beta / Experimental (Blue Beetle — Key Management & Interoperability Release)

> [Türkçe](JSON_CONTRACT.md) | **English**

This document defines the success output and failure behavior of `inspect --json`,
`verify --json`, `identity --json` and `decrypt --json`. The `inspect`/`verify`/
`identity` field sets were introduced in v1.0 and have remained unchanged through
v2.3.0; `decrypt --json` was added in v1.2 as a new, separate field set. Field names,
types and meanings are stable in the current release; while Beta / Experimental,
compatibility is not guaranteed, and any change requires a release note (and a new
major version if breaking). This is not
a security claim or format validation. The only deliberate change in v1.2 is the
value of `signature_verified` in `inspect --json`: it is now `null` instead of
`false` (see §2); the field set itself is unchanged.

## 1. General rules

- Successful output is **one JSON object** on stdout; no other text is mixed in.
- The field-name set is exact; unknown extra fields are not part of these commands'
  contract in this version.
- Hex fields are **lowercase**; `recipient_id_hex` is 32 hex characters (16 bytes),
  `fingerprint_hex` / `signer_fingerprint_hex` are 64 hex characters (32 bytes).
- On failure the exit code is non-zero, an explanation goes to stderr and **no success
  JSON is printed to stdout**.
- `inspect` reads only the header; it does not verify signatures. `verify` verifies the
  signature transcript; it does not perform AEAD/password verification. `decrypt`
  performs full AEAD/password (and, for v2, signature) verification and prints JSON
  only after the whole operation succeeds.

## 2. `sable inspect <file> --json`

| Field | Type | Meaning |
|---|---|---|
| `version` | number | Container format version: 1 (unsigned) or 2 (signed) |
| `suite` | number | Currently 1 (X25519 + ML-KEM-768 / HKDF-SHA-256 / AES-256-GCM) |
| `chunk_size` | number | Chunk plaintext upper bound: 65536 |
| `file_id_hex` | string (32 hex) | File identifier |
| `recipients` | array | Each item is exactly `{ "recipient_id_hex": string(32 hex) }` |
| `signature_present` | boolean | `true` only if the header version is 2; footer is not verified |
| `signature_verified` | null | Always `null` ("not checked"); inspect does not verify signatures |

`null` means "not checked": inspect never verifies the signature, so it must not be
mistaken for a failed verification. A boolean `true` only appears in `verify --json` /
`decrypt --json` success output. In v1.0/v1.1 this field was `false`; v1.2 changed the
value to `null` while keeping the field set unchanged.

## 3. `sable verify <file> [--from <sigpub>] --json`

Produced only on success (a v2 signature verified).

| Field | Type | Meaning |
|---|---|---|
| `format_version` | number | Verified format version: 2 |
| `signature_verified` | boolean | `true` on success |
| `signer_fingerprint_hex` | string (64 hex) | SHA-256 fingerprint of the signer public key |
| `signer_pinned` | boolean | `true` if the expected key was supplied with `--from` |

v1 (unsigned), corrupt/truncated/trailing-data containers and a wrong `--from` produce
a non-zero exit code and stderr; stdout is empty.

## 4. `sable decrypt <file> --key <identity> [--from <sigpub>] --json`

Added in v1.2. Produced only on success (the container decrypted and, for v2, the
signature verified).

| Field | Type | Meaning |
|---|---|---|
| `format_version` | number | Format version of the decrypted container: 1 (unsigned) or 2 (signed) |
| `signature_verified` | boolean | `true` for a verified v2 signature; always `false` when `format_version` is 1 |
| `signer_fingerprint_hex` | string (64 hex) or null | SHA-256 fingerprint of the signer public key; `null` when `format_version` is 1 |
| `signer_pinned` | boolean | `true` if the expected key was supplied with `--from`; otherwise `false` |

- For v1 (unsigned) containers `signature_verified` is `false`,
  `signer_fingerprint_hex` is `null` and `signer_pinned` is `false`.
- `--require-signature` rejects unsigned v1 containers before any decryption.
- On failure (wrong key/password, corrupt container, AEAD or signature failure, wrong
  `--from`) the exit code is non-zero, the explanation goes to stderr and stdout is
  empty. Plaintext is still written to the output file only on success.

## 5. `sable identity <public-key> --json`

There are two shapes depending on the key file type.

Recipient key:

| Field | Type | Meaning |
|---|---|---|
| `kind` | string | `"recipient"` |
| `recipient_id_hex` | string (32 hex) | Recipient identifier |
| `fingerprint_hex` | string (64 hex) | Public-key fingerprint |
| `size_bytes` | number | 1216 |

Signer public key:

| Field | Type | Meaning |
|---|---|---|
| `kind` | string | `"signer"` |
| `fingerprint_hex` | string (64 hex) | Signer public-key fingerprint |
| `size_bytes` | number | 1984 |

The signer JSON has **no** `recipient_id_hex`.

## 6. Compatibility and verification

- `tests/cli.rs` checks individual fields; `tests/json_contract.rs` freezes the
  **exact key set, types, hex lengths and empty stdout on failure** (extended in v1.2
  with the `decrypt --json` field set; since v1.2 the inspect `signature_verified`
  type is asserted as JSON `null`).
- `scripts/test_me.py` (Test Me v11) checks the same contract independently in the
  external-evaluator smoke: 86 checks.
- Human-readable output is informational; automation should use JSON.
- This contract does not cover wire v1/v2 backward compatibility, cryptographic
  verification or security claims. Detailed format: [FORMAT.en.md](FORMAT.en.md) /
  [FORMAT.md](FORMAT.md).
