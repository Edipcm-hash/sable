# Security Policy — Sable

> [Türkçe](SECURITY.md) | **English**

## Supported versions

Sable **v1.0 Stable Untested** freezes formats/APIs but has not undergone external testing
or an independent audit. There is no version supported for production use. Security
fixes are made only for the latest release; this is not a production SLA.

## Reporting a vulnerability

This repository is a private/early-stage project. If you have found a security vulnerability, please:

- do not open a public issue/PR;
- share it with the project owner over a private communication channel (if the project owner has published a security
  address/channel, use that).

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
  (`tests/acvp.rs`), deterministic robustness tests and fuzz targets exist; there is no official
  full ACVP validation, comprehensive fuzzing campaign or comprehensive side-channel measurement.
- Memory locking is best-effort and limited to short-lived plaintext-chunk and
  identity-secret serialization buffers; if the operating system refuses the lock,
  the buffer is still zeroized but remains unlocked. Long-lived key objects, core
  dumps, hibernation and cold-boot attacks are out of scope. CEK/KEK, shared secrets,
  temporary keys, password buffers and explicitly owned Argon2id working blocks are
  `zeroize`d but not locked. Argon2id blocks are cleared on success and error paths;
  AES round-key schedules are zeroized via the `aes`/`aes-gcm` `zeroize` features
  (compile-time checked). GHASH/Polyval, HKDF/HMAC internal state and dependency
  copies are not guaranteed to be wiped.
  The `examples/timing_probe.rs` exploratory DudeCT probe is not a constant-time proof or
  a full side-channel measurement.
- Independent audit of the libraries used is not guaranteed; the READMEs of the `ml-kem` and `ml-dsa`
  crates state that there has been no independent audit.
- Format v1/v2, identity v1/v2 and the CLI JSON contract are frozen for v1.0 Stable
  Untested; this is a compatibility target, not a security or production-suitability
  claim. SL-128 is experimental research in the separate Sable Lab repository.

## Responsible disclosure

After a vulnerability is confirmed, we intend to keep the details confidential until a fix is released,
and to publish a brief impact statement after the fix. The project does not commit to a release
disclosure schedule or a bug bounty program.
