# TPM 2.0-sealed passphrase — optional hardware-bound protection

> [Türkçe](TPM.md) | **English**

**Status:** current development build after v2.2.0 (Windows and Linux; not in the
published v2.2.0 artifacts). Beta / Experimental. No independent audit. Uses the
third-party `hardwareseal` 0.1.1 crate (Apache-2.0) for TPM 2.0 sealing.

`sable tpm-seal` seals a Sable identity **passphrase** to the local TPM 2.0 and writes
a small text file. That file is accepted anywhere Sable accepts `--passphrase-file`
(decryption, signing, rekey, `passwd`, age/OpenPGP decryption) and is unsealed on use.
The `.sdrk` format and all Sable cryptography are unchanged. This is a machine-bound
secret store, **not** hardware-backed Sable keys: X25519, ML-KEM-768, Ed25519 and
ML-DSA-65 operations still happen in software after the passphrase is unsealed.

```sh
# Seal an identity passphrase (after verifying it opens alice.sdrk)
sable tpm-seal --key alice.sdrk --passphrase-file pass.txt -o alice.sdrk.tpm

# Use the sealed file exactly like a passphrase file
sable decrypt report.sdr --key alice.sdrk --passphrase-file alice.sdrk.tpm -o report.txt
sable sign report.txt --key alice.sdrk --passphrase-file alice.sdrk.tpm -o report.sdr

# After sable passwd, the old TPM file is stale; re-seal the new passphrase
sable passwd --key alice.sdrk --old-passphrase-file alice.sdrk.tpm \
  --new-passphrase-file new.txt
sable tpm-seal --key alice.sdrk --passphrase-file new.txt -o alice.sdrk.tpm --force
```

`tpm-seal` prompts for the existing passphrase when `--passphrase-file` is omitted.
Without `-o`, output is `<key>.tpm`; existing output requires `--force`. On Unix the
file is written `0600`; on Windows the temporary file is ACL-hardened where possible
and `--passphrase-file` enforces the same private permissions/DACL rules as ordinary
passphrase files. The sealed file carries a label derived from the identity's
recipient ID (`sable-passphrase-<recipient-id>`), a format version, the hardware
policy and the Base64 TPM envelope. Unknown fields, wrong versions/policies,
non-canonical Base64, duplicate fields and malformed envelopes are rejected; the
passphrase is at most **64 bytes** (the hardware-sealing limit) and longer
passphrases are rejected instead of truncated.

## Verified on real hardware (local, not CI)

On a Windows machine with TPM 2.0 present and ready, [`scripts/check_tpm.py`](../scripts/check_tpm.py)
passed **12/12** checks:

- `tpm-seal` writes the sealed file, and `decrypt` opens a real Sable container with
  the TPM-sealed passphrase instead of the plain passphrase;
- the plain passphrase still works (sanity), and a **tampered** TPM file is rejected
  with no output;
- Alice's TPM file does not open Bob's container;
- `sable passwd` accepts the TPM-sealed file as the old passphrase, after which the old
  TPM file is rejected and the re-sealed file opens the container again.

Unit tests in `src/tpm.rs` cover label/marker validation and strict parsing of the
sealed-passphrase file without requiring hardware. The hardware script prints `SKIP`
and exits 0 when no usable TPM is present (pass `--require-tpm` to make that a
failure). GitHub-hosted CI runners generally have no TPM, so the hardware path is
verified locally rather than in the blocking CI matrix.

```sh
python scripts/check_tpm.py --sable target/debug/sable.exe
```

## Security model and limits

- **Hardware possession is sufficient.** The sealed file uses `AccessPolicy::None`:
  any process that can use the same TPM 2.0 and label can unseal it. There is **no**
  PIN, Windows Hello/biometric prompt, user-presence check or PCR policy. It does not
  protect against malware, root/admin, a keylogger, or code running as the same user.
- **Machine-bound, not portable.** Moving the file to another machine or clearing/
  replacing the TPM makes it unopenable. The TPM file is **not a backup** and does not
  recover a forgotten passphrase; keep the original passphrase in a separate trusted
  place. If the TPM or the file is lost, the `.sdrk` still needs its passphrase.
- **The passphrase is in memory while in use.** Sable's page locking/zeroization is
  best effort; OS swap, hibernation, crash dumps and debugging remain outside its
  control.
- **No hardware-backed Sable keys, KMS, HSM, ssh-agent, FIDO2 or smartcard.** The
  TPM does not perform X25519/ML-KEM/ML-DSA or Ed25519 operations and there is no
  remote attestation. Those remain separate, unimplemented items.
- **Third-party code.** `hardwareseal` 0.1.1 is unaudited and pins an older RustCrypto
  generation alongside Sable's current stack; `deny.toml` records the duplicate-version
  exceptions. Sable builds the TPM path only on Windows and Linux; other platforms
  report that TPM 2.0 is unsupported. Linux uses `/dev/tpmrm0` and was not tested in
  this environment.
- No KMS/HSM, no `v3` metadata privacy, no independent audit or production claim.
  Beta / Experimental. See [KEY_MANAGEMENT](KEY_MANAGEMENT.en.md),
  [THREAT_MODEL](THREAT_MODEL.en.md) and [STATUS](STATUS.en.md).
