# Native age v1 interoperability — X25519, scrypt, ssh-ed25519 and ASCII armor

> [Türkçe](AGE_INTEROP.md) | **English**

**Status:** classical X25519 interop shipped in **v2.2.0** (Nightwing). Native
**scrypt**, **ssh-ed25519** and strict **ASCII armor** support and the stricter
header parser are in the current development build after v2.2.0 (not in the
published v2.2.0 artifacts). Beta / Experimental. No independent audit.

Sable can read and write ordinary **age v1** files for three recipient types:
classical X25519 (`age1…` / `AGE-SECRET-KEY-1…`), scrypt passphrases, and the
legacy OpenSSH `ssh-ed25519` recipient. The bytes are age's wire format, not a
Sable container. All three are **classical** recipient types; none is post-quantum.
Files can be binary or ASCII-armored (strict `AGE ENCRYPTED FILE` PEM).

```sh
# 1) X25519
sable age-encrypt report.txt -r age1... -o report.txt.age
age -d -i age-key.txt -o report.txt report.txt.age
age -r age1... -o report.txt.age report.txt
sable age-decrypt report.txt.age --age-identity age-key.txt -o report.txt

# 2) scrypt passphrase (no recipient; --work-factor is optional, default 18)
sable age-encrypt report.txt --passphrase-file pass.txt -o report.txt.age
# or interactively: sable age-encrypt report.txt --passphrase -o report.txt.age
age -p -o report.txt.age report.txt
sable age-decrypt report.txt.age --passphrase-file pass.txt -o report.txt
# or interactively: sable age-decrypt report.txt.age --passphrase -o report.txt

# 3) OpenSSH ssh-ed25519 (unencrypted private key for this bridge)
sable age-encrypt report.txt --ssh-key ~/.ssh/id_ed25519.pub -o report.txt.age
age -d -i ~/.ssh/id_ed25519 -o report.txt report.txt.age
age -R ~/.ssh/id_ed25519.pub -o report.txt.age report.txt
sable age-decrypt report.txt.age --age-identity ~/.ssh/id_ed25519 -o report.txt

# 4) ASCII-armored output; decryption auto-detects armored or binary input
sable age-encrypt report.txt -r age1... --armor -o report.txt.age
age -a -r age1... -o report.txt.age report.txt
sable age-decrypt report.txt.age --age-identity age-key.txt -o report.txt
```

