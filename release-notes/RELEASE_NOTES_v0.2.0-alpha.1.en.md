# Sable v0.2.0-alpha.1 (Samurai Jack) — ALPHA release notes

> [Türkçe](RELEASE_NOTES_v0.2.0-alpha.1.md) | **English**

**Date:** 20 December 2026
**Tag:** `v0.2.0-alpha.1`
**Status:** **ALPHA — experimental, no independent audit, do not use in production.**

v0.2 brings two independent developments together:

1. **Production Sable:** optional **Ed25519 + ML-DSA-65 hybrid sender signature**
   (v2 container and v2 identity), the `--sign` / `--from` CLI flow.
2. **Sable Lab:** **SL-128 v0.2** — the fix for the round-constant repetition found in
   v0.1, new KATs, and v0.2 measurements.

This release is also an engineering/learning project. No component has undergone an
independent security audit. Do not protect real secrets with this tool.

## 1. Sable — hybrid sender signature (v2)

### 1.1 What is being added?

Sable v0.1 provided confidentiality for the recipient; there was **no sender
authentication**. Anyone who knew the recipient's public key could produce a file that the
recipient could decrypt. In v0.2:

- `sable encrypt ... --sign alice.sdrk` → produces a **v2 signed container**.
- The sender signs the entire encrypted container with a hybrid **Ed25519 (RFC 8032)** and
  **ML-DSA-65 (FIPS 204)** signature.
- The recipient verifies the signature while decrypting; if `--from alice.sigpub` is given,
  it **requires the expected sender's signature public key**. If it is not given, the
  signature is verified and the fingerprint is printed, but determining who owns the key is
  left to the user's verification/`--from`.
- Unsigned **v1 containers** and old **v1 identity files** remain readable.

### 1.2 v2 container format (summary)

The v1 header and 64 KiB chunked AES-256-GCM stream are preserved; the header becomes
`version=2`. Immediately after the last chunk frame comes a fixed **5365-byte signature
footer**:

| Field | Size |
|---|---:|
| magic `SBSL` (4 B) + footer version u16=1 + signature suite u16=1 | 8 B |
| `ed25519_pk` | 32 B |
| `ml_dsa_65_pk` | 1952 B |
| `ed25519_sig` | 64 B |
| `ml_dsa_65_sig` | 3309 B |

The signed digest:

```text
digest = SHA-512( "sable/v2/signature"
                  || all header and chunk frames (including the last chunk)
                  || footer bytes 0..1992 (magic..ml_dsa_65_pk) )
```

The 64-byte `digest` is signed/verified with both algorithms; **if either is invalid, the
container is rejected** (`Error::Signature`). v2 keeps `version=2` in the header; the v2
chunk AAD uses `sable/v2/chunk`, and the HKDF info uses `sable/v2/hkdf-hybrid-kem-to-kek`.
For v1, the old domain names and format are preserved exactly. Detailed wire format:
[docs/FORMAT.en.md](../docs/FORMAT.en.md) §3.6.

The footer is outside AEAD; its trustworthiness comes from signature verification.
`decrypt` verifies the signature after writing the plaintext chunk by chunk; therefore a
library caller must not publish partial output on error. The CLI keeps the output in a
temporary file and moves it to the target only if the entire operation succeeds.

### 1.3 Identity v2 and `.sigpub`

`keygen` now, for every new identity:

- `.sdrk` — **v2 identity**: carries Ed25519 and ML-DSA-65 **seeds** (32+32 B) in addition
  to the X25519 + ML-KEM-768 secret keys; 2496 B secret block in total, 2562 B file. The
  Argon2id + AES-256-GCM wrapping and v1/v2 reading stay the same.
- `.sdrpub` — the unchanged v1 encryption public key (1216 B); v1 files are still valid.
- `.sigpub` — the new sender signature public key: `sable-sign-pub-v1:<hex>`, 1984 B
  (`ed25519_pk || ml_dsa_65_pk`). Fingerprint:
  `SHA-256("sable/v1/signer-fingerprint" || 1984 B)`.

`--signer-public-out <FILE>` changes the `.sigpub` path; the default is derived from the
`.sdrpub` path with the `.sigpub` extension. New commands/options:

```powershell
# v2 signed output (the password unlocks the secret key; --passphrase-file for automation)
sable encrypt belge.txt --to bob.sdrpub --sign alice.sdrk -o belge.imzali.sdr

# verify the signature; require the expected sender's .sigpub file
sable decrypt belge.imzali.sdr --key bob.sdrk --from alice.sigpub

# show the fingerprint of the signature public key
sable identity alice.sigpub
```

On a signed file matching `--from`, the `decrypt` output writes "Sender signature verified
(Ed25519 + ML-DSA-65)" and the fingerprint. If `--from` is not given, it shows the
fingerprint with the message "Signature is valid ... but the sender key was not pinned";
for an unsigned v1 file it prints the warning "Container is unsigned
(sender not verified)". `--from` rejects an unsigned file or one signed by a different
signer; in that case no output file is created. `inspect` reads only the header and does
not verify the signature.

