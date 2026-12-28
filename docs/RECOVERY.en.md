# Threshold recovery shares — offline N-of-K passphrase recovery

> [Türkçe](RECOVERY.md) | **English**

**Status:** shipped in **v2.6.0** (Zatanna — Threshold Recovery Release). Beta / Experimental.
No independent audit. Not a recovery service, escrow or key-management standard.

`sable recovery-split` divides an identity **passphrase** into `n` share files so that
any `k` of them (the threshold) reconstruct it, while fewer than `k` shares reveal no
information about the passphrase. `sable recovery-combine` reconstructs the passphrase
from at least `k` shares and verifies it by opening the identity's `.sdrk` file before
writing the recovered passphrase to a private output file.

This is an **offline recovery aid**: you still need the `.sdrk` file and at least `k`
shares. It does not recover a lost `.sdrk`, does not contact a server and does not
bypass Argon2id or the identity file's integrity checks. If you lose the `.sdrk` or
fewer than `k` shares, the identity cannot be recovered.

## Usage

```sh
# Split the passphrase of alice.sdrk into 5 shares with threshold 3
sable recovery-split --key alice.sdrk --passphrase-file pass.txt \
  --shares 5 --threshold 3 --out-dir recovery-shares

# Reconstruct from any 3 shares and verify against the same identity
sable recovery-combine --key alice.sdrk \
  --share recovery-shares/share-1-of-5.sable-recovery \
  --share recovery-shares/share-3-of-5.sable-recovery \
  --share recovery-shares/share-5-of-5.sable-recovery \
  -o recovered-pass.txt
```

The share file names are `share-<index>-of-<n>.sable-recovery`; the command above is
illustrative — use the real share numbers from your directory. Every share file records
the random set identifier and the recipient identifier, so shares from different
`recovery-split` runs or identities are rejected.

Default arguments are `--shares 5 --threshold 3`; both are explicit here for clarity.
`recovery-split` prompts for the identity passphrase when `--passphrase-file` is
omitted (a TPM-sealed passphrase file is accepted). `recovery-combine` requires `--key`
and `--output`; an existing output is not overwritten without `--force`. On Unix the
share files and the recovered passphrase file are written `0600`; on Windows the
temporary file is ACL-restricted where possible before it is renamed into place.

## Design

- **Secret sharing:** Shamir's scheme over GF(256) with the AES polynomial
  (`x^8 + x^4 + x^3 + x + 1`), applied independently to every passphrase byte. Each
  share stores the evaluation point `x` and one byte per passphrase byte. This is a
  standard threshold scheme; the GF(256) arithmetic is implemented in
  [`src/recovery.rs`](../src/recovery.rs) and uses no new dependency.
- **Parameters:** 2–32 shares; threshold between 2 and the number of shares; passphrase
  at least 8 Unicode scalar values and at most 1024 bytes. Fewer than 2 shares or a
  threshold of 1 are rejected: splitting into one share, or making every single share a
  copy of the passphrase, would not be threshold recovery.
- **Metadata:** each file carries a format version, a random 16-byte set identifier,
  the 32-hex-character recipient identifier (public), the share index, threshold, total
  share count, passphrase byte length and the hex-encoded share data. The `recipient`
  field comes from opening the `.sdrk` with the supplied passphrase, so `recovery-split`
  first proves the passphrase is correct.
- **No verifier in shares:** the share files contain **no passphrase hash, checksum or
  key check value**. Adding one would let the holder of a single share mount an offline
  guessing attack and would destroy the information-theoretic secrecy of fewer than `k`
  shares. Consequently, a corrupted or malicious share produces a wrong passphrase
  rather than a precise error; `recovery-combine` detects this by trying to open the
  `.sdrk` and refuses to write the output if the passphrase does not open it.
- **Strict parsing:** unknown or duplicate fields, missing fields, non-canonical
  hex/decimal encodings, wrong versions, out-of-range values, inconsistent lengths,
  a data byte that does not match the share index, trailing data after the end marker
  and files larger than 16 KiB are rejected.
- **Output safety:** share files and the recovered passphrase are written to a private
  temporary file and renamed; a failed combine leaves no output. `recovery-combine`
  refuses an output path that is the identity file or one of the share files.
- **No share refresh:** running `recovery-split` again creates a new set identifier and
  new randomness. There is no proactive refresh, resharing or share revocation within
  an existing set.

## Verification

- **Unit tests** in `src/recovery.rs`: GF(256) multiplication/inverse/distributivity
  checks; split/combine for thresholds 2, 3, 4 and 32 with prefix, suffix, middle and
  all-share subsets; Unicode and 1024-byte passphrases; fewer-than-threshold rejection;
  mixed-set, cross-identity, duplicate-index and tampered-share cases; malformed-file
  rejection.
- **CLI tests** in [`tests/recovery.rs`](../tests/recovery.rs): real `keygen`,
  `encrypt`/`decrypt` and recovery flow; recovered passphrase decrypts a container;
  tampered share, wrong identity, mixed sets, duplicate shares, missing shares, bad
  parameters, unsafe output paths, overwrite and private-permission checks.
- **Independent implementation cross-check:** optional
  [`scripts/check_recovery.py`](../scripts/check_recovery.py) parses the share files and
  performs Lagrange interpolation with a separate Python GF(256) implementation,
  comparing the result with the passphrase and exercising the CLI; it is a
  dual-implementation check, not an audit.
- The feature has **not** had an independent audit or external testing. The GF(256)
  arithmetic and Shamir implementation are in-repo code added in v2.6.0; no constant-time
  or side-channel claim is made, and the share files are not hardware-protected.

## Limits — read this

- **Not a service or escrow.** There is no recovery server, administrator override,
  key custodian, threshold signature, HSM or KMS integration. The shares are files you
  store and distribute yourself.
- **Shares are sensitive.** Any `k` shares are equivalent to the passphrase. A single
  share below the threshold reveals no information about the passphrase under the
  scheme's assumptions, but it is still key material and should be stored separately
  from the others and from the `.sdrk`.
- **The passphrase must still be strong.** Threshold sharing does not increase
  passphrase entropy. A weak passphrase can be guessed from the `.sdrk` regardless of
  recovery shares.
- **Changing the passphrase invalidates shares.** After `sable passwd`, old shares
  reconstruct the old passphrase, which no longer opens the identity; run
  `recovery-split` again.
- **No integrity or verifiability in the scheme.** A tampered share makes recovery fail
  through the `.sdrk` check because it produces a wrong passphrase. There is no way to
  identify which share is bad, and no cheating detection
  or verifiable secret sharing. Use exactly `k` shares or shares you trust; with more
  than `k` shares, every supplied share participates in interpolation.
- **No recovery if you lose too much.** Fewer than `k` shares, a lost or corrupted
  `.sdrk`, or a forgotten passphrase with no share set cannot be recovered. There is no
  backdoor.
- **Shares do not contain the identity file.** Back up the `.sdrk` separately; the
  recovery set is not a backup of it.
- Beta / Experimental; no independent audit. See [KEY_MANAGEMENT](KEY_MANAGEMENT.en.md),
  [SECURITY](../SECURITY.en.md) and [THREAT_MODEL](THREAT_MODEL.en.md).
