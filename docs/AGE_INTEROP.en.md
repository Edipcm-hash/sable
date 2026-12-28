# Native age v1 interoperability — classical X25519 only

> [Türkçe](AGE_INTEROP.md) | **English**

**Status:** current development build after v2.1.1 (not in the published v2.1.1
artifacts yet). Beta / Experimental. No independent audit.

Sable can read and write ordinary **age v1** files for the **classical X25519**
recipient type (`age1…` / `AGE-SECRET-KEY-1…`). The bytes are age's wire format,
not a Sable container.

```sh
# Sable encrypts an age v1 file (classical age recipient)
sable age-encrypt report.txt -r age1... -o report.txt.age

# age 1.4 decrypts it
age -d -i age-key.txt -o report.txt report.txt.age

# age 1.4 encrypts; Sable decrypts
age -r age1... -o report.txt.age report.txt
sable age-decrypt report.txt.age --age-identity age-key.txt -o report.txt
```

The classical age key can be generated with `age-keygen -pq=false -o age-key.txt`;
its recipient is printed by `age-keygen -y age-key.txt`. An age identity file may
contain comments and multiple identity lines; Sable tries each classical identity
and uses the first matching X25519 stanza.

## What is implemented

- age v1 header (`age-encryption.org/v1`), one or more `X25519` stanzas, header MAC
  (HMAC-SHA-256 with HKDF key `header`), and the payload STREAM
  (ChaCha20-Poly1305, 64 KiB chunks, 11-byte big-endian counter + final flag).
- X25519 file-key wrapping: HKDF-SHA-256 over `shared || eph_share || recipient`,
  info `age-encryption.org/v1/X25519`, ChaCha20-Poly1305 with zero nonce.
- Payload key: HKDF-SHA-256(`file_key`, salt = payload nonce, info `payload`).
- Canonical unpadded Base64, Bech32 rejection of wrong HRPs, bounded header/line
  parsing, header MAC verified before any payload plaintext is written, constant-time
  MAC verification, all-zero shared-secret rejection.
- The Sable CLI writes output via a temporary file in the output directory and
  removes it on failure; decrypted plaintext is not released on authentication error.

## Verified against age 1.4.0

Using the cached `age 1.4.0` binary and a classical key from `age-keygen -pq=false`:

| Direction | Sizes (bytes) | Result |
|---|---|---|
| Sable `age-encrypt` → `age -d` | 0, 1, 65535, 65536, 65537, 131077 | all matched |
| `age -r` → Sable `age-decrypt` | 0, 1, 65535, 65536, 65537, 131077 | all matched |
| Two recipients, both directions, both identities | 131077 | both identities matched |
| `age1pq1` recipient / `AGE-SECRET-KEY-PQ-` identity | — | rejected explicitly |

The unit/CLI tests in the repo also cover boundary sizes, tamper rejection, wrong
identity, and explicit PQ rejection. The real-age cross-check above was run locally
against the cached age binary; it is not part of CI.

## Not supported (explicitly)

- **age post-quantum recipients (`age1pq1…`, `mlkem768x25519`)** and
  `AGE-SECRET-KEY-PQ-…` identities. age 1.4 generates these by default; use
  `age-keygen -pq=false` for classical keys. Sable does not silently fall back.
- **Sable hybrid PQ encryption or Sable sender signatures.** age files contain no
  Sable signature; `age-encrypt` is classical X25519 + ChaCha20-Poly1305 and gives no
  post-quantum recipient confidentiality. There is no `--sign` in this path.
- **scrypt/passphrase recipients**, SSH recipients, plugins, and ASCII armor.
- **OpenPGP / RFC 9980** — still no bridge or compatibility. This is age v1 only.
- No metadata privacy, forward secrecy or anti-replay beyond what age v1 itself
  provides; no audit or production claim.

The existing Python helper [`scripts/interop_age.py`](../scripts/interop_age.py) and
its temporary-file conversion remain available for passphrase/scrypt age files and
for age1pq1 recipients via the age CLI; it is not native format compatibility.
See [INTEROP](INTEROP.en.md), [THREAT_MODEL](THREAT_MODEL.en.md) and
[STATUS](STATUS.en.md).