### 1.4 Dependencies and warnings

- New dependencies: **`ml-dsa 0.1.3`** (RustCrypto; `alloc`, `getrandom`, `zeroize`
  features) and **`ed25519-dalek 2.2.0`**. `Cargo.lock` is pinned.
- The `ml-dsa` README explicitly states that the library **has not been independently
  audited**; the same is true for `ml-kem`. Our hybrid signature combination, transcript
  domain name, and footer format have not undergone independent cryptographic review;
  this is a defense-in-depth goal, not a security claim.
- The signature is **optional**: if `--sign` is not used, an unsigned v1 file is produced.
  An attacker can continue to produce new unsigned v1 files for a recipient public key
  they know. A recipient who really wants sender authentication **must use `--from` or
  compare the signature fingerprint over a trusted channel**.
- An embedded signature key says "this file was signed by this key"; it does not say
  "this key belongs to Alice". Sable provides no PKI, key ownership, revocation/rotation,
  or freshness (timestamp). The same signed file can be replayed.
- Reading v1 containers is intentional backward compatibility; since v1 is unsigned, it
  is rejected with `--from`. A signature key cannot be derived from old v1 identities; a
  new v2 identity must be generated. v1/v2 formats do not guarantee stability before 1.0.
- `--passphrase-file` (on the encryption side) can only be used with `--sign`.

### 1.5 Test and verification status (production)

| Check | Result |
|---|---|
| Production Rust tests | **24/24** (7 unit, 9 end-to-end, 3 signed container, 4 CLI, 1 documentation) |
| New signature tests | round-trip, empty/1 B/64 KiB boundaries, two recipients, empty file, separate corruption of each of the two signatures, footer magic/version/suite, truncation, appending at the end, `--from` wrong/missing |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| Independent verification agent | [independent-verification-v0.2.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.2.en.md) |
| v1 compatibility | old v1 containers and v1 identity files are covered by tests |

The independent verification report was added before the release; it contains its
findings and remaining risks. The report saying PASS is not a security proof.

### 1.6 Still not done (production)

- No independent cryptographic/code review, fuzzing (`cargo-fuzz`), side-channel/timing
  measurement, official FIPS 203/204 KAT/ACVP compliance, SBOM/`cargo audit`, reproducible
  build, or signed release.
- No key ownership/PKI, revocation, rotation, multi-signature, or signature freshness for
  the ML-DSA signature. `inspect` does not verify the signature.
- No metadata privacy, forward secrecy, memory locking (mlock/VirtualLock), Windows
  ACL/DPAPI/TPM/HSM integration, password policy, or large-file performance optimizations
  in this release.
- The license has still not been determined (`publish = false`).

## 2. Sable Lab — SL-128 v0.2

Detailed note: [lab/docs/ANALYSIS_v0.2.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/ANALYSIS_v0.2.en.md). Production
Sable is independent of this code and does not use this primitive.

### 2.1 The only design change: fixing the RC repetition

In v0.1, 67 of the 68 round constants were unique; there was a repetition
**`RC(4)=RC(39)=0x0747f649`**. In v0.2 the RC generator was switched to a SplitMix64-based
finalizer:

```text
z0 = ((KS_XOR<<32) | GOLDEN) XOR n
z1 = (z0 XOR (z0>>30)) * C1 mod 2^64
z2 = (z1 XOR (z1>>27)) * C2 mod 2^64
z_low/high = low32(z2 XOR (z2>>31)) / high32(...)
RC(n) = low32 XOR high32
C1 = 0xBF58476D1CE4E5B9, C2 = 0x94D049BB133111EB
```

- All 68/68 constants are unique, none is zero, `RC(4)≠RC(39)`; verified by the Rust unit
  test and `key_schedule_probe.py`.
- Block 128 bits, key 256 bits, 32 rounds, 4-branch Type-2 GFN, two-lane ARX F,
  `key_mix_pass`, and whitening are **unchanged**. New KAT file for v0.2:
  `lab/vectors/sl128_v0.2.txt` (9 vectors); Rust and independent Python verify 9/9. The
  v0.1 KAT file remains in the archive; the v0.2 reference does not validate the old
  values.
- This change alters all round keys and ciphertexts; **all numerical analysis results from
  v0.1 do not carry over to v0.2**. `ANALYSIS.md` was marked as a v0.1 historical record.

### 2.2 Measurements re-run in v0.2 (summary)

