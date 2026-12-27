# SSH Ed25519 keys as Sable recipients (classical-only)

> [Türkçe](SSH_KEYS.md) | **English**

**Status in v2.1:** `sable encrypt -R ~/.ssh/id_ed25519.pub` and
`sable decrypt --ssh-key ~/.ssh/id_ed25519` are implemented. **They are explicitly
classical-only (suite 2): X25519 is used, ML-KEM is not.** Do not describe this path
as post-quantum recipient encryption. Sender signatures, when requested with `--sign`,
remain the normal hybrid Ed25519 + ML-DSA-65 v2 footer.

## Usage

```sh
# Alice encrypts to Bob's existing SSH public key and signs with her Sable identity
sable encrypt report.pdf -R ~/.ssh/id_ed25519.pub \
  --sign alice.sdrk --armor -o report.pdf.sdr.asc

# Bob verifies Alice's hybrid signature, then decrypts with his SSH private key
sable verify report.pdf.sdr.asc --from alice.sigpub
sable decrypt report.pdf.sdr.asc --ssh-key ~/.ssh/id_ed25519 \
  --from alice.sigpub -o report.pdf
```

- `-R`/`--ssh-recipient` takes an OpenSSH `ssh-ed25519 AAAA…` public key file.
- `--ssh-key` takes the matching OpenSSH Ed25519 private key. Unencrypted and
  passphrase-encrypted OpenSSH private keys are supported; supply
  `--passphrase-file <private-file>` for automation or enter the passphrase at the
  prompt.
- `--to` (Sable `.sdrpub`) and `-R` (SSH) cannot be mixed in one container because
  they use different suites. Produce separate containers for mixed recipient sets.
- RSA, ECDSA and SSH certificate keys are rejected; only `ssh-ed25519` keys are
  supported. `-R` works with `--armor` and `--sign`.
- `sable inspect` shows `Suite: 2 (X25519 (SSH Ed25519, classical-only; no ML-KEM))`.

## Construction

1. The SSH Ed25519 public key is decoded and converted to a Montgomery X25519 public
   key. The private-key seed is hashed/clamped per `ed25519-dalek`'s X25519 conversion
   contract to obtain the matching X25519 secret.
2. The container uses **suite 2**, same header/recipient-entry sizes and version
   field as v1/v2; the ML-KEM ciphertext field is 1088 zero bytes and the ML-KEM
   public-key half of the recipient marker is 1184 zero bytes.
3. `IKM = X25519(ephemeral, recipient) || ephemeral_pub || recipient_x25519`;
   `KEK = HKDF-SHA-256(salt=file_id, IKM, info="sable/v{1,2}/hkdf-x25519-ssh-to-kek")`.
   The CEK wrap uses AES-256-GCM with the same AAD layout; the payload uses the same
   chunked AES-256-GCM construction.
4. Sender signature verification is unchanged: suite 2 does not weaken the v2
   Ed25519 + ML-DSA-65 signature footer.

The exact byte layout is in [FORMAT](FORMAT.en.md) §3.2.

## Security limits — read this

- **Not post-quantum for recipient confidentiality.** Breaking X25519 (or obtaining
  the SSH private key) enables decryption. No ML-KEM secret exists in an Ed25519 SSH
  key; deriving one from the public key would be meaningless.
- **Key reuse.** `ed25519-dalek` itself notes that reusing a signing key for
  Diffie-Hellman is not recommended. Prefer a dedicated Sable identity (hybrid PQ) or
  a separate SSH key used only for encryption; do not reuse a high-value SSH key for
  both signing and decryption.
- **Long-term keys.** SSH keys are usually long-term; X25519 ECDH with a long-term
  key lacks forward secrecy. A future v3 design may add ephemeral-recipient
  considerations.
- **Private-key handling.** The OpenSSH key is read and decrypted in process memory;
  passphrase handling follows the same `--passphrase-file` private-file checks as
  other Sable automation. No ssh-agent or hardware token support.
- **No custom cryptography.** Parsing uses `ssh-key`; conversion uses
  `ed25519-dalek`'s documented X25519 methods; ECDH uses `x25519-dalek`.
- Independent audit and external testing still do not exist.

See also: [STATUS](STATUS.en.md), [KEY_MANAGEMENT](KEY_MANAGEMENT.en.md),
[FORMAT](FORMAT.en.md), [THREAT_MODEL](THREAT_MODEL.en.md).
