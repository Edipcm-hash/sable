# Sable — Architecture and Design

> [Türkçe](ARCHITECTURE.md) | **English**

> Status: v1.9 Format-Frozen, Unaudited (Speedy — Verification & Prototype Release). No independent audit. This document describes the design; it
> should not be read as a security claim. Threats and countermeasures are in
> [THREAT_MODEL.en.md](THREAT_MODEL.en.md).

## 1. Goal and approach

Sable's goal is to encrypt a file to the **recipient's long-term public key** and make it
decryptable only with that recipient's secret key. The "post-quantum" requirement is to
preserve confidentiality even under the assumption that classical cryptography is broken
(including harvest-now-decrypt-later).

Sable combines mature implementations of standard cryptographic primitives; it defines its
own wire format, protocol and key management. The experimental research track is separate
from the production product (see [ROADMAP.en.md](ROADMAP.en.md)).

Why hybrid?

- **X25519** provides classical security; it is mature and fast. It is not protected
  against Shor's algorithm on a quantum computer.
- **ML-KEM-768** (FIPS 203, NIST security category 3) is a lattice-based post-quantum
  KEM.
- The shared secrets of the two are bound to the same key. Confidentiality is intended to
  hold as long as at least one component remains secure; migrating to new post-quantum
  schemes does not sacrifice classical security either. (The hybrid combiner construction
  has not been independently reviewed.)

On the symmetric side, AES-256-GCM and SHA-256/HKDF are used. AES-256 was chosen with a
~128-bit security target under Grover's effect.

## 2. Modules

| Module | Responsibility |
|---|---|
| `src/identity.rs` | X25519 + ML-KEM-768 secret/public key pair; public key text; 16-byte recipient identity and SHA-256 fingerprint; `.sdrk` wrapping with Argon2id + AES-256-GCM |
| `src/container.rs` | Hybrid KEM wrapping, HKDF, 64 KiB chunked AES-256-GCM stream, header encoding/validation, `inspect` |
| `src/signing.rs` | Ed25519 + ML-DSA-65 hybrid signing keys, 64-byte digest signing/verification, `.sigpub` encoding |
| `src/error.rs` | Public error types; authentication errors are returned with a uniform message |
| `src/main.rs` | `keygen`, `encrypt` (`--sign`), `decrypt` (`--from`, `--json`, `--require-signature`), `inspect`, `identity` commands; output via temporary file + rename (existing output is moved to a backup name on the `--force` path and restored if publish fails); password reading |
| `tests/roundtrip.rs` | End-to-end, chunk boundary, corruption, wrong key and format rejection tests |
| `tests/signing.rs` | v2 signed container round-trip, boundary sizes, signature/footer corruption and rejection tests |
| `tests/cli.rs` | Process-level CLI tests against the real binary |

The library contains `#![forbid(unsafe_code)]`. The main libraries used for cryptographic
operations: `ml-kem 0.3.8` (RustCrypto, `zeroize` feature enabled), `ml-dsa 0.1.3`
(RustCrypto, `zeroize`), `ed25519-dalek 3.0.0`, `x25519-dalek 3.0.0` (both
`curve25519-dalek 5.1.0`), `aes-gcm 0.10.3`, `hkdf 0.13.0`, `sha2 0.11.3`,
`argon2 0.5.3`. Versions are pinned in `Cargo.lock`. The `ml-dsa` README states that no
independent audit has been performed.

## 3. Key hierarchy

```text
Identity
├── X25519 secret key (32 B)  ── public key (32 B)
├── ML-KEM-768 decapsulation key (dk, 2400 B) ── encapsulation key (ek, 1184 B)
├── [v2] Ed25519 secret seed (32 B) ── public key (32 B)
└── [v2] ML-DSA-65 secret seed (32 B) ── public key (1952 B)

RecipientPublic = X25519_pk (32 B) || ML-KEM-768_ek (1184 B)   = 1216 B
recipient_id    = SHA-256("sable/v1/recipient-id" || RecipientPublic)[0..16]
fingerprint     = SHA-256("sable/v1/identity-fingerprint" || RecipientPublic)

SignerPublic    = Ed25519_pk (32 B) || ML-DSA-65_pk (1952 B)   = 1984 B
signer_fingerprint = SHA-256("sable/v1/signer-fingerprint" || SignerPublic)

Per file:
  file_id  (16 B, random)        nonce_prefix (8 B, random)
  CEK      (32 B, random)        ← content encryption key
  Per recipient:
    ephemeral X25519 key pair
    ML-KEM-768 encapsulation → ss_ml (32 B)
    ss_x = X25519(eph_sk, recipient_pk) (32 B)
    KEK  = HKDF-SHA-256(salt=file_id,
                        ikm=ss_x||ss_ml||eph_pk||mlkem_ct||recipient_pk||recipient_ek,
                        info="sable/v1/hkdf..." (v1) or "sable/v2/hkdf..." (v2))[0..32]
    wrapped_CEK = AES-256-GCM(KEK, wrap_nonce, CEK, aad=wrap_aad)
```

