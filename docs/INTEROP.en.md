# Interoperability note — age 1.4, RFC 9980, SAFE

> [Türkçe](INTEROP.md) | **English**

**Status:** written for v1.5; updated for **v2.5.0** (Killer Frost). 28 December 2026.

> **Update (28 December 2026, v2.3.0):** Sable now ships native age v1
> interoperability for **classical X25519, scrypt passphrase and OpenSSH
> `ssh-ed25519` recipients** (`sable age-encrypt` / `sable age-decrypt`) plus strict
> ASCII armor. X25519 shipped in v2.2.0; scrypt, `ssh-ed25519` and armor shipped in
> v2.3.0. `age1pq1` post-quantum recipients, `ssh-rsa` and plugins are not supported.
> A separate **classical OpenPGP** bridge encrypts, decrypts and verifies explicit
> certificates via rpgp (SEIPD v1). OpenPGP signing (detached, clearsigned, signed-only
> and signed+encrypted) shipped in v2.4.0; password-based (symmetric) OpenPGP messages
> shipped in v2.5.0. It does not implement RFC 9980 post-quantum OpenPGP. See
> [AGE_INTEROP](AGE_INTEROP.en.md) and
> [OPENPGP_INTEROP](OPENPGP_INTEROP.en.md).

This note describes the differences between Sable and age 1.4, RFC 9980/OpenPGP and
SAFE, and which bridges were not built. It is not a compatibility commitment.

## Short version

Sable's own v1/v2 container is not an age or OpenPGP file and does not carry their
trust/format semantics. The v1/v2 formats are unchanged. v2.3.0 adds two separate
classical bridges: age v1 (X25519, scrypt, `ssh-ed25519`, ASCII armor) and OpenPGP
(public-key and password-based SEIPD v1 encryption/decryption and explicit-certificate
verification). Those bridge files carry no Sable sender signature, and RFC 9980
post-quantum OpenPGP is not implemented. Sable's focus remains signed,
recipient-specific file delivery.

For age users there is also an assisted conversion helper, separate from the native bridge:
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

The components are the same, but Sable containers do not open in OpenPGP clients such
as GnuPG `--allow-9980`, RNP 0.19 or Thunderbird. The v2.3.0 bridge is a separate
classical OpenPGP SEIPD v1 path for explicit certificates. OpenPGP signing (including
optional signed+encrypted messages) shipped in v2.4.0 and password-based (symmetric)
messages with optional signatures shipped in v2.5.0; it does not
implement RFC 9980 PQ, a web of trust or a policy engine, and it is not a full OpenPGP
product.

## age 1.4

| Feature | Sable | age 1.4 |
|---|---|---|
| KEM | X25519 + ML-KEM-768, HKDF-SHA-256 | `mlkem768x25519` HPKE KEM |
| AEAD | AES-256-GCM, 64 KiB | ChaCha20-Poly1305, 64 KiB |
| Passphrase | Argon2id (identity file) | scrypt |
| Sender signature | Embedded Ed25519 + ML-DSA-65 | None |
| Format | Custom Sable v1/v2 | C2SP age v1.4 |
| Ecosystem | Sable CLI/library | age/rage/plugin ecosystem |

The v2.3.0 bridge implements age v1 files for classical X25519, scrypt passphrases and
OpenSSH `ssh-ed25519` recipients, including strict ASCII armor. It does not expose
Sable keys as an age plugin, does not add Sable's embedded signature to age files,
and does not support `age1pq1` post-quantum recipients, `ssh-rsa` or plugins. See
[AGE_INTEROP](AGE_INTEROP.en.md) for the exact scope.

### Assisted conversion (age 1.4 only)

[`scripts/interop_age.py`](../scripts/interop_age.py) offers `sable-to-age` and `age-to-sable` for one file at a
time. It requires the Sable and age CLIs (`--sable`, `--age`), decrypts to a private
temporary file, re-encrypts with the other tool and removes the temporary directory
on success or handled failure. Use `--temp-dir` to choose a writable location for the
temporary plaintext.

The helper is not the native bridge: the wire formats still differ, Sable's sender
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
bridge is an integration decision independent of v3. The native age bridge is exercised
against age 1.4.0 and the pinned C2SP/CCTV testkit within its documented scope; do not
read that as complete age compatibility or as any OpenPGP/RFC 9980 compliance claim.

Sources: [age 1.4](https://github.com/FiloSottile/age/releases/tag/v1.4.0),
[C2SP age](https://c2sp.org/age),
[RFC 9980](https://www.rfc-editor.org/info/rfc9980),
[SAFE draft](https://datatracker.ietf.org/doc/draft-sullivan-safe/00/).
