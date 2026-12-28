# Key management and operations

> [Türkçe](KEY_MANAGEMENT.md) | **English**

**Applies to:** Sable v2.6.0 (Beta / Experimental). 28 December 2026.

This guide covers how Sable keys, signer fingerprints and the local trust store
are meant to be handled. It describes existing commands and their limits; it is
not an audit, a compliance mapping or a key-management standard.

## 1. Files and what they contain

`sable keygen --out alice.sdrk` writes three files:

| File | Contents | Share? |
|---|---|---|
| `alice.sdrk` | Secret recipient and signer keys, protected by the passphrase (Argon2id + AES-256-GCM) | No |
| `alice.sdrpub` | Public recipient key | Yes |
| `alice.sigpub` | Public signer key | Yes |

- The passphrase protects the `.sdrk` file at rest. Losing it means losing access to
  the keys; there is no recovery path or backdoor.
- A public key's SHA-256 fingerprint is shown by `sable identity <file> --json`.
  Fingerprints are not a substitute for checking the key through a separate channel.
- Treat `.sdrk`, passphrase files and decrypted output as sensitive. Sable's page
  locking and zeroization are best effort; the OS, swap, hibernation and crash dumps
  are outside its control.
- Key backups must include the `.sdrk` file and its passphrase. Store them separately
  (for example in a password manager or an offline encrypted volume). A backup kept
  next to the passphrase is not protection against theft of the machine.
- A TPM-sealed passphrase file (`*.tpm`, see [TPM](TPM.en.md)) is an optional
  machine-bound copy of the passphrase, not a backup or recovery mechanism. Keep the
  original passphrase separately; the sealed file stops working if the TPM is cleared
  or the file moves to another machine.

## 2. Fingerprints and the local trust store

Sable has no PKI, CA, key server or discovery service. Trust is explicit:

1. Receive the public key through a channel you trust.
2. Check its fingerprint against a value obtained separately.
3. Either pin it per command with `--from <sigpub>` or add it to the local store:

```powershell
sable trust add alice.sigpub --label "Alice - release signer"
sable trust list --json
sable trust check alice.sigpub --json
sable verify file.sable --trusted
sable decrypt file.sable --key bob.sdrk --trusted
```

- `--trusted` requires a valid signature whose signer fingerprint is in the local
  store. `--from` pins one explicit signer key. `inspect` never verifies signatures.
- `sable trust remove <64-hex-fingerprint>` removes a local entry. Removing an entry
  does not invalidate old files and does not notify other users.
- The store is a tab-separated file. The default location is
  `%APPDATA%\sable\trusted_signers.tsv` on Windows and
  `$XDG_CONFIG_HOME/sable/trusted_signers.tsv` or
  `~/.config/sable/trusted_signers.tsv` on Unix. Set `SABLE_TRUST_STORE` to use a
  different file.
- The store has no signature or TPM protection. Sable restricts file permissions on
  write (0600 on Unix, owner-only ACL on Windows where possible), and refuses a
  malformed store rather than skipping bad lines. A local attacker who can write
  this file can change what you trust.
- Sable has no built-in export/import subcommand. `scripts/trust_store.py` provides
  checked helpers: `check [--store PATH]`, `export OUTPUT [--force]`,
  `import INPUT [--replace]` and `--self-test`. Import validates every entry, merges
  by fingerprint (imported labels win) or replaces the store, writes atomically and
  restricts file permissions. It does not make the fingerprints genuine. Move files
  through a trusted channel, inspect them and re-check fingerprints before relying on
  a copied store.

## 3. Routine workflow

- **Onboarding a signer:** verify the fingerprint out of band, add the `.sigpub`, then
  test with `sable trust check` and a known signed file.
- **Signing:** use a separate identity for signing where practical. Signing key
  material lives in the same `.sdrk` as the recipient key, so protecting that file
  protects both roles.
- **Encrypting:** check the recipient's fingerprint before using a `.sdrpub`. For
  files that must survive one lost key, encrypt to several recipients; any one of
  them can decrypt, which also widens who can read the file.
- **Verifying:** require `--from` or `--trusted`; do not accept `signature_present`
  from `inspect` as verification. Use the JSON result from `verify` or `decrypt` when
  automation needs a value.
- **Temporary files:** keep decrypted output and passphrase files on a volume with
  suitable OS access controls and remove them when no longer needed. `--passphrase-file`
  checks Windows DACL permissions; other files are not automatically wiped.

## 4. Rotation

There is no automated rotation protocol, key transition signature or expiry field.

