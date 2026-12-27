# SSH keys and Sable recipients

> [Türkçe](SSH_KEYS.md) | **English**

**Status in v2.0:** direct `sable encrypt -R ~/.ssh/id_ed25519.pub` is **not
implemented**. This note explains why it is not a one-line conversion and what a safe
design would look like.

## Why an Ed25519 SSH public key is not a hybrid Sable recipient

Sable's recipient key is the pair **X25519 public key + ML-KEM-768 encapsulation key**
(1216 bytes). Encryption performs X25519 ECDH and ML-KEM encapsulation and combines
both shared secrets in HKDF-SHA-256 for the KEK (see [FORMAT](FORMAT.en.md)).

An `ssh-ed25519` public key gives a point on the Ed25519 curve. It can be mapped to a
Montgomery X25519 public key for classical ECDH, and the private key can be converted
for decryption. But it contains **no ML-KEM secret half**. A sender cannot create a
secret that is protected against a future quantum adversary using only the classical
public key; generating an ML-KEM keypair on the sender side and wrapping its secret
under X25519 would still reduce security to X25519.

Calling such a path “hybrid post-quantum” would be misleading. That is why v2.0 does
not advertise `-R` support.

## Designs that would be honest

1. **Explicit classical suite.** Add a `X25519-SSH` suite (not ML-KEM) using only the
   converted X25519 key. The CLI could accept `-R` but label the container
   `classical-only`; the format needs a suite id, KDF domain separation and a
   matching SSH private-key path (`sable decrypt --ssh-key`). This requires parsing
   OpenSSH private keys (including encrypted ones) and a careful migration story. It
   would be a convenience, not a PQ claim.
2. **Offline SSH → Sable identity import.** Locally derive a Sable identity from an
   SSH key seed and store the .sdrk. This is a key-management workflow, not `-R` for
   arbitrary recipients, and needs explicit rotation/backup guidance.
3. **age-style SSH stanza.** Use the age SSH recipient conventions as a separate
   compatibility layer; this changes the wire format and should be evaluated against
   the v3 decision rather than bolted onto v1/v2.

The classical suite is the closest to the requested UX, and is the likely next step.
It must not be described as post-quantum. Until then, generate a Sable identity with
`sable keygen` (or let a recipient do so) and exchange `.sdrpub` / `.sigpub` over a
trusted channel.

See also: [STATUS](STATUS.en.md), [KEY_MANAGEMENT](KEY_MANAGEMENT.en.md),
[FORMAT](FORMAT.en.md), [V3_DECISION](V3_DECISION.en.md).
