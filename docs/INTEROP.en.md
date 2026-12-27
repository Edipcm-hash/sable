# Interoperability note — age 1.4, RFC 9980, SAFE

> [Türkçe](INTEROP.md) | **English**

**Status:** v1.5 (Cyborg) research/decision note · 27 December 2026
**Scope:** differences between age 1.4, RFC 9980/OpenPGP, SAFE and Sable; which bridges
will/will not be built in this horizon. This document is **not a compatibility claim**.

## 1. Short decision

As of Sable v1.5, **direct file interoperability with age 1.4 or OpenPGP/RFC 9980 is not
offered**. The main v1/v2 format stays frozen. A full bridge requires a new
format/application surface and additional review, so it is **deferred** in this horizon;
Sable's focus is "signed, recipient-specific file delivery".

This does not ignore the competitors: Sable's primitives match RFC 9980's mandatory
profile, but **compatible primitives ≠ compatible file format**.

## 2. RFC 9980 / OpenPGP mapping

| Layer | Sable | RFC 9980 (mandatory profile) | Compatible? |
|---|---|---|---|
| KEM | X25519 + ML-KEM-768, HKDF-SHA-256 | ML-KEM-768 + X25519 (composite KEM) | Same components; different combiner/KDF encoding |
| Signature | Ed25519 + ML-DSA-65 | ML-DSA-65 + Ed25519 (composite) | Same components; different transcript/packet |
| AEAD | AES-256-GCM, 64 KiB chunks | OpenPGP SEIPD/OCB (AES-256 recommended) | Different envelope/packet |
| KDF | Argon2id (identity) + HKDF | OpenPGP S2K/packet rules | Different |
| Format | Custom Sable v1/v2 | OpenPGP v6/v4 packets | **Not compatible** |
| PKI | None; `.sigpub` pin/trust store | Certificate/key graph | Different trust model |

**Result:** Sable's crypto choices form a profile aligned with RFC 9980, but its files
cannot be opened by OpenPGP clients (GnuPG `--allow-9980`, RNP 0.19, Thunderbird). A full
OpenPGP implementation is a separate product-sized effort; not done in this horizon.

## 3. age 1.4 mapping

| Feature | Sable | age 1.4 |
|---|---|---|
| KEM | X25519 + ML-KEM-768, HKDF-SHA-256 | `mlkem768x25519` HPKE KEM |
| AEAD | AES-256-GCM, 64 KiB | ChaCha20-Poly1305, 64 KiB |
| Passphrase | Argon2id (identity file) | scrypt |
| Sender signature | Embedded Ed25519 + ML-DSA-65 | None |
| Format/spec | Custom Sable v1/v2 | C2SP age v1.4 |
| Ecosystem | Sable CLI/library | age/rage/plugin ecosystem |

**Bridge options:**

1. **age-plugin compatibility:** expose Sable keys to the age ecosystem via a plugin.
   The main Sable format is preserved, but the age envelope does not carry Sable's
   signature/transcript.
2. **Import/export:** wrap an age file for verification/signing on the Sable side.
   Requires a new trust contract and test surface.
3. **None:** keep focus on Sable's own signed-delivery flow.

**v1.5 decision:** only design options for 1 and 2 are recorded; no implementation. If
users need it, it is a separate item after v1.6.

## 4. SAFE (IETF draft)

SAFE (`draft-sullivan-safe`) targets large files, multiple recipients, multi-factor
locks and random access, using components such as ML-KEM-768 and Argon2id. But it is an
**Internet-Draft**, with no mature implementation or Sable client; converting Sable to
SAFE is new format work. It is monitored, not implemented in this horizon.

## 5. v3 and beyond

- Metadata privacy, key commitment, multi-factor recipients and anti-replay/freshness
  belong to **v3** research; they cannot be added without changing v1/v2.
- The age/OpenPGP bridge is an **integration** decision independent of v3; it can be
  evaluated later as a separate PoC.
- "age-compatible" or "OpenPGP-compatible" must never be claimed before an
  implementation is verified against official test vectors.

## 6. References

- [age 1.4 release notes](https://github.com/FiloSottile/age/releases/tag/v1.4.0)
- [C2SP age specification](https://c2sp.org/age)
- [RFC 9980 — Post-Quantum Cryptography in OpenPGP](https://www.rfc-editor.org/info/rfc9980)
- [SAFE Internet-Draft](https://datatracker.ietf.org/doc/draft-sullivan-safe/00/)