**Signing key rotation:**

1. Generate a new identity with `sable keygen --out NEW.sdrk` and keep the old key
   until the transition is complete.
2. Publish `NEW.sigpub` and its fingerprint through the same trusted channel used
   before.
3. Recipients verify the fingerprint, then run `sable trust add NEW.sigpub` and
   remove the old fingerprint with `sable trust remove <old>` when ready.
4. Continue to accept files signed by the old key only for as long as policy requires;
   the old public key is needed to verify them. `sable verify --from OLD.sigpub` can
   still pin it explicitly.

**Recipient key rotation (`sable rekey`):**

1. Generate a new recipient identity and distribute `NEW.sdrpub` through a trusted
   channel.
2. Re-encrypt an existing container for the new recipient (and optionally a new
   signer) without manually handling the plaintext:

   ```sh
   sable rekey report.sdr --key OLD.sdrk --passphrase-file OLD_PASS \
     --to NEW.sdrpub --sign SIGNER.sdrk --sign-passphrase-file SIGNER_PASS \
     -o report.new.sdr
   ```

   `rekey` decrypts and verifies the old container into a temporary plaintext file in
   the output directory (current-user ACL on Windows), then encrypts it again for the
   new recipients with a fresh CEK, file ID and nonce prefix. It is a full
   re-encryption, not a header-only rewrap. The temporary plaintext is removed on both
   success and failure; unlink is not secure erasure.
3. A signed (v2) input requires `--sign` for the new container; without it rekey
   refuses to silently drop the sender signature. `--allow-unsigned` explicitly
   converts to an unsigned v1 container. `--from` / `--trusted` can pin or require the
   old sender during decryption; the new output is signed by the new `--sign` key.
4. SSH Ed25519 old/new recipients work through `--ssh-key` / `-R`; the new SSH path is
   still classical-only (X25519, no ML-KEM).
5. Delete old ciphertext copies only after the new files are distributed and verified.
   Removing the old public key from a trust store does **not** revoke access; anyone
   holding the old `.sdrk` can still open old ciphertext.

**Changing an identity passphrase (`sable passwd`):**

```sh
sable passwd --key alice.sdrk --old-passphrase-file old.txt --new-passphrase-file new.txt
```

This reads the identity with the old passphrase and re-seals the **same keys** with a
fresh salt and Argon2id parameters; `.sdrpub`, `.sigpub` and fingerprints are
unchanged. The new file is written to a private temporary file and atomically
replaces the old one; a wrong old passphrase leaves the file untouched. It does not
help if the `.sdrk` itself was copied: change the passphrase only protects a
not-yet-copied file. Keep a tested backup before changing it; there is no passphrase
recovery.

**TPM-sealed passphrase (`sable tpm-seal`, optional):**

```sh
sable tpm-seal --key alice.sdrk --passphrase-file pass.txt -o alice.sdrk.tpm
sable decrypt report.sdr --key alice.sdrk --passphrase-file alice.sdrk.tpm -o report.txt
```

The sealed file can be used anywhere `--passphrase-file` is accepted. It seals the
passphrase to the local TPM 2.0 with hardware possession only (no PIN/biometric
prompt), so it is a machine-bound convenience and not protection against local
malware; it does not make the Sable keys hardware-backed and is limited to 64-byte
passphrases. After `sable passwd`, the old TPM file is stale: re-seal the new
passphrase. Keep the original passphrase backed up in case the TPM is cleared or the
file is lost. Details and limits: [TPM](TPM.en.md).

## 5. Revocation and compromise

- Sable has no certificate revocation list, OCSP, gossip or key transparency log.
- A signer revocation is local: each user must remove the fingerprint from their own
  store. There is no push notification, expiry or automatic update.
- A recipient key cannot be revoked for files already delivered. If a recipient's
  `.sdrk` is exposed, rotate recipients and treat previously encrypted files as
  exposed to that key holder.
- If a signing key is exposed, stop accepting it (`trust remove` at each verifier),
  publish a new fingerprint through a separate channel, and re-sign material that
  depended on the old signature.
- If a passphrase is exposed but the `.sdrk` was not, rotate to a new identity and
  remove the old one; `sable passwd` can also change the passphrase on the existing
  file when only the passphrase was exposed. If the `.sdrk` itself was copied,
  changing a passphrase would not help.
- Sable cannot detect that a key was copied or that the local store was modified.

## 6. Loss and recovery

