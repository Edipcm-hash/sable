# Sable threat model for OSS Scanner

Sable is an open-source, local-first file-encryption CLI and library in Rust
(`sable-cli` crate, `sable` binary), currently **v2.6.0 Beta / Experimental**. It has no
independent security audit yet and explicitly does not claim production security.

The audit target is the **production code in `src/` and the shipped scripts**
(`install.sh`, `install.ps1`) at `main` (or the v2.6.0 tag, commit
`03e8a2971e33d540598ac94e79be2feabc9cfacc`). OSS Scanner reports are unvalidated
model output; this file tells you what matters, how we rate it, and what is a
documented non-claim rather than a vulnerability.

## What this project does and where untrusted input enters

Sable encrypts files for one or more recipients with hybrid X25519 + ML-KEM-768 key
encapsulation and AES-256-GCM (64 KiB authenticated chunks), can add a hybrid
Ed25519 + ML-DSA-65 sender signature to the same v2 container, and reads/writes a
number of untrusted formats. **Treat every input file as attacker-controlled.** In
particular:

- Sable **v1/v2 containers**, binary or ASCII-armored (`SABLE MESSAGE`), including
  their headers, recipient blocks, chunk streams and signature footers.
- **`.sdrk` identity files**, `.sdrpub` public keys and `.sigpub` signing public keys,
  plus the local trust store and fingerprints.
- **Recovery-share files** (`recovery-combine`), **TPM-sealed passphrase files**
  (`tpm-seal` / unseal), passphrase files and key files.
- **age v1 files** (X25519, scrypt, ssh-ed25519, ASCII armor) and **OpenPGP
  messages/certificates/secret keys** (SEIPD v1, SKESK v4, signed/clearsigned/detached
  signatures) processed by the age and OpenPGP bridges.
- **SSH public keys** used with `-R` / `--ssh-key` (classical X25519-SSH only).
- CLI arguments and environment (temporary directory, paths, `--json` output), and
  file-system paths around temporary files/rename and output permissions.

There are **no network calls at runtime and no telemetry**. The realistic attacker is
a malicious remote sender, a malicious file, or a compromised storage/transport path;
we also care about a local unprivileged user on a shared machine and about a malicious
public key / certificate supplied for verification.

## Components that matter most

1. **Hybrid KEM combiner and key schedule** (`src/container.rs`): X25519 + ML-KEM-768
   encapsulation, HKDF IKM order and info strings, `salt = file_id`, transcript/public
   key inclusion, domain separation, per-chunk key/nonce derivation, AAD binding.
2. **Hybrid signatures** (`src/signing.rs`): Ed25519 + ML-DSA-65 composition, hedged
   ML-DSA, signature footer encoding/parsing, binding to header/content, verification
   before plaintext is written.
3. **Identity seal and passphrase handling** (`src/identity.rs`, `src/main.rs`):
   Argon2id parameters, AES-256-GCM wrapping of `.sdrk`, passphrase verification,
   constant-time comparisons, owner-only file/ACL handling.
4. **Parsers of untrusted formats**: container/armor (`src/container.rs`,
   `src/armor.rs`), recovery shares (`src/recovery.rs`), age (`src/age.rs`), OpenPGP and
   signatures (`src/openpgp.rs`), SSH keys (`src/ssh.rs`). Look for panics/aborts,
   unbounded allocation, length/offset handling, duplicate/ambiguous fields and
   acceptance of malformed data.
5. **Key management special paths**: passwd/rekey, backup/rename, local trust store,
   `--from` verification and fingerprint pinning, TPM sealing (`src/tpm.rs`),
   GF(256) Shamir threshold recovery (`src/recovery.rs`).
6. **Bridge boundaries**: age and OpenPGP are classical-only by design; check that
   claims/warnings and the code agree (e.g. a malformed or mismatched file must not be
   accepted as verified).

## What we would most like reviewed (open questions)

1. Independent cryptographic opinion on the hybrid KEM combiner (HKDF IKM order,
   `salt = file_id`, inclusion of known public keys and domain separation).
2. The Ed25519 + ML-DSA-65 hybrid signature construction, its format and its binding
   to the header and content (including downgrade/strip attempts).
3. The chunked AES-256-GCM stream: nonce/key derivation, AAD, chunk reordering,
   truncation, replay within a file, and header/footer tampering.
4. Parser hard edges for containers, armor, recovery shares, age and OpenPGP inputs.
5. Memory/secret handling: zeroization, copies, temporary files, permission/ACL
   checks, error paths that write plaintext before verification.
6. TPM-seal design (passphrase at rest; hardware possession only) and the GF(256)
   recovery-share design/verification (offline aid; no verifier in shares).

The existing `dudect` probes are exploratory local runs, not a constant-time proof;
practical side-channel findings are welcome, theoretical ones should be marked as
such.

## Out of scope and documented non-claims (do not report as new vulnerabilities)

These are stated in `docs/THREAT_MODEL.en.md`, `docs/COMPATIBILITY.en.md`,
`docs/STATUS.en.md` and `SECURITY.md`. Report them only if the **implementation
contradicts the documented claim or has a concrete vulnerability beyond the stated
limitation**:

- **No production security, no independent audit, no formal proof, no
  FIPS 140-3/ACVP certification or SLSA "certified" claim.** The 115 ACVP projections
  are partial test vectors only.