`wrap_aad` = fixed header (39 B) || recipient_id (16 B) || eph_pk (32 B) ||
`mlkem_ct` (1088 B) || `wrap_nonce` (12 B). Detailed wire format: [FORMAT.en.md](FORMAT.en.md).

The `.sdrk` secret key file does not keep the password in the clear: the password + a
16-byte salt derive a 32-byte key with Argon2id (default 19 MiB, t=2, p=1); the secret key
block (2432 B in v1, 2496 B in v2) is sealed with AES-256-GCM, with the header as AAD. In
addition to encryption keys, the v2 block carries the Ed25519 and ML-DSA-65 seeds
(32+32 B); the expanded ML-DSA secret key is derived from the seed. Losing the password
for this file means data loss. v1 identity files are readable (they have no signing key).

## 4. Flows

### 4.1 Key generation (`keygen`)

1. Using `OsRng`, X25519 + ML-KEM-768 encryption key pairs **and** Ed25519 +
   ML-DSA-65 signing key pairs are generated (v2 identity).
2. `.sdrpub` (1216 B) and `.sigpub` (1984 B) public key files are written; the secret
   identity (v2 `.sdrk`, 2562 B) is wrapped and written via a temporary file. If writing
   the secret file fails, the public files are removed.
3. The user is shown the recipient identity, encryption fingerprint and signing
   fingerprint. Both fingerprints must be verified over a trusted channel; otherwise,
   key substitution is possible.

### 4.2 Encryption (`encrypt` / `encrypt_with_rng`)

1. Recipient count is validated as 1..=1024; the same `recipient_id` cannot be given
   twice.
2. `file_id`, `nonce_prefix` and `CEK` are generated randomly. The fixed header is built.
3. For each recipient, a fresh ephemeral X25519 key and an ML-KEM encapsulation are
   performed; the two shared secrets (and common context) are converted into a 32-byte KEK
   with HKDF; the CEK is wrapped with AES-256-GCM. The recipient entry is added to the
   header.
4. The full header (fixed part + all recipient entries) is written to the output. Version
   1 is used if there is no signature and version 2 if there is one; HKDF info and chunk
   AAD select the v1/v2 domain name according to the version.
5. Input is read in 64 KiB chunks. For each chunk:
   `nonce = nonce_prefix (8 B) || counter (4 B, big-endian)`,
   `aad = full_header || "sable/v1/chunk" or "sable/v2/chunk" || counter || final flag`.
   Ciphertext is written as `u32 length | u8 final flag | ct+tag`.
6. An empty file is a single final chunk (0-byte plaintext + GCM tag).
7. **If signed:** a SHA-512 stream over the header and all chunk frames computes
   `digest = SHA-512("sable/v2/signature" || container_prefix || footer_prefix)`.
   The 64-byte `digest` is signed separately with Ed25519 and ML-DSA-65; public keys +
   signatures are written as a 5365-byte footer. Details:
   [FORMAT.en.md](FORMAT.en.md) §3.6. The signature is computed over the encrypted container
   with encrypt-then-sign logic; it covers the header and all chunk frames.

The buffer is 64 KiB; the whole file is not read into memory. Output is written to a
temporary file in the CLI and moved to the target name only if the operation completes
successfully.

### 4.3 Decryption (`decrypt`)

1. The header is read with a bounded length; magic, version, suite, chunk size, reserved
   byte and recipient count are validated. An unsupported version/suite is explicitly
   rejected.
2. For each recipient entry matching the identity's `recipient_id`, unwrapping is
   attempted. If there is no match or none unwrap, a generic `Authentication` error is
   returned.
3. Chunks are read in order: flag/length are validated, nonce and AAD are reconstructed,
   and the chunk is decrypted with AES-GCM. Non-final chunks must be exactly 64 KiB.