| Experiment | v0.2 result |
|---|---|
| `survey` plaintext avalanche (32 keys/blocks) | **64.232/128** (min 63.195, max 65.109, std 0.459) |
| `survey` key avalanche (8 keys/blocks) | **63.834/128** (63.207–64.348) |
| bit effect matrix (64 blocks, 16384 cells) | mean **0.4999**, std 0.0625, min 0.2656, max 0.7500; <0.40: 864, >0.60: 803 |
| round average | 1→8.497, 2→23.981, 3→40.001, 4→55.396, 5→63.313, 32→64.232 |
| F probe (6000 samples/difference) | `Δx=0x80000000 → 0x80c488c0`, p̂ 0.00617–0.00950; F non-injective |
| CASCADA 2-round targeted search | candidate weight estimate **7**; `ch_model.error()≈8.3985`; not shown to be optimal |
| `verify_trail.py` | 705/100000≈0.00705 (random keys 0.00700–0.00765; model 2^-7≈0.00781) |
| linear (F N=200k; full cipher N=100k, 2–8 rounds) | F max |corr| 0.00834; full cipher max 0.01296; no |corr|>0.02 |
| integral (16/20-bit, 1–10 rounds) | non-constant balanced words only in rounds 1–4; none in rounds 5–10 |
| RX (1–3 rounds, α=0) | no signal in this sample |
| related-key rotation (1–2 rounds) | no signal; 34 blocks unique across 6 special keys |
| key_mix_pass invertibility | 2000/2000 |
| Rust lab tests | **14/14** (7 unit + 7 integration) |
| Rust lab clippy/fmt | clean |

### 2.3 Not done in v0.2 / honest limitations

- For v0.2, 3+ round CASCADA searches, all-input optimal searches, multi-bit
  linear/linear hull/zero-correlation, boomerang, DL, division-property/MP, and CASCADA
  related-key SMT were **not redone**.
- The 3-round candidate found in v0.1 (weight estimate 26.313) gave 0 matches in 2^32
  samples with `trail_verify` and could not be verified; it is a v0.1 candidate, not a
  v0.2 result.
- No statistical test, absence of nonzero correlations, or "good avalanche" is a security
  proof. SL-128 v0.2 is also experimental, non-production, and has no independent audit.

## 3. Upgrade and compatibility

- **v1 containers** produced with v0.1.0-alpha.1 are read by v0.2; encryption to v1
  recipient public keys can still be done unchanged.
- v1 **identity files** can be opened; since they contain no signature key, they cannot be
  used for `--sign`. Generate a new v2 identity with `keygen` (with a new `.sigpub` file).
- Use `--sign` to produce a signed container; use `--from` to pin the sender. Remember that
  unsigned files are accepted; only `--from` or trusted fingerprint verification provides
  sender assurance.
- v0.2's SL-128 v0.2 is not compatible with the v0.1 KAT values (the RC generator was
  deliberately changed). The old KAT file is preserved in the archive.

## 4. Quick start

```powershell
# New v2 identity: alice.sdrk (secret), alice.sdrpub (encryption), alice.sigpub (signature)
target\release\sable.exe keygen --out alice.sdrk

# Encryption (unsigned v1) or signed (v2)
target\release\sable.exe encrypt belge.txt --to bob.sdrpub
target\release\sable.exe encrypt belge.txt --to bob.sdrpub --sign alice.sdrk -o belge.imzali.sdr

# Decryption: the signature is verified automatically; --from to pin the sender
target\release\sable.exe decrypt belge.imzali.sdr --key bob.sdrk --from alice.sigpub
target\release\sable.exe inspect belge.imzali.sdr

# New SL-128 v0.2 KAT
cd lab\sl128
cargo test --offline --quiet
cd ..\..
python lab\reference\sl128_ref.py
```

Test and lint commands: `.\scripts\build.ps1 test --offline --quiet`,
`.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings`,
`cargo fmt --check`; for the lab, `cargo test --offline --quiet` and
`cargo clippy --offline --all-targets -- -D warnings`.

## 5. References and documentation

- [README.md](../README.md), [docs/FORMAT.en.md](../docs/FORMAT.en.md),
  [docs/ARCHITECTURE.en.md](../docs/ARCHITECTURE.en.md), [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md),
  [docs/ROADMAP.en.md](../docs/ROADMAP.en.md), [SECURITY.en.md](../SECURITY.en.md),
  [Changelog (English)](../CHANGELOG.md#english).
- [lab/docs/ANALYSIS_v0.2.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/ANALYSIS_v0.2.en.md),
  [lab/docs/DESIGN.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/DESIGN.en.md), [lab/README.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/README.en.md).
- Independent verification: [lab/docs/research/independent-verification.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification.en.md)
  (v0.1) and [independent-verification-v0.2.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.2.en.md)
  (v0.2).
- ML-DSA: [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final), RustCrypto
  [`ml-dsa`](https://crates.io/crates/ml-dsa) 0.1.3; Ed25519: RFC 8032
  (`ed25519-dalek` 2.2.0). These libraries have no independent audit.

**This software is provided as is; no express or implied warranty is given. To report
bugs privately, see [SECURITY.en.md](../SECURITY.en.md).**