- There is no recovery service, escrow service, recovery key, administrator override or
  threshold signature. **Offline threshold recovery shares** (`recovery-split` /
  `recovery-combine`, v2.6.0) can split the passphrase into `n` shares so that any `k`
  reconstruct it; they still need the `.sdrk` file and are not a backup of it. See
  [RECOVERY](RECOVERY.en.md).
- If every holder of a `.sdrk` loses it (or the passphrase), files encrypted to that
  recipient cannot be opened by Sable. Keeping a tested backup is the only recovery
  plan.
- `sable quickstart` creates disposable test material only; do not reuse its output.
- Test a restore of the `.sdrk` and passphrase on a different directory or machine
  before relying on a backup, and keep the corresponding public keys available.
- A TPM-sealed passphrase file is not a backup: if the TPM is cleared, replaced or the
  file is moved to another machine, it cannot be unsealed. The original passphrase is
  still required to open the `.sdrk` in that case.

**Escrow with existing tools:** there is no built-in escrow service, but a
passphrase-protected `.sdrk` can be backed up to one or more recovery recipients
using Sable itself:

```sh
sable encrypt alice.sdrk --to recovery.sdrpub --sign alice.sdrk --armor -o alice.sdrk.escrow
sable decrypt alice.sdrk.escrow --key recovery.sdrk --from alice.sigpub -o alice.sdrk
```

Keep the escrow container, the recovery identity and the original passphrase in
separate trusted places. Escrow does **not** recover a lost passphrase: the `.sdrk`
payload is still passphrase-encrypted. It recovers the key file if the file is lost
or corrupted. `rekey` can then rotate ciphertext after a recovery.

**Threshold recovery shares (`recovery-split` / `recovery-combine`, v2.6.0):** the
identity passphrase can be split into 2–32 shares with a threshold of 2 or more, stored
in separate places. Any threshold number of shares plus the same `.sdrk` file
reconstructs and verifies the passphrase:

```sh
sable recovery-split --key alice.sdrk --passphrase-file pass.txt \
  --shares 5 --threshold 3 --out-dir recovery-shares
sable recovery-combine --key alice.sdrk --share recovery-shares/share-1-of-5.sable-recovery \
  --share recovery-shares/share-3-of-5.sable-recovery \
  --share recovery-shares/share-5-of-5.sable-recovery -o recovered-pass.txt
```

Each share contains no passphrase hash or verifier, so fewer than `k` shares reveal no
information about the passphrase; tampering is detected only because the reconstructed
passphrase fails to open `.sdrk`. The shares are sensitive: any `k` of them are
equivalent to the passphrase. This is an offline aid, not a recovery service; there is
no share refresh within a set, and **changing the passphrase with `passwd` invalidates
existing shares** (split again afterwards). Details and limits:
[RECOVERY](RECOVERY.en.md).

## 7. What is not provided

- HSM, smart card, hardware-backed Sable keys, Windows Hello/biometric user-presence
  policy, FIDO2/passkey or KMS integration. (A TPM 2.0-sealed **passphrase** option is
  available; it does not perform Sable key operations in hardware.)
- A PKI, key directory, discovery service or automatic trust refresh.
- Signer key revocation lists, expiry, rotation statements or key transparency.
- A recovery service, managed escrow, threshold signatures, automatic share refresh or
  resharing, share revocation, verifiable secret sharing, multi-factor recipient policy
  or an enterprise approval flow. (Offline N-of-K passphrase recovery shares exist; see
  [RECOVERY](RECOVERY.en.md).)
- Automatic scheduled rotation, recovery or backup of `.sdrk` files.
- Any independent audit of these procedures or the implementation.

Those are deliberately outside v2.0 scope. If any of them is required, it should be
treated as a new design item rather than emulated by copying the trust store around.

## 8. What to keep in a runbook

For a deployment that relies on Sable, record at least:

- which key files and fingerprints belong to which role and person;
- where `.sdrk` backups and passphrases are stored and who can restore them;
- the trusted signer list and the channel used to verify each fingerprint;
- who may run `trust add` and `trust remove`, and how those changes are reviewed;
- which old keys must be kept to verify or decrypt existing files;
- whether an offline recovery share set exists, its threshold, where the shares are
  stored and who holds them; re-split after any passphrase change;
- a restore drill and a rotation schedule, even though Sable has no built-in expiry.

See also: [README](../README.md), [SECURITY](../SECURITY.en.md),
[TPM](TPM.en.md), [RECOVERY](RECOVERY.en.md), [THREAT_MODEL](THREAT_MODEL.en.md),
[COMPATIBILITY](COMPATIBILITY.en.md).