X25519 and `ssh-ed25519` recipients may be mixed in one file; `--age-identity` may
be repeated, and `sable age-decrypt` tries every supplied identity. An scrypt file
must have an scrypt stanza as its only stanza (age's rule), so it cannot be mixed
with other recipients. A classical age key can be generated with
`age-keygen -pq=false -o age-key.txt`; its recipient is printed by
`age-keygen -y age-key.txt`.

## What is implemented

- age v1 header (`age-encryption.org/v1`), generic stanza parsing with canonical
  unpadded Base64, 64-column body lines, exact VCHAR arguments, and case-sensitive
  recipient types. Unknown stanza types (for example GREASE or future recipients) are
  parsed, included in the header MAC, and skipped. The work-factor, argument-count,
  salt/share length and body-length rules for the supported types are enforced while
  parsing, so malformed headers fail before any payload is touched.
- **X25519:** HKDF-SHA-256 over `shared`, salt `eph_share || recipient`, info
  `age-encryption.org/v1/X25519`; ChaCha20-Poly1305 wrap with zero nonce. An
  all-zero shared secret aborts decryption, as the specification requires.
- **scrypt:** 16-byte random salt per file, `scrypt(N = 2^work, r = 8, p = 1,
  dkLen = 32, S = "age-encryption.org/v1/scrypt" || salt, P = passphrase)`, then
  ChaCha20-Poly1305 key wrap with zero nonce. The work factor is a canonical decimal
  (`^[1-9][0-9]*$`). Encryption defaults to **18** and accepts 10–22
  (`--work-factor`); decryption rejects work factors above **22**, matching age's
  default limit. A work factor of 23 is rejected immediately rather than computed.
- **ssh-ed25519:** the 4-byte tag is `SHA-256(SSH public-key wire blob)[:4]` in
  Base64; the Ed25519 public key is converted to its Montgomery X25519 public key.
  The shared secret is `X25519(tweak, X25519(ephemeral, recipient))` where
  `tweak = HKDF-SHA-256(ikm = empty, salt = SSH wire blob, info =
  "age-encryption.org/v1/ssh-ed25519")`; the wrap key uses the same label with salt
  `eph_share || recipient_x25519`. The identity is the 32-byte Ed25519 seed from an
  **unencrypted** OpenSSH private key, converted exactly as the reference `agessh`
  package does.
- Header MAC (HMAC-SHA-256 with HKDF key `header`) is verified before any payload
  plaintext is written. Payload STREAM: ChaCha20-Poly1305, 64 KiB chunks, 11-byte
  big-endian counter + final flag; trailing data and empty non-initial final chunks
  are rejected.
- **ASCII armor:** strict PEM with the exact `AGE ENCRYPTED FILE` markers, canonical
  padded standard Base64, 64-column lines (the final line may be shorter or exactly
  64 columns), LF or CRLF line endings, and whitespace allowed only before/after the
  block. `sable age-decrypt` auto-detects armored input. Headers, PGP checksum lines,
  blank lines inside the block, raw CR characters, over-long or early-short lines,
  non-canonical/missing padding, and garbage before/after the block are rejected.
  `--armor` on `age-encrypt` writes armored output.
- The CLI writes output via a temporary file in the output directory and removes it
  on failure; failed decryption leaves no output file.

## Verified

Using the cached **age 1.4.0** binary locally (not part of blocking CI):

| Direction | Sizes / vectors | Result |
|---|---|---|
| Sable `age-encrypt` → `age -d` (X25519) | 0, 1, 65535, 65536, 65537, 131077 bytes | all matched |
| `age -r` → Sable `age-decrypt` (X25519) | same six sizes | all matched |
| X25519 two recipients, both directions, both identities | 131077 bytes | both matched |
| Sable `age-encrypt --ssh-key` → `age -d -i` | same six sizes | all matched |
| `age -R` → Sable `age-decrypt --age-identity` | same six sizes | all matched |
| Mixed X25519 + ssh-ed25519, both directions | 3,000 bytes; either identity | all matched |
| ASCII-armored age files, both directions (`age -a` ↔ `sable ... --armor`) | 16 bytes | matched |
| scrypt: testkit `scrypt` vector (age-produced, work factor 10, passphrase `password`) | payload SHA-256 | matched `013f5440…2fd2ab` |
| C2SP/CCTV age testkit, supported scope | X25519 + scrypt + ASCII armor + header/stream vectors | **128 passed, 0 failed** (19 skipped: hybrid PQ) |

The script [`scripts/check_age_testkit.py`](../scripts/check_age_testkit.py)
reproduces the testkit run. It downloads the C2SP/CCTV vectors at a pinned commit on
first use and runs in CI's main test job. The real-age cross-checks above were run
locally; the repo's unit/CLI tests cover boundary sizes, tamper rejection, wrong
identity/passphrase, case-sensitive stanza names, and mixed recipients.

## Not supported (explicitly)

- **age post-quantum recipients (`age1pq1…`, `mlkem768x25519`)** and
  `AGE-SECRET-KEY-PQ-…` identities. age 1.4 generates these by default; use
  `age-keygen -pq=false` for classical keys. Sable does not silently fall back.
  The PQ recipients provided by some age 1.4 hardware/plugin paths are also out of
  scope.
- **`ssh-rsa` recipients, ECDSA SSH keys, and passphrase-protected OpenSSH private
  keys** in the age bridge. (Sable's own SSH recipient mode supports passphrase-
  protected SSH keys; that is a different, Sable-container path.)
- **Plugins** and the tagged hardware recipient types (`p256tag`,
  `mlkem768p256tag`).
- **Sable hybrid PQ encryption or Sable sender signatures.** age files contain no
  Sable signature; `age-encrypt` gives no post-quantum recipient confidentiality and
  has no `--sign` in this path.
- **OpenPGP / RFC 9980** — this path is age v1 only. A separate classical OpenPGP
  bridge exists (`openpgp-encrypt` / `openpgp-decrypt`), but it does not implement
  RFC 9980 post-quantum OpenPGP; embedded OpenPGP signatures can be verified with
  `--verify-key`; see
  [OPENPGP_INTEROP](OPENPGP_INTEROP.en.md).
- `ssh-ed25519` is **not anonymous**: its header includes a 32-bit fingerprint of the
  SSH public key. scrypt is password-based and offers no recipient anonymity at the
  cryptographic layer; use a strong, unique passphrase. None of these paths has key
  commitment beyond age v1's own properties, forward secrecy, or anti-replay beyond
  what age v1 provides. No audit or production claim.

The existing Python helper [`scripts/interop_age.py`](../scripts/interop_age.py)
remains for age1pq1 recipients via the age CLI; it is not native format
compatibility and is not needed for the native X25519, scrypt, `ssh-ed25519` or
armor paths. See [INTEROP](INTEROP.en.md),
[THREAT_MODEL](THREAT_MODEL.en.md) and [STATUS](STATUS.en.md).
