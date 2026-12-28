# Sable Threat Model — v2.6.0 Beta / Experimental (Zatanna — Threshold Recovery Release)

> [Türkçe](THREAT_MODEL.md) | **English**

> Status: v2.6.0 Beta / Experimental (Zatanna — Threshold Recovery Release); no independent
> audit. This document is not a security proof; it is
> intended to make design assumptions and known gaps visible.

## 1. Scope and protected assets

Scope: encrypting a file with Sable to the recipient(s)' public key, storing/transporting
the container, and decrypting it with the recipient's secret key.

| Asset | Importance |
|---|---|
| Plaintext content | Confidentiality objective |
| Content encryption key (CEK), KEK, shared secrets | Confidentiality; if exposed, the file can be opened |
| Secret identity (X25519 + ML-KEM-768 and, in v2, Ed25519 + ML-DSA-65 secret keys) | Recipient identity and sender identity; if exposed, past/future files can be opened or forged signatures can be produced |
| Identity file password | Offline protection of the secret key |
| Public key integrity | Authenticate the recipient and the file's target |
| Sender signing public key / signature integrity | Verify that a v2 signed container actually came from the expected sender (if the key is verified out of band) |
| Metadata: file size, recipient count/identities, file_id | Privacy (also not protected in v0.2) |
| Plaintext output integrity | Correct and unmodified content |

## 2. Assumptions

1. **Endpoints are trusted.** The running operating system, memory, processes and user
   account are free of malware; there is no keylogger, debugger or memory reader.
2. **The recipient public key has been verified out of band** (the fingerprint is compared
   over a trusted channel). Sable itself provides no PKI, certificates or communication
   channel.
3. **The OS CSPRNG works correctly** and `getrandom`/`OsRng` produce sufficient entropy.
   If an RNG failure goes undetected, security is lost.
4. **The password is sufficiently strong** and is kept secret. Argon2id slows offline
   guessing; it does not make a weak password secure.
5. **The libraries used are implemented correctly.** ML-KEM-768 comes with the FIPS 203-
   compliant RustCrypto `ml-kem 0.3.8`; X25519 with `x25519-dalek 3.0.0`, Ed25519 with
   `ed25519-dalek 3.0.0` (both `curve25519-dalek 5.1.0`), AES-256-GCM with `aes-gcm 0.10.3`
   and Argon2id with `argon2 0.5.3`. These libraries may not have been independently
   audited; the `ml-kem` README explicitly states that there has been no independent
   audit.
6. **ML-KEM-768 is secure** (FIPS 203, NIST category 3) and **X25519 is secure at least
   under classical assumptions**. Our hybrid combiner has not undergone independent
   cryptographic review.
7. **Binary/application integrity**: the user runs the correct `sable` binary and the
   correct source repository; there is no supply-chain attack.
8. **The sender's signing public key has been verified over a trusted channel**
   (fingerprint comparison or `--from <alice.sigpub>`). The embedded signing key alone
   does not say "this file is from Alice"; it only says "this key signed this file."
9. **At least one of Ed25519 and ML-DSA-65 is assumed to be secure.** ML-DSA-65 comes
   with RustCrypto `ml-dsa 0.1.3`; it has not been independently audited. Success is not
   returned unless both signatures are verified; even if one is broken, the hybrid
   design's protection objective holds as long as the other remains standing.

## 3. Actors and capabilities

| Actor | Capability |
|---|---|
| **A1 — Passive recorder** | Captures/stores the container; collects traffic or files in the hope of reading them later. Even if it cannot decrypt today, it performs "harvest now, decrypt later." |
| **A2 — Active tamperer** | Can modify the container: header fields, recipient entries, ciphertext, chunk order, length, truncation/insertion. |
| **A3 — Quantum-capable attacker** | Can run Shor's algorithm with a sufficiently large quantum computer; breaks RSA/ECC/DH. Grover's algorithm provides a square-root speedup for symmetric brute force. |
| **A4 — Malicious recipient** | A recipient who can validly open the file; knows the plaintext and the CEK, and can re-encrypt. |
| **A5 — Local attacker** | Filesystem/memory access on the same machine, process monitoring, reading backups/temporary files, capturing the password file. |
| **A6 — Supply-chain attacker** | Modifying build tools, dependencies or the distributed binary. |
| **A7 — Multi-tenant host / cloud provider** | Hypervisor memory snapshot, host disk access, co-tenant side channels; Sable's memory locking/zeroization are defeated by a hostile hypervisor; protection against a malicious host is out of scope (Assumption 1). |

