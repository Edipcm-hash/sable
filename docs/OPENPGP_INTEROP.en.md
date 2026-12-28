# Native OpenPGP interoperability — classical public-key encryption via rpgp

> [Türkçe](OPENPGP_INTEROP.md) | **English**

**Status:** current development build after v2.2.0 (not in the published v2.2.0
artifacts). Beta / Experimental. No independent audit. Built on the `pgp` (rpgp)
0.23.1 crate.

Sable can encrypt and decrypt ordinary **OpenPGP** messages for explicitly supplied
OpenPGP certificates and secret keys. This is a bridge built on rpgp; the output is an
OpenPGP message, not a Sable container, and it carries no Sable sender signature. It
uses **classical OpenPGP** public-key algorithms (RSA, ECDH Curve25519, EdDSA). It
does **not** implement the post-quantum OpenPGP extension of RFC 9980. Embedded
signatures can optionally be verified against explicitly supplied certificates with
`--verify-key`; `openpgp-verify` additionally verifies signed-only messages,
clearsigned messages and detached signatures against supplied certificates.

```sh
# Encrypt to one or more OpenPGP certificates (binary or ASCII-armored key files)
sable openpgp-encrypt report.txt --recipient alice.asc -o report.txt.gpg
sable openpgp-encrypt report.txt --recipient alice.asc --recipient bob.asc \
  --armor -o report.txt.gpg.asc

# GnuPG decrypts; Sable encrypts to an OpenPGP key
gpg --decrypt report.txt.gpg > report.txt
gpg --encrypt --recipient alice@example.org -o report.txt.gpg report.txt

# Sable decrypts an OpenPGP message with an exported secret key
sable openpgp-decrypt report.txt.gpg --key alice-secret.asc -o report.txt

# Passphrase-protected OpenPGP secret key (separate from Sable identity passphrases)
sable openpgp-decrypt report.txt.gpg --key alice-secret.asc \
  --passphrase-file keypass.txt -o report.txt

# Several keys are tried in order; the first matching one opens the message
sable openpgp-decrypt report.txt.gpg --key bob-secret.asc --key alice-secret.asc \
  -o report.txt

# Require and verify an embedded OpenPGP signature against a supplied certificate
sable openpgp-decrypt report.txt.gpg --key alice-secret.asc \
  --verify-key alice.asc -o report.txt

# Standalone verification of signed-only, clearsigned and detached OpenPGP signatures
sable openpgp-verify signed-message.asc --key alice.asc -o report.txt
sable openpgp-verify report.txt --key alice.asc --signature report.txt.sig
```

`--recipient`, `--key` and `--verify-key` may be repeated. In `openpgp-verify`, `--key`
names verification certificates. Key files may be ASCII-armored or binary and
are limited to 8 MiB each. Default output is `<input>.gpg` (or `<input>.gpg.asc` with
`--armor`) for encryption, and the input name without `.gpg`/`.asc` for decryption;
use `-o` to choose explicitly. Existing output files are never overwritten without
`--force`.

## What is implemented

- **Encryption:** an OpenPGP message with SEIPD v1, AES-256 and a public-key encrypted
  session key (PKESK) for each recipient. Encryption-capable keys are selected from the
  certificate using OpenPGP key flags (encryption communications/storage); compatible
  subkeys without key-flag packets fall back to algorithm capability. A certificate
  with no usable encryption key is rejected. Input and output are streamed. Optional
  ASCII armor (`--armor`) is written with the standard `PGP MESSAGE` header.
- **Key parsing:** certificates and secret keys are read from either ASCII armor or
  binary OpenPGP data. Self-signatures and subkey bindings are verified on load via
  rpgp's `verify_bindings`. This is not a full certificate-validation engine: expiry,
  revocation and trust are not evaluated beyond that binding check, and there is no web
  of trust.
- **Decryption:** one or more secret keys with an optional passphrase for
  passphrase-protected secret keys. rpgp decrypts and authenticates the message;
  ZIP/ZLIB/BZIP2 and uncompressed messages are handled. Wrong keys, wrong passphrases
  and tampered ciphertext fail.
- **Embedded signature verification:** `--verify-key <CERT>` (repeatable) requires the
  decrypted message to carry an OpenPGP signature that verifies against the primary
  key or a signing subkey of at least one supplied certificate. An unsigned message or
  a signature that no supplied certificate validates makes the command fail; the
  plaintext temp file is removed and no output file is left. Without `--verify-key`,
  signatures are not verified and the CLI prints an explicit warning. This is
  explicit-certificate verification only: there is no web of trust, keyserver lookup,
  revocation/expiry policy or RFC 9980 PQ signature support.