- **No metadata privacy, forward secrecy, anti-replay or post-compromise security.**
  KEM is performed to recipients' static keys; a v3 format is deferred. Metadata is not
  protected.
- **No PKI, web of trust, revocation/expiry policy, multiple-signer policy,
  non-repudiation, smartcard or SSH agent.** Verification is explicit-certificate
  only; key pinning is the user's responsibility.
- **Classical-only bridges by design:** SSH Ed25519 recipients (X25519-SSH suite 2),
  age v1 (X25519, scrypt, ssh-ed25519) and OpenPGP (SEIPD v1 AES-256 via `pgp` 0.23.1;
  S2K is iterated salted SHA-256, not memory-hard; no AEAD/SEIPD v2, no RFC 9980 PQ,
  no Argon2 S2K, no smartcard). age/OpenPGP files carry no Sable signature.
- **TPM support seals a passphrase at rest only** (hardware possession; no user
  presence, biometric, PIN or PCR policy; not a hardware-backed Sable key). No
  KMS/HSM/DPAPI integration, no ssh-agent.
- **Recovery shares are an offline N-of-K aid for a forgotten passphrase**, requiring
  the `.sdrk` file and at least k shares; no verifier/checksum inside shares, no share
  refresh, resharing, revocation or cheating detection; not an escrow service.
- **Endpoint compromise is out of scope:** local malware, root/admin, keyloggers,
  memory dumps, swap/hibernation, screen capture and insecure temporary folders. Memory
  locking is best-effort; no constant-time claim.
- **No code signing or notarization; no production-hardened GUI; no reliable
  performance target.** DoS is not claimed to be impossible, but a crafted file that
  makes the CLI abort/OOM/hang is worth reporting (see rubric).
- **Do not report** the separate `Edipcm-hash/sable-lab` research repository
  (not part of this crate or binary), pure dependency-internal issues without a
  reachable misuse in Sable, test-only code under `tests/`, `fuzz/` harnesses,
  `formal/` models or documentation style nits as security findings.
- Missing features listed above (v3, WoT, KMS, etc.) are not findings.

## How to exercise it

The image is built at `/src` with the release and debug binaries and all test targets
already compiled. With no network:

- `cargo test --all-targets --locked` and `cargo test --doc --locked` (Linux CI suite;
  108 Unix tests plus a doctest at v2.6.0).
- `python3 scripts/test_me.py --binary target/release/sable` (86 functional smoke
  checks), `python3 scripts/check_recovery.py --sable target/release/sable`, and
  `gpg` is installed for `scripts/check_openpgp_interop.py` if you want interop
  evidence. TPM hardware is not available in the container; TPM code is still in scope
  by review.
- Binaries: `target/release/sable` and `target/debug/sable`; `--help` lists commands.
  Typical flow: `keygen`, `encrypt`, `decrypt`, `verify`, `inspect`, `recovery-split` /
  `recovery-combine`, `recovery`, `age-*`, `openpgp-*`, `tpm-seal`, `rekey`, `passwd`.
- Key files to start from: `src/container.rs`, `src/identity.rs`, `src/signing.rs`,
  `src/armor.rs`, `src/recovery.rs`, `src/tpm.rs`, `src/age.rs`, `src/openpgp.rs`,
  `src/ssh.rs`, `src/main.rs`. Format and design: `docs/FORMAT.en.md`,
  `docs/ARCHITECTURE.en.md`, `docs/THREAT_MODEL.en.md`, `docs/COMPATIBILITY.en.md`.
- A finding should include a reproducer (a minimal crafted file or exact CLI
  commands, and/or a `cargo test` that fails). A valid finding may also be a reasoning
  bug in a verification path with a small PoC that demonstrates acceptance of invalid
  data.

## How we rate severity

Use this rubric with the documented threat model; do not treat the Beta label as a
reason to inflate or deflate a finding.

- **Critical** — a crafted untrusted input (or remote sender) breaks confidentiality or
  integrity without keys: reading plaintext of a container, recovering the passphrase
  or private key from a normal operation, forging or bypassing sender verification
  generically, or memory corruption leading to code execution in a realistic use.
- **High** — authentication/verification bypass or AEAD/format validation bypass that
  requires a plausible attacker position but is not universal; a practical side-channel
  or secret-handling flaw that extracts keys/passphrases; a design flaw in the hybrid
  combiner, signature composition, Argon2id seal, TPM seal or recovery shares that
  materially weakens the stated protection; local multi-user permission/ACL bypass
  exposing a key or plaintext.
- **Medium** — crafted input causing a panic/abort/OOM/hang of the CLI or library
  (denial of service), non-secret metadata leaks, partial verification gaps that need
  unusual conditions, hardening weaknesses with limited realistic impact, or
  documentation claims that are stronger than the implementation in a way that could
  mislead users.
- **Low** — defense-in-depth, zeroization of non-secret buffers, missing best
  practices with no demonstrated impact, non-exploitable panics, documentation typos
  or claim inconsistencies with no security consequence.

Severity should reflect reachability in the shipped CLI/library, attacker position,
and the documented threat model. State the target version/tag and whether the issue
also applies to `main`. One root cause per report; duplicate reports for the same root
cause should be merged. If a finding depends on a known limitation above, say so
explicitly and focus on the part that goes beyond it.