## 4. Threats, countermeasures, residual risk

| # | Threat | v0.2 countermeasure | Residual risk / note |
|---|---|---|---|
| T1 | **Harvest-now-decrypt-later:** a file recorded today being opened in the future with a quantum computer | Per-recipient ML-KEM-768 + X25519 hybrid KEM. CEK is 256-bit random; AES-256-GCM. | Requires ML-KEM-768 to be broken or a flaw in the hybrid combiner. Key secrecy must be preserved. |
| T2 | Breaking classical ECC (X25519) | The same CEK is also wrapped with the ML-KEM shared secret; both secrets enter HKDF together. | At least one component must be secure. The combiner is not a proven standard; review is needed. |
| T3 | Modification of header/wrapping fields (recipient, params, file_id, nonce, ephemeral key) | The wrapping AAD covers the entire recipient prefix; the content AAD covers the entire header. No opening without verifying the AEAD tag. | Changes in valid structure are rejected by AEAD with `Authentication`; structural violations (magic, version, length, reserved field) give a `Format`/`Unsupported` error. A wrong recipient/key also gives a generic `Authentication` error. |
| T4 | Reordering/replaying/mixing chunks | The counter increases with every chunk; the counter is in both the nonce and the AAD; the header and final flag are in the AAD. | If the counter overflows at 2³², it errors (unreachable in practice). |
| T5 | Truncation, hiding the final chunk, or appending data at the end | The "final chunk" flag is in the AEAD AAD; in v1 EOF is expected after the final flag, in v2 the mandatory signature footer (5365 B) followed by EOF; non-final chunks must be exactly 64 KiB. | Plaintext size leaks through the chunk count (out of scope). In v2 the footer itself is outside AEAD; its authenticity comes from the signature. |
| T6 | Nonce reuse | Fresh random CEK per file; nonce = 8 B random prefix + 4 B unique counter; wrapping nonce random per recipient and KEK fresh. | If the CEK or KEK is compromised, the confidentiality of that file/field is lost. Randomness source failure is outside the assumptions. |
| T7 | Leaking detailed errors for a wrong recipient/tag (oracle) | Authentication errors are a uniform `Authentication`; the same error if no recipient matches. | Six exploratory DudeCT probes exist (X25519, ML-KEM, AES-GCM tag, Ed25519 verification, AES key-bit, HKDF IKM-bit); the newer pairs were observed with three local runs each and are public-data differences, not proof. There is no comprehensive side-channel review or constant-time proof. Format errors and AEAD errors are distinct; format validation concerns data the attacker already knows. |
| T8 | Offline password guessing against the secret key file | Argon2id (default 19 MiB, t=2, p=1) + random 16 B salt; AES-256-GCM. | Weak passwords can be cracked; the default cost assumes a strong password. Argon2id memory is not locked; memory hardening is limited. |
| T9 | Secret material remaining in memory | `zeroize`: secret keys, shared secrets, CEK, password buffers; `StaticSecret`/`ml-kem`/`ml-dsa` zeroize features. v1.1: caller-owned Argon2 working blocks, AES round keys, SHA-2 cores, HMAC/HKDF and GHASH/Polyval state use zeroize features (x86/x86_64 GHASH/Polyval Drop; upstream aarch64 PMULL has a TODO). `LockedKey` covers CEK/KEK, `shared_x`, `shared_ml` and IKM; `LockedBuffer` covers plaintext chunks/identity secret serialization (best effort; still zeroized if locking is refused). | No absolute wipe guarantee for OS/allocator/compiler/dependency copies, long-lived key objects, swap/hibernation, core dumps or cold-boot attacks. No masking/DPA resistance. |
| T10 | Publishing partial plaintext on a failed/corrupt decryption | The CLI writes output to a temporary file, deletes it on error, and moves it to the target on success. The library documentation gives a partial-output warning. | If a caller using the library directly does not follow this rule, partial plaintext will have been written. |
| T11 | Accidental overwriting of input or key | Input==output and key==output checks; default no for existing output, `--force` required; `keygen` does not overwrite an existing file. | Path comparison is done with canonicalize/absolute; hard links, race conditions (TOCTOU) and symbolic link attacks are not fully addressed. |
| T12 | Version/suite downgrade | Version 1 (unsigned) / 2 (signed) and suite 1 are in the header; unknown values are rejected. If `--from` is given, unsigned v1 is rejected. | If the user does not use `--from`, unsigned v1 is accepted; the CLI states this explicitly. Turning a v2 header into v1 breaks AEAD; but against an attacker who can produce a new unsigned v1 file for a recipient public key they know (T16), `--from` or a trusted signing key is essential. |
| T13 | Memory/CPU consumption via a malicious header | Recipient count ≤ 1024; chunk length ≤ 65552; Argon2id parameters bounded (m ≤ 256 MiB). | A header with up to 1024 recipients is ~1.2 MB; acceptable. A very large file body is processed naturally. Denial of service (DoS) is out of scope. |
| T14 | Using the wrong public key (key substitution) | Recipient identity and full SHA-256 fingerprint are displayed; the user is asked to verify them. | If verification is not done, an attacker can present their own public key as the recipient's. Wholesale replacement of `.sdrk`/`.sdrpub`/`.sigpub` files is detected only by out-of-band fingerprint verification; automated pipelines using `--passphrase-file` without pinning are exposed. Sable provides no PKI. |
| T15 | Supply chain / library flaw | `Cargo.lock` pins; `#![forbid(unsafe_code)]`; pure-Rust crypto libraries; RustSec audit-check, CycloneDX SBOM and `cargo deny check` with `deny.toml` (advisory, license, ban, source). `scripts/check_reproducible.py` compares two release builds with path remapping + `SOURCE_DATE_EPOCH=0` (CI `reproducible` job). Ed25519 + ML-DSA-65 hybrid signature; both are verified. | No independent audit. v1.2 release artifacts were SSH-signed (`release-keys/sable-release.pub`); v2.3.0 assets include checksums, SBOM, manifests and a release-file attestation; v2.4.0 adds build-time SLSA provenance inside the package build workflows for the six CI-built platform packages (seven ZIPs verified). The locally built Windows GNU package and combined release files remain release-file attested. There is no code-signing certificate or signature bundle. That is integrity/provenance evidence, not code signing or notarization. Reproducibility is verified in a controlled local environment and, for Windows GNU, in a hosted job pinned to GNU-host Rust 1.100.0 (two hosted builds byte-identical; the earlier difference was an MSVC-host PE timestamp/PDB GUID). Hosted and local hashes are not claimed equal. The `ml-dsa 0.1.3` README states that there has been no audit. The build on this machine uses the local toolchain. |
| T16 | Forged sender / unsigned container / signature replay | In v2, header+recipient entries+all chunks+public keys are signed with a SHA-512 transcript; Ed25519 **and** ML-DSA-65 are mandatory. The CLI prints the fingerprint of the verified signature; `--from` makes a signature and the expected key mandatory. `sable verify` performs the same check without decryption or a passphrase and pins the key with `--from`. | Signing is optional: if `--sign` is not used, the container remains unsigned v1. A signature does not prove a real sender; it only says "this signing key signed this file." The same signed file can be replayed (there is no freshness/nonce protocol). The signature is bound to the key at the time of signing; there is no key revocation/rotation. |