4. After the final chunk flag, v1 expects EOF. In v2 the 5365-byte signature footer is
   read; magic/version/suite are validated, and both the Ed25519 and ML-DSA-65 signatures
   are verified over the computed SHA-512 digest. A missing footer returns `Format`, an
   unknown footer version/suite returns `Unsupported`, and a signature/public key failure
   returns `Signature`. Extra bytes after the footer cause an error.
5. Plaintext chunks are written to `output`. A chunk is written after it is verified; if a
   later chunk is corrupt, earlier chunks may already have been written. The CLI therefore
   writes output to a temporary file and publishes it only if the whole operation succeeds.
   Library users must follow the same rule. For this reason, v2 signature verification is
   also performed before `decrypt` returns; an invalid signature produces
   `Error::Signature` and the output must not be published.

## 5. Design rationale and security invariants

| Decision | Rationale |
|---|---|
| Hybrid KEM (X25519 + ML-KEM-768) | Confidentiality if at least one of the classical and post-quantum assumptions holds; the standard approach for a transition period (like TLS hybrids) |
| Hybrid sender signature (Ed25519 + ML-DSA-65) | Origin authentication if at least one of the classical or post-quantum signature assumptions holds; `ml-dsa` has not been independently audited |
| v2 signature footer (encrypt-then-sign) | The signature binds the header + recipient entries + all encrypted chunks and the signature public keys with a SHA-512 transcript; content is first integrity-protected with AEAD |
| Fresh CEK per file | The content key is random per file; one file's key does not affect another |
| Per-chunk AEAD + counter | Bounded memory for large files; prevents reordering/replay/truncation attacks with the counter + final flag |
| Entire header in AAD | The recipient list, parameters, file_id and wrapped CEK cannot be altered afterward |
| Wrapping AAD covers all fields of the recipient entry | Recipient identity, ephemeral key, KEM ciphertext and nonce cannot be changed |
| Rejecting an unsupported version/suite | No silent downgrade; separate identifiers for future agility |
| Hard upper bounds (recipients ≤ 1024, chunk ≤ 64 KiB+16) | Limit memory consumption from malformed/adversarial data |
| Generic error messages | Do not leak which recipient/field failed |
| `zeroize` | Zero buffers such as secret keys, shared secrets and CEK on drop/after use |
| Page-aligned locked buffers | Best-effort `mlock`/`VirtualLock` for short-lived chunk plaintext and identity-secret serialization; if locking is refused, the buffer is still zeroized |
| `#![forbid(unsafe_code)]` | Prevent memory safety bugs at the source-language level |
| No custom primitives | Avoid the risk of designs that have not undergone independent cryptanalysis |

### Security invariants (what the implementation must protect)

- The same nonce is never used twice with the same CEK: the counter increments for each
  chunk, a fresh CEK is generated per file, and the nonce prefix is random. Counter
  overflow returns an error.
- Recipient entries only produce wrappings that open under their own AAD; moving one
  recipient's wrapping to another recipient causes verification to fail.
- If authentication fails, output does not become permanent (CLI).
- In a v2 signed container, success is not returned until **both** the Ed25519 **and**
  ML-DSA-65 signatures are verified. The signature covers the header, recipient entries,
  all chunk frames and the public-key part of the footer. v1 is accepted as unsigned; if
  `--from` is given, unsigned or a different signer is rejected.
- The embedded signature public key alone is not an identity assurance: the user must
  verify the `.sigpub` file by fingerprint or pin it with `--from`. The v2 footer is
  outside AEAD; its authenticity comes only from signature verification.
- Secret material is not written to error messages, stdout or debug output (`Identity`
  and `RecipientPublic` `Debug` output is limited).

## 6. Deliberately out of scope — v1.9 Format-Frozen, Unaudited (Speedy — Verification & Prototype Release)

- Mandatory sender signatures, PKI/trust anchor, key ownership, revocation/rotation and
  freshness against signature replay (nonce/timestamp). v2 offers optional signing;
  unsigned v1 is accepted, and `--from` enforces a signature only if the user wishes it.
- Metadata privacy and hiding size with padding.
- Key exchange protocol, server, multi-user access management, key rotation, revocation,
  recovery, HSM/TPM integration.
- Forward secrecy (protection of past files if the recipient's long-term key is
  compromised), post-compromise security.
- Side-channel hardening (masking, constant-time evidence) and full memory-lock
  coverage (long-lived key objects, core dumps, hibernation) are out of scope; only
  short-lived buffers receive best-effort `mlock`/`VirtualLock`.
