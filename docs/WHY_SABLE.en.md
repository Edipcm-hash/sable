# Why Sable?

> [Türkçe](WHY_SABLE.md) | **English**

Sable is for the moment when a file must stay confidential **and** the recipient
must know who produced it, without asking them to install a second tool or paste a
second detached signature. `sable encrypt report.pdf --to bob.sdrpub --sign
alice.sdrk` produces one authenticated container: hybrid post-quantum encryption for
Bob, plus a hybrid sender signature from Alice.

## The gap between age/rage and minisign

- **age / rage** do hybrid X25519 + ML-KEM-768 recipient encryption. Sender
  authenticity is left to a separate signature tool; a detached `.sig` can be lost,
  mismatched or verified independently of the file.
- **minisign** signs files but does not encrypt them, and its signature is not tied to
  a hybrid post-quantum recipient envelope.
- **Sable** binds both: the Ed25519 + ML-DSA-65 footer is inside the container and
  covers the header, ciphertext frames and final flag. `decrypt --from alice.sigpub`
  verifies the signer before writing plaintext; `verify` checks it with no password or
  private key.

## A concrete scenario: a signed release backup

A release job wants to publish an encrypted artifact that an operator can verify and
restore later, without giving the build machine a decryption key:

```sh
# build machine: encrypt for the incident-response recipient and sign with the release identity
sable encrypt build-artifact.tar --to oncall.sdrpub --sign release.sdrk --armor -o build-artifact.tar.sdr.asc

# on-call laptop: verify the signer, then decrypt with the on-call key
sable verify build-artifact.tar.sdr.asc --from release.sigpub
sable decrypt build-artifact.tar.sdr.asc --key oncall.sdrk --from release.sigpub -o build-artifact.tar
```

The armor block can travel through a ticket, email or release note. The signature
proves the release identity; the hybrid recipient layer protects the contents against
harvest-now/decrypt-later collection. This is a workflow illustration, not a claim that
Sable is production-hardened or audited.

## Where Sable is deliberately different

- **No custom cipher.** Only standard primitives: X25519, ML-KEM-768 (FIPS 203),
  HKDF-SHA-256, AES-256-GCM, Argon2id, Ed25519 and ML-DSA-65 (FIPS 204).
- **One file, one command.** `encrypt --sign` is the default happy path; verification
  is built in rather than bolted on.
- **Text-friendly.** `--armor` makes the same authenticated container pasteable.
- **Current status.** Beta / Experimental, no audit claim; the old Format-Frozen label
  was retired so the container can still learn from external feedback.

## What it is not

- Not an OpenPGP/RFC 9980 replacement. Sable's own container is not wire-compatible
  with age; a separate classical age v1 bridge (X25519, scrypt, ssh-ed25519) exists
  — see [AGE_INTEROP](AGE_INTEROP.en.md).
- Not a key-management service, HSM/KMS client, metadata-protecting messenger or
  secure-deletion tool.
- Not a substitute for an independent audit. See [STATUS](STATUS.en.md),
  [THREAT_MODEL](THREAT_MODEL.en.md) and [SSH_KEYS](SSH_KEYS.en.md).
