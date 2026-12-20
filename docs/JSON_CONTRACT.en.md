# CLI JSON contract — vB-0.8 freeze candidate

> [Türkçe](JSON_CONTRACT.md) | **English**

This document defines the success output and failure behavior of `inspect --json`,
`verify --json` and `identity --json`. In vB-0.8 this contract is a **freeze candidate**:
field names, types and meanings should not change before v1.0. Any change must be
announced in release notes and preferably introduced as a new field/version. This is
not a security claim or format validation.

## 1. General rules

- Successful output is **one JSON object** on stdout; no other text is mixed in.
- The field-name set is exact; unknown extra fields are not part of these commands'
  contract in this version.
- Hex fields are **lowercase**; `recipient_id_hex` is 32 hex characters (16 bytes),
  `fingerprint_hex` / `signer_fingerprint_hex` are 64 hex characters (32 bytes).
- On failure the exit code is non-zero, an explanation goes to stderr and **no success
  JSON is printed to stdout**.
- `inspect` reads only the header; it does not verify signatures. `verify` verifies the
  signature transcript; it does not perform AEAD/password verification.

## 2. `sable inspect <file> --json`

| Field | Type | Meaning |
|---|---|---|
| `version` | number | Container format version: 1 (unsigned) or 2 (signed) |
| `suite` | number | Currently 1 (X25519 + ML-KEM-768 / HKDF-SHA-256 / AES-256-GCM) |
| `chunk_size` | number | Chunk plaintext upper bound: 65536 |
| `file_id_hex` | string (32 hex) | File identifier |
| `recipients` | array | Each item is exactly `{ "recipient_id_hex": string(32 hex) }` |
| `signature_present` | boolean | `true` only if the header version is 2; footer is not verified |
| `signature_verified` | boolean | Always `false`; inspect does not verify signatures |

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

## 4. `sable identity <public-key> --json`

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

## 5. Compatibility and verification

- `tests/cli.rs` checks individual fields; new `tests/json_contract.rs` freezes the
  **exact key set, types, hex lengths and empty stdout on failure**.
- `scripts/test_me.py` (Test Me v2) checks the same contract independently in the
  external-evaluator smoke: 43 checks.
- Human-readable output is informational; automation should use JSON.
- This contract does not cover wire v1/v2 backward compatibility, cryptographic
  verification or security claims. Detailed format: [FORMAT.en.md](FORMAT.en.md) /
  [FORMAT.md](FORMAT.md).