- **Standalone verification (`openpgp-verify`):** verifies signed-only OpenPGP messages
  (binary or armored, optionally writing the embedded plaintext with `-o`), clearsigned
  messages (verification only; clearsigned plaintext extraction is not supported), and
  detached signatures (`--signature <SIG>` over the input data file). `--key <CERT>`
  supplies verification certificates; primary keys and signing subkeys are tried.
  Wrong certificates, tampered data/messages, invalid signatures and encrypted inputs
  are rejected. A failed signed-only verification leaves no output file. This is
  explicit-certificate verification only: there is no web of trust, keyserver lookup,
  revocation/expiry policy or RFC 9980 PQ signature support.
- **Output safety:** output is written to a temporary file in the output directory and
  renamed on success; decrypted plaintext temp files are ACL-hardened on Windows where
  possible and removed on failure. A failed decrypt leaves no output file.

## Verified with GnuPG 2.4.9

Local interoperability tests used GnuPG 2.4.9 with freshly generated keys (no keys
committed). Both directions were exercised:

| Scenario | Result |
|---|---|
| Ed25519 + cv25519 key, Sable → GnuPG and GnuPG → Sable, sizes 0, 1, 65535, 65536, 65537, 131077 bytes | all matched |
| RSA-2048 primary + RSA-2048 encryption subkey, both directions | matched |
| Multiple recipients (two certificates), both directions, either recipient's key | matched |
| Several `--key` files, wrong key first and right key second | matched |
| Passphrase-protected secret key, both directions; wrong or missing passphrase | decryption correct; wrong/missing rejected with no output |
| GPG compression ZIP, ZLIB, BZIP2 and none → Sable | matched |
| ASCII-armored messages, both directions | matched |
| GPG signed+encrypted message → Sable | plaintext decrypted; without `--verify-key` warns; with the correct `--verify-key` reports verified fingerprint; wrong certificate or unsigned message rejected with no output |
| GPG detached signature over data → `sable openpgp-verify` | correct certificate verified; wrong certificate and tampered data rejected |
| GPG signed-only and clearsigned messages → `sable openpgp-verify` | verified with correct certificate; wrong certificate rejected; signed-only plaintext written, clearsigned `--output` rejected |
| Tampered ciphertext and wrong OpenPGP key | rejected with no output |

The script [`scripts/check_openpgp_interop.py`](../scripts/check_openpgp_interop.py)
reproduces this run. It creates throwaway keys in an isolated GnuPG home, removes them
afterwards, and runs in CI's main test job (the job uses the runner's GnuPG, installing
`gnupg` if it is missing). The repo's `cargo test` suite also covers OpenPGP round
trips, armor, tamper/wrong-key rejection and CLI overwrite behavior without needing
GnuPG.

## Not supported (explicitly)

- **OpenPGP signing, web of trust, keyservers, WKD and key discovery.** `openpgp-encrypt`
  does not sign. Verification is explicit-certificate only (embedded via
  `openpgp-decrypt --verify-key`, or standalone via `openpgp-verify`); there is no
  revocation/expiry policy, no clearsigned plaintext extraction, and encrypted messages
  must be decrypted with `--verify-key` before their signatures can be checked. Without
  `--verify-key` (or `openpgp-verify`), signatures are not verified and the CLI warns.
  Do not treat decrypted OpenPGP plaintext as signature-authenticated unless
  verification succeeded.
- **Symmetric/password-only OpenPGP messages** (SKESK, `gpg --symmetric`). Only
  public-key encrypted messages using supplied secret keys are supported.
- **RFC 9980 post-quantum OpenPGP algorithms** (ML-KEM/ML-DSA/SLH-DSA combinations),
  v6/unstable keys, and rpgp's `draft-pqc` feature. This build enables no such feature
  and tests only classical v4 keys. The bridge is not post-quantum.
- **Smartcards, OpenPGP cards, gpg-agent and hardware tokens.** Export the secret key
  to a file (ideally passphrase-protected) to use it here. Sable does not manage the
  OpenPGP key file's at-rest protection; exported secret key files are sensitive.
- **Sable hybrid PQ encryption or Sable sender signatures.** The OpenPGP path uses
  rpgp and classical algorithms; none of Sable's X25519 + ML-KEM-768 or Ed25519 +
  ML-DSA-65 machinery is involved.
- Full OpenPGP certificate policy: expiry, revocation, designated revokers and trust
  decisions are not enforced by Sable. Use GnuPG or another OpenPGP validation tool
  for policy decisions.
- No RFC compliance claim, independent audit or production-readiness claim. Only
  GnuPG 2.4.9 interoperability was tested. See [STATUS](STATUS.en.md),
  [THREAT_MODEL](THREAT_MODEL.en.md) and [AGE_INTEROP](AGE_INTEROP.en.md).
