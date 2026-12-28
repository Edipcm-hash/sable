# Security Policy — Sable

> [Türkçe](SECURITY.md) | **English**

## Supported versions

| Version | Status |
|---|---|
| v2.2.0 Beta / Experimental (Nightwing — Parallel & age Interop Release) | Latest release; security fixes are made only for this release |
| v2.1.1 Beta / Experimental (Bumblebee — Windows ARM64 & dependency refresh) | Previous release; historical Beta / Experimental label |
| v2.1.0 Beta / Experimental (Bumblebee — SSH Classical Recipient Release) | Previous release; historical Beta / Experimental label |
| v2.0.1 Beta / Experimental (Terra — ASCII Armor hotfix) | Previous release; historical Beta / Experimental label |
| v2.0.0 Beta / Experimental (Terra — Distribution & ASCII Armor Release) | Previous release; historical Beta / Experimental label |
| v1.9 Format-Frozen, Unaudited (Speedy — Verification & Prototype Release) | Previous release; historical Format-Frozen label |
| v1.8 Format-Frozen, Unaudited (Kid Flash — Dependency Migration) | Previous release; frozen formats/APIs are preserved |
| v1.7 Format-Frozen, Unaudited (Aqualad — Maintenance Release) | Previous release; frozen formats/APIs are preserved |
| v1.6 Format-Frozen, Unaudited (Beast Boy — Decision Release) | Previous release; frozen formats/APIs are preserved |
| v1.5 Format-Frozen, Unaudited (Cyborg) | Previous release; frozen formats/APIs are preserved |
| v1.4 Format-Frozen, Unaudited (Starfire) | Previous release; frozen formats/APIs are preserved |
| v1.3 Format-Frozen, Unaudited (Raven) | Previous release; frozen formats/APIs are preserved |
| v1.2 Format-Frozen, Unaudited | Previous release; frozen formats/APIs are preserved |
| v1.1 Stable Untested (Blossom) | Previous release; frozen formats/APIs are preserved |

Sable **v2.2.0 Beta / Experimental (Nightwing — Parallel & age Interop Release)** is the current release. SSH Ed25519 recipients and the age v1 bridge use classical-only X25519 (no ML-KEM; age files carry no Sable signature) and are not post-quantum for confidentiality; Sable recipients and sender signatures remain hybrid. The Format-Frozen label of v1.0–v1.9 is retired; formats may change while the project is Experimental. It has not undergone external testing or an independent audit. There is no version supported for
production use. Security fixes are made only for the latest release; this is not a
production SLA.

## Reporting a vulnerability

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
- Format v1/v2, identity v1/v2 and the CLI JSON contract are frozen since v1.0 and are
  preserved in v1.9 Format-Frozen, Unaudited (Speedy — Verification & Prototype Release); this is a compatibility target, not a security or
  production-suitability claim. SL-128 is experimental research in the separate Sable Lab
  repository.
- Windows ACL hardening is partial: `--passphrase-file` DACL checks and `.sdrk`/
  temporary-file restrictions are enforced on Windows (best-effort); full HSM/TPM/
  key-hiding-level hardening is still absent.

## Responsible disclosure

After a vulnerability is confirmed, we intend to keep the details confidential until a fix is released,
and to publish a brief impact statement after the fix. The project does not commit to a release
disclosure schedule or a bug bounty program.
