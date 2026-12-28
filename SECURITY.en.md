# Security Policy — Sable

> [Türkçe](SECURITY.md) | **English**

## Supported versions

| Version | Status |
|---|---|
| v2.6.0 Beta / Experimental (Zatanna — Threshold Recovery Release) | Latest release; security fixes are made only for this release |
| Earlier releases (v0.1–v2.5.0) | Historical, not supported; see the [status release history](docs/STATUS.en.md#release-history) |

Sable **v2.6.0 Beta / Experimental (Zatanna — Threshold Recovery Release)** is the current release. SSH Ed25519 recipients, the age v1 bridge and the OpenPGP bridge use classical cryptography (no ML-KEM; age and OpenPGP files carry no Sable signature) and are not post-quantum for confidentiality; Sable recipients and sender signatures remain hybrid. OpenPGP signing, signed+encrypted messages, password-based (symmetric) messages and signature verification use classical OpenPGP cryptography with explicitly supplied keys or a message password; verification is explicit-certificate only (no web of trust, revocation or expiry policy). Password-based OpenPGP messages use AES-256 with an iterated-and-salted SHA-256 S2K, which is not memory-hard; the message password must be strong. Offline N-of-K threshold recovery shares for the identity passphrase (`recovery-split` / `recovery-combine`) were added in v2.6.0; they use Shamir secret sharing over GF(256), have no passphrase verifier in the shares, and recover the passphrase only together with the `.sdrk` file. The optional TPM-sealed passphrase protects a passphrase at rest with the local TPM 2.0 (hardware possession only; no PIN/biometric/PCR policy) and is not a hardware-backed Sable key. The Format-Frozen label of v1.0–v1.9 is retired; formats may change while the project is Experimental. It has not undergone external testing or an independent audit. There is no version supported for
production use. Security fixes are made only for the latest release; this is not a
production SLA.

**Independent audit status:** on 28 December 2026 applications were submitted for
independent review: OTF Security Lab (submission `#24991`, under review), OSTIF intake
(replied: unable to take on the project at this time, as it is early-stage) and Anthropic
OSS Scanner enrolment ([PR #1935](https://github.com/anthropics/oss-scanner/pull/1935),
closed without enrolment). No audit or external testing has been accepted or completed,
no scan was run, no audit report exists, and no independent audit or external testing
claim is made. See
[STATUS](docs/STATUS.en.md#independent-audit-status-applications-only).

## Reporting a vulnerability

**Security contact:** `edipcam0@icloud.com` (project maintainer, Edipcm-hash). The
preferred channel is GitHub private vulnerability reporting below; the e-mail address is
a fallback and for OSS Scanner / Security Lab contact verification.

This repository uses **GitHub private vulnerability reporting**. If you have found a
security vulnerability, please:

- do not open a public issue/PR;
- submit it privately at
  [github.com/Edipcm-hash/sable/security/advisories/new](https://github.com/Edipcm-hash/sable/security/advisories/new);
- if that page is unavailable, contact the project owner through a private channel.

Do not include real secrets or production data in the report.

If possible, include the following in your report: affected version/commit, attack scenario,
reproduction steps or a conceptual proof of concept (PoC), expected impact and, if available, a suggested fix.
Do not include your sensitive data or real secret keys in the PoC.

Scope: the Rust code and format/threat design in this repository. Vulnerabilities in third-party libraries
(`ml-kem`, `ml-dsa`, `ed25519-dalek`, `x25519-dalek`, `aes-gcm`, `argon2`, `hkdf`,
`sha2`, `getrandom`, etc.)
are subject to their own upstream security policies; reporting to the relevant library as well
is recommended.

## Known priority limitations

For details, see [docs/THREAT_MODEL.en.md](docs/THREAT_MODEL.en.md) and
[docs/ROADMAP.en.md](docs/ROADMAP.en.md). In brief:

- Sender signing is optional: v2 has `--sign` + an Ed25519/ML-DSA-65 hybrid signature;
  v1 is accepted as unsigned. Without `--from` or an out-of-band-verified `.sigpub`, ownership of the signing
  key is not proven; there is no PKI, revocation/rotation or signature freshness.
- Metadata privacy, forward secrecy and endpoint security are out of scope.
- There is no independent cryptographic/code review. Partial NIST ACVP vector tests
  (`tests/acvp.rs`), deterministic robustness tests, SMT framing checks and fuzz targets
  exist; there is no official full ACVP validation, comprehensive coverage proof or
  comprehensive side-channel measurement/masking.
- Memory locking is best-effort: `LockedBuffer` covers short-lived plaintext-chunk and
  identity-secret serialization; `LockedKey` covers CEK/KEK, `shared_x`, `shared_ml` and
  the HKDF IKM buffer. If the OS refuses the lock, the buffer is still zeroized. Long-lived
  key objects, core dumps, hibernation and cold-boot attacks are out of scope. Argon2id
  working blocks are caller-owned and cleared on success and error paths; AES round keys,
  SHA-256/SHA-512 cores, HMAC/HKDF state and GHASH/Polyval state are zeroized via the
  dependencies' `zeroize` features. The x86/x86_64 GHASH/Polyval backends zeroize on drop;
  the upstream aarch64 PMULL backend does not yet implement this, so no portable aarch64
  guarantee is made. OS, allocator, compiler and dependency copies outside these owned
  objects are not guaranteed to be wiped.
  The `examples/timing_probe.rs` exploratory DudeCT probes are not a constant-time proof
  or a full side-channel measurement; no masking/DPA-resistance is implemented.
- Independent audit of the libraries used is not guaranteed; the READMEs of the `ml-kem` and `ml-dsa`
  crates state that there has been no independent audit.
- Format v1/v2, identity v1/v2 and the current CLI JSON field sets have been kept
  compatible since v1.0 and remain readable in v2.6.0. While the project is Beta /
  Experimental this is a compatibility target, not a guarantee or a security or
  production-suitability claim. SL-128 is experimental research in the separate Sable
  Lab repository.
- Windows ACL hardening is partial: `--passphrase-file` DACL checks and `.sdrk`/
  temporary-file restrictions are enforced on Windows (best-effort); the optional
  TPM 2.0-sealed passphrase protects a passphrase file with the local TPM, but there is
  no KMS/HSM integration, no hardware-backed Sable key, no PIN/biometric/PCR policy and
  no ssh-agent integration.

## Responsible disclosure

After a vulnerability is confirmed, we intend to keep the details confidential until a fix is released,
and to publish a brief impact statement after the fix. The project does not commit to a release
disclosure schedule or a bug bounty program.