- Official FIPS 203/204 certification/full ACVP compliance, independent audit, format
  stability.
- Authorization beyond user authentication, multi-party policy.

Detailed threat list and residual risks: [THREAT_MODEL.en.md](THREAT_MODEL.en.md).

## 7. Current state

- Build: `cargo build --offline` — successful (with `scripts/build.ps1` in this environment).
- Tests: **38 tests on Windows and 39 on Unix** pass (12 unit, 5 ACVP vectors, 4 CLI, 2
  robustness, 9 end-to-end, 3 signed container, 1 deterministic known-answer, 1 JSON
  contract, 1 documentation; one Unix-only file permission test). `cargo clippy --all-targets -- -D warnings`
  and `cargo fmt --check` are clean.
- Validation: `tests/acvp.rs` **115 cases** for ML-KEM-768 and ML-DSA-65 with NIST
  ACVP-Server vectors; `tests/robustness.rs` mutation/random input and public key text
  tests; v1.2 added `tests/primitive_vectors.rs` (RFC 5869 HKDF-SHA-256, RFC 7748
  X25519, RFC 8032 Ed25519, RFC 9106 Argon2id, NIST AES-256-GCM vectors),
  `tests/truncation_matrix.rs` and `tests/guards.rs`; `fuzz/` targets `inspect`,
  `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations` (XOR mutations
  over a valid signed container); CI
  `.github/workflows/ci.yml`; `tests/known_answer.rs` fixed deterministic container/AEAD
  golden digests.
- Memory/hardening: `src/mem.rs` page-aligned `LockedBytes<N>` (`mlock`/`VirtualLock`,
  still zeroized if locking is refused); the 64 KiB `LockedBuffer` holds chunk plaintext
  or identity-secret serialization, while `LockedKey` (4 KiB usable payload) holds
  transient CEK and KEK material; `examples/timing_probe.rs` exploratory DudeCT probe
  (not a constant-time proof).
- Performance: AES-256-GCM chunk encryption/decryption is in-place and reuses a
  per-chunk ciphertext buffer; `examples/transform_bench.rs` provides an in-memory
  throughput probe (approximate numbers in the release notes; a noisy smoke test).
- Usability: `sable inspect <file> --json` writes the header summary as stable JSON
  fields; `signature_verified` is `null` because inspect does not verify signatures
  (use `verify --json` / `decrypt --json` for a verified result).
- Evaluation: `scripts/test_me.py` (Test Me v10) runs a black-box smoke in a temporary
  folder with synthetic data (86 checks); `docs/TEST_ME.en.md` is the L0–L7 roadmap for external
  evaluators; CI also runs this smoke script. Release notes are collected in
  `release-notes/`.
- Automation: `sable verify <file> --json`, `sable identity <key> --json` and (v1.2)
  `sable decrypt <file> --json` write stable JSON on success; failures go to stderr
  with a non-zero exit and no success JSON.
- Signature verification: `sable verify <file> [--from <sigpub>]` verifies a v2
  signature without decrypting or a passphrase; prints the signer fingerprint, pins
  the expected key with `--from`, and rejects v1/corrupt/truncated containers.
- Supply chain: `scripts/generate_sbom.py` generates a CycloneDX 1.5 SBOM from Cargo
  metadata (`sbom.cdx.json`); `cargo deny check` with `deny.toml` covers advisories,
  licenses, bans and sources in CI. `scripts/check_reproducible.py` compares two
  release builds with path remapping and `SOURCE_DATE_EPOCH=0`; a separate CI
  `reproducible` job runs it (a controlled-environment check, not a cross-environment
  guarantee). Documentation is provided in English/Turkish pairs with language
  switches at the top of each page. `scripts/validate_sbom.py` checks structural SBOM
  consistency;
  `scripts/package_release.py` produces a release archive, `RELEASE_MANIFEST.json`
  and `SHA256SUMS`. Artifacts are attached to the GitHub release; there is no code
  signing or SLSA provenance. See [RELEASE_PROCESS.en.md](RELEASE_PROCESS.en.md).
  Sable Lab lives in the separate
  [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab) repository; this
  repository's CI does not run Lab tests.
- Manual CLI smoke test: identity generation (v2 + `.sigpub`), two-recipient encryption,
  signed v2 encryption, signature verification/wrong-sender rejection with `--from`,
  wrong password/key rejection, header/body/signature corruption rejection, output
  overwrite protection.
- Next steps: [ROADMAP.en.md](ROADMAP.en.md).
