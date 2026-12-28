# Interoperability note — age 1.4, RFC 9980, SAFE

> [Türkçe](INTEROP.md) | **English**

**Status:** written for v1.5; current as of v2.0. 27 December 2026.

> **Update (28 December 2026, after v2.2.0):** the current development build adds
> native age v1 interoperability for **classical X25519, scrypt passphrase and
> OpenSSH `ssh-ed25519` recipients** (`sable age-encrypt` / `sable age-decrypt`).
> X25519 shipped in v2.2.0; scrypt, `ssh-ed25519` and strict ASCII armor are newer
> and unreleased. `age1pq1` post-quantum recipients, `ssh-rsa` and plugins are not
> supported. A separate **classical OpenPGP** bridge now exists for public-key
> encryption/decryption via rpgp; embedded OpenPGP signatures can be verified with
> `--verify-key`, and it does not implement RFC 9980 post-quantum OpenPGP. See [AGE_INTEROP](AGE_INTEROP.en.md) and
> [OPENPGP_INTEROP](OPENPGP_INTEROP.en.md).

This note describes the differences between Sable and age 1.4, RFC 9980/OpenPGP and
SAFE, and which bridges were not built. It is not a compatibility commitment.

## Short version

Sable v2.0 does not directly open age 1.4 or OpenPGP/RFC 9980 files, and does not
produce files they can read. The v1/v2 formats are frozen. A full bridge needs a new
format and application surface, so it was deferred. Sable's focus is signed,
recipient-specific file delivery.

For age users there is an assisted conversion helper, not a format bridge:
[`scripts/interop_age.py`](../scripts/interop_age.py) decrypts one file with one CLI
and re-encrypts it with the other. OpenPGP/RFC 9980 has no such helper.

Sable's primitives match RFC 9980's mandatory profile. The same primitives do not
mean the same file format.

## RFC 9980 / OpenPGP

| Layer | Sable | RFC 9980 (mandatory profile) |
|---|---|---|
| KEM | X25519 + ML-KEM-768, HKDF-SHA-256 | ML-KEM-768 + X25519 (composite KEM) |
| Signature | Ed25519 + ML-DSA-65 | ML-DSA-65 + Ed25519 (composite) |
| AEAD | AES-256-GCM, 64 KiB chunks | OpenPGP SEIPD/OCB (AES-256 recommended) |
| KDF | Argon2id (identity) + HKDF | OpenPGP S2K/packet rules |
| Format | Custom Sable v1/v2 | OpenPGP v6/v4 packets |
| PKI | None; `.sigpub` pin and trust store | Certificate/key graph |

The components are the same, but Sable files do not open in OpenPGP clients such as
GnuPG `--allow-9980`, RNP 0.19 or Thunderbird. A full OpenPGP implementation is a
product-sized effort; it was not done in this period.

## age 1.4

| Feature | Sable | age 1.4 |
|---|---|---|
| KEM | X25519 + ML-KEM-768, HKDF-SHA-256 | `mlkem768x25519` HPKE KEM |
| AEAD | AES-256-GCM, 64 KiB | ChaCha20-Poly1305, 64 KiB |
| Passphrase | Argon2id (identity file) | scrypt |
| Sender signature | Embedded Ed25519 + ML-DSA-65 | None |
| Format | Custom Sable v1/v2 | C2SP age v1.4 |
| Ecosystem | Sable CLI/library | age/rage/plugin ecosystem |

Two bridge options were considered: expose Sable keys as an age plugin, or wrap age
files on the Sable side for verification/signing. Both need a new trust contract and
test surface; the age envelope also does not carry Sable's embedded signature. Neither
was implemented. If users ask for it, it becomes separate work.

### Assisted conversion (age 1.4 only)

[`scripts/interop_age.py`](../scripts/interop_age.py) offers `sable-to-age` and `age-to-sable` for one file at a
time. It requires the Sable and age CLIs (`--sable`, `--age`), decrypts to a private
temporary file, re-encrypts with the other tool and removes the temporary directory
on success or handled failure. Use `--temp-dir` to choose a writable location for the
temporary plaintext.

This is not native age compatibility: the wire formats still differ, Sable's sender
signature is not carried into age, age metadata is not copied into Sable, metadata is
not preserved beyond the plaintext payload, and there is no streaming path. A crash
or forced kill can leave the temporary plaintext behind. The helper refuses to
overwrite an existing output. OpenPGP/RFC 9980 is not handled.

## SAFE

SAFE (`draft-sullivan-safe`) has similar goals for large files, multiple recipients,
multi-factor locks and random access, using ML-KEM-768 and Argon2id. It is an
Internet-Draft with no mature implementation. Converting Sable to SAFE is new format
work; it was not done in this period.

## Relation to v3

Metadata privacy, key commitment, multi-factor recipients, anti-replay/freshness and
similar topics belong to v3 and cannot be added without changing v1/v2. The age/OpenPGP
bridge is an integration decision independent of v3. Before saying "age-compatible" or
"OpenPGP-compatible" there must be an implementation verified against official test
vectors.

Sources: [age 1.4](https://github.com/FiloSottile/age/releases/tag/v1.4.0),
[C2SP age](https://c2sp.org/age),
[RFC 9980](https://www.rfc-editor.org/info/rfc9980),
[SAFE draft](https://datatracker.ietf.org/doc/draft-sullivan-safe/00/).