## 5. Out of scope (not protected in v2.6.0 Beta / Experimental (Zatanna — Threshold Recovery Release))

- **Sender authentication is only conditional.** In v0.2, a v2 signed container can be
  produced with `--sign`; Ed25519 + ML-DSA-65 signatures are verified. However, signing is
  optional and unsigned v1 is accepted (unless explicitly forced with `--from`).
  Ownership of the signing public key cannot be proven without PKI; a fingerprint/`--from`
  is required. Non-repudiation is not a legal/operational assurance; there is no key-theft
  protection, no clock/freshness, and the signature can be replayed.
- **Metadata privacy.** File size, recipient count and `recipient_id` values are in the
  clear; the file name is not in the container but may be visible externally. There is no
  padding.
- **Forward secrecy and post-compromise security.** If the recipient's long-term secret
  key is later compromised, previously recorded containers can be decrypted (the KEM is
  performed to the recipient's static key). Although X25519 is ephemeral, the ML-KEM
  shared secret is opened with the recipient's long-term `dk`.
- **Endpoint security:** malware, root/admin, keylogger, screen capture, memory dump,
  swap/hibernation, insecure temporary folders.
- **Key management and policy:** HSM/TPM-backed key operations, smart card, key rotation,
  revocation, recovery, enterprise policy, multi-user authorization, audit logging,
  backup. An optional TPM 2.0-sealed passphrase and offline threshold recovery shares
  are covered below.
- **Side-channel and physical attacks:** there is no measured constant-time claim;
  electromagnetic/power/cache attacks and fault injection are not addressed in this
  release.
- **Limit of the post-quantum claim:** resistance depends on the security of ML-KEM-768
  and the correctness of the combiner; there is no formal security proof or
  certification.
- **Interoperability bridges (age v1, OpenPGP):** these paths are separate from Sable's
  container and signatures. They are classical (not post-quantum); age files carry no
  Sable signature. Without `--verify-key`, `openpgp-decrypt` does not verify OpenPGP
  signatures and reports that; with `--verify-key` or `openpgp-verify` it verifies
  embedded, standalone, detached or clearsigned signatures only against explicitly
  supplied certificates (no WoT, keyserver or revocation/expiry policy; clearsigned
  plaintext extraction is not supported). `openpgp-sign` creates classical detached,
  clearsigned or signed-only signatures with a supplied secret key; it does not encrypt.
  `openpgp-encrypt --sign-key` adds such a signature before encryption, and recipients
  must use `--verify-key` to require verification. Revocation/expiry policy is not
  enforced. `openpgp-encrypt --symmetric` and `openpgp-decrypt --symmetric` use a
  message password (SKESK v4 + SEIPD v1, AES-256) with iterated-and-salted SHA-256 S2K;
  that KDF is not memory-hard and offers no Argon2-class resistance to offline password
  guessing, so message-password strength is the limiting factor. Symmetric messages
  cannot be mixed with recipient certificates. An OpenPGP signature is not a Sable
  sender signature. OpenPGP key policy, smartcards and trust are not handled. Exchanged
  files inherit age's / OpenPGP's metadata and security properties.
- **TPM-sealed passphrase (`tpm-seal`):** seals the passphrase to the local TPM 2.0
  with hardware possession only (`AccessPolicy::None`); there is no PIN/biometric
  user-presence or PCR/attestation policy, no hardware-backed Sable keys, and no
  protection against malware running as the user. A cleared/replaced TPM or a moved
  file cannot be unsealed; the sealed file is not a backup. See [TPM](TPM.en.md).
- **Recovery shares (`recovery-split` / `recovery-combine`, v2.6.0):** split the
  passphrase into 2–32 shares with threshold 2 or more using Shamir secret sharing over
  GF(256). Fewer than the threshold shares reveal no information about the passphrase;
  shares contain no passphrase hash or verifier that would enable offline guessing.
  Any threshold number of shares are equivalent to the passphrase, so share holders
  must be trusted and shares stored separately from each other and from `.sdrk`. A
  corrupted or malicious share produces a wrong passphrase and is detected only when
  the reconstructed passphrase fails to open `.sdrk`; there is no verifiable sharing,
  share refresh/resharing, share revocation or cheating detection. Changing the
  passphrase with `passwd` invalidates existing shares. Recovery still needs the
  `.sdrk` file; this is not a recovery service or escrow, and the in-repo GF(256) code
  has no independent audit or side-channel claim. See [RECOVERY](RECOVERY.en.md).
- **Format stability, compliance, FIPS 140-3, Common Criteria, ACVP and independent
  audit.**

## 6. Misuse and operational threats

| Misuse | Consequence / countermeasure |
|---|---|
| Using the same password file or password everywhere | One leak also affects other keys. Use separate, strong passwords. |
| Not backing up the secret key | Loss of password or file = data loss; there is no recovery service. Offline threshold shares recover a forgotten passphrase only together with the `.sdrk` file and at least the threshold number of shares. |
| Not verifying the public key fingerprint | Key substitution attack (T14). |
| Supplying the password as a command-line argument | It appears in the process list. The CLI does not accept the password as an argument; use a file or interactive input. |
| Overwriting the same output file with `--force` | Previous content is lost. |
| Not deleting the plaintext after encrypting it | The plaintext must be protected as much as the encrypted file; secure deletion cannot be guaranteed. |
| Trusting a compromised `ml-kem`/RustCrypto library | Upstream is not audited; independent review is on the roadmap. |

## 7. Security claims and non-claims

**Claim (conditional):** Given the assumptions, an attacker who cannot access the
recipient's secret key and password cannot read the container's contents as long as both
X25519 and ML-KEM-768 are secure; integrity violations are rejected by AEAD verification.
Furthermore, in a v2 signed container, if the sender's signing public key is reliably
pinned, then if the header, content or footer is changed without the sender's signing
secret keys, Ed25519 or ML-DSA-65 verification fails (if at least one is secure).

**Non-claims:** production security, independent audit, formal proof, side-channel
resistance, PKI/key ownership, non-repudiation, metadata privacy, forward secrecy,
FIPS 140-3/ACVP compliance, key management solution.

## 8. Open questions and further review

1. Independent cryptographic opinion on the hybrid KEM combiner (HKDF IKM order,
   `salt=file_id`, inclusion of known public keys).
2. Comprehensive constant-time/side-channel measurements; the existing six `dudect`
   probes (v1.1+) are exploratory local runs, not a constant-time proof.
3. Best-effort memory locking for short-lived buffers was added; long-lived key
   objects, DPAPI/TPM/HSM and deeper Windows ACL coverage still need review.
4. Formal security analysis and comprehensive fuzzing of the AAD/header format;
   `inspect`, `decrypt`, `public_keys`, `identity` targets exist, but no comprehensive
   campaign yet.
5. ACVP/KAT vectors; independent review of the ML-DSA + Ed25519 hybrid signature
   construction, the signature format, and a usability review of `--from` usage.
6. Version and agility plan aligned with the 2030/2035 NIST transition timeline (IR 8547).
7. **v1.2 hardening note:** password-confirmation and `--from` comparisons are now
   constant-time, `--passphrase-file` permissions are checked on Unix and the Windows
   DACL is checked (Everyone/Authenticated Users/Users/Guests access is rejected),
   `.sdrk` writes and encrypt/decrypt temporary files are restricted to owner+SYSTEM
   on Windows (best-effort), ML-DSA-65 signing is hedged (FIPS 204 default), the
   `decrypt_checked` library API verifies the signature before writing plaintext,
   `--force` backup names are random, `decrypt --json`/`--require-signature` exist,
   unsigned `encrypt` prints a warning and `keygen` warns on sub-OWASP Argon2
   parameters. These reduce specific leak vectors; they are not a side-channel audit
   or a completeness claim.
