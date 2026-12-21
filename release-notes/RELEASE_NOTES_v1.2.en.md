# Sable v1.2 Stable Untested (Buttercup — Security Update) — release notes

> [Türkçe](RELEASE_NOTES_v1.2.md) | **English**

**Date:** 22 December 2026
**Tag:** `v1.2.0`
**Cargo version:** `1.2.0`
**Status:** **Stable Untested — not externally tested or independently audited; do not use in production.**

A security-hardening release that preserves the v1.0 format/API/JSON freeze. Wire
v1/v2, identity v1/v2 and the container format are unchanged. The CLI gained
`decrypt --json` / `--require-signature`, constant-time comparisons, passphrase-file
hardening and warnings; independent primitive vectors and dependency-policy hardening
were added.

**Nickname:** **Buttercup** (The Powerpuff Girls) — **Security Update**. The nickname is
fan-chosen; no affiliation with or endorsement by Cartoon Network or Warner Bros.
Discovery is implied. Previous release names and tags are preserved.

## 0. Overview

- **CLI hardening:** passphrase-file permission checks on Unix and UTF-8 BOM trimming,
  unsigned-`encrypt` warning, `decrypt --json` + `--require-signature`, constant-time
  passphrase-confirmation and `--from` comparisons, random `--force` backup names,
  removal of the decrypt `BufWriter` copy, sub-OWASP Argon2 warnings.
- **Independent primitive vectors:** RFC 5869 HKDF-SHA-256, RFC 7748 X25519, RFC 8032
  Ed25519, RFC 9106 Argon2id and NIST AES-256-GCM vectors; plus truncation-matrix and
  guard tests.
- **Dependency-policy hardening:** `deny.toml` yanked/unmaintained/unsound/
  multiple-versions policies, SBOM component SHA-256 hashes, CI `--locked`,
  `fuzz/deny.toml`, `overflow-checks = true` in the release profile.
- **Documentation fixes:** FORMAT status/test-vector section, README memory-hygiene
  scope, six-probe statements, outdated counts and descriptions.

## 1. Security fixes (findings B-001..B-063)

The findings below are addressed in v1.2:

- **B-001** — `--passphrase-file` Unix permission check added: files readable by
  group/other are rejected. The Windows ACL part was not done and remains an
  unchanged limitation.
- **B-002** — Independent primitive vectors: `tests/primitive_vectors.rs` (RFC 5869
  HKDF-SHA-256, RFC 7748 X25519, RFC 8032 Ed25519, RFC 9106 Argon2id, NIST
  AES-256-GCM).
- **B-004 / B-014** — ml-kem upgraded to 0.3.8 (stable `kem` 0.3.0; pre-release
  dependency removed). The advisories did not affect the locked version; there is
  still no independent audit.
- **B-005 (partial)** — Key-file permissions: Unix 0600 was already enforced; Windows
  ACL hardening remains an unchanged limitation.
- **B-006** — `decrypt --json` and `decrypt --require-signature` added.
- **B-008** — FORMAT status block and §5 test-vector section corrected.
- **B-009** — README "no *guaranteed* memory locking" correction.
- **B-010** — THREAT_MODEL actor A7 (multi-tenant host / cloud provider) added.
- **B-012** — Truncation-matrix test added (`tests/truncation_matrix.rs`).
- **B-013** — Argon2 parameter bounds and `MAX_RECIPIENTS` guard tests added
  (`tests/guards.rs`).
- **B-016 / B-017 / B-059 / B-063** — `deny.toml` hardened: `yanked = "deny"`,
  `unmaintained`/`unsound` enabled, `multiple-versions = "deny"` (legitimate
  duplications in the skip list), macOS target added; CI build/test steps use
  `--locked`.
- **B-018** — SBOM component SHA-256 hashes (`scripts/generate_sbom.py`,
  `scripts/validate_sbom.py`).
- **B-019 (partial)** — The `inspect --json` contract stayed frozen (unchanged); a new
  `decrypt --json` field set was added for automation instead.
- **B-020** — stderr warning when `encrypt` runs without `--sign`.
- **B-021** — `keygen` warns on sub-OWASP Argon2id parameters.
- **B-025** — `decrypt` no longer copies plaintext through an intermediate
  `BufWriter`.
- **B-028** — `overflow-checks = true` in the release profile.
- **B-030** — `--force` backup file name is now random (`OsRng`).
- **B-034** — Password-confirmation comparison is constant-time (`subtle`).
- **B-037** — SIDE_CHANNEL x25519 Left/Right table corrected.
- **B-042 / B-043** — `decrypt --from` comparison is constant-time; a mismatch error
  no longer prints the fingerprint.
- **B-045** — UTF-8 BOM trimmed from `--passphrase-file` input.
- **B-046 / B-047** — CLI tests for `encrypt --force` and temporary-file cleanup.
- **B-050** — README "compile-time-checked" scope clarified (AES-256 and
  SHA-256/SHA-512 cores only; HMAC/HKDF/GHASH/Polyval via crate `zeroize` features).
- **B-051..B-058** — Documentation synchronisation: six probes, stale version
  statements, 43→55 checks, `--force` description, `--passphrase-file` scope,
  key-substitution threat, temp-wipe note.
- **B-060** — `fuzz/deny.toml` and a cargo-deny step in `fuzz.yml`.

## 2. CLI hardening

- `--passphrase-file <FILE>` is accepted by `keygen`, `decrypt` and `encrypt --sign`
  (on the encryption side it is only used for `--sign`). Trailing line endings and a
  UTF-8 BOM are trimmed. On Unix the file's permissions are checked and group/other
  access is rejected; there is no Windows ACL check.
- `encrypt` without `--sign` prints an "unsigned container" warning to stderr so
  automation is not surprised by an unauthenticated container.
- `decrypt --json` prints a JSON object on stdout only on success:
  `format_version` (1 or 2), `signature_verified` (always `false` for v1),
  `signer_fingerprint_hex` (64-hex string or `null` for v1) and `signer_pinned`
  (`true` only with `--from`). On failure the exit code is non-zero, the explanation
  goes to stderr and stdout stays empty. See
  [docs/JSON_CONTRACT.en.md](../docs/JSON_CONTRACT.en.md).
- `decrypt --require-signature` rejects unsigned v1 containers before decryption.
- The passphrase-confirmation comparison (`keygen`/decrypt) and the `--from`
  fingerprint comparison are now constant-time (`subtle`); a `--from` mismatch error
  no longer prints the fingerprint.
- `--force` moves the existing output to a random backup name (`OsRng`, not
  PID-based) and restores it if publishing the new output fails.
- `decrypt` writes plaintext straight to the temporary output file without an
  intermediate `BufWriter` copy.
- `keygen` warns when the chosen Argon2id parameters are below the OWASP minimum.

## 3. Tests

- New `tests/primitive_vectors.rs`: RFC 5869 HKDF-SHA-256, RFC 7748 X25519, RFC 8032
  Ed25519, RFC 9106 Argon2id and NIST AES-256-GCM vectors.
- New `tests/truncation_matrix.rs` (truncation matrix) and `tests/guards.rs` (Argon2
  parameter bounds and `MAX_RECIPIENTS` guards).
- `tests/cli.rs` and `tests/json_contract.rs` extended.
- Test counts: **57 Rust tests on Windows / 59 on Unix**.

## 4. Supply chain

- `deny.toml`: `yanked = "deny"`; `unmaintained` and `unsound` enabled;
  `multiple-versions = "deny"` with legitimate duplications in the skip list; macOS
  target added.
- SBOM components now carry SHA-256 hashes
  ([scripts/generate_sbom.py](../scripts/generate_sbom.py),
  [scripts/validate_sbom.py](../scripts/validate_sbom.py)).
- CI build/test steps use `--locked`; new `fuzz/deny.toml` and a cargo-deny step in
  `fuzz.yml` cover the fuzz workspace.
- `ml-kem` upgraded to 0.3.8 (stable `kem` 0.3.0; pre-release dependency removed).
- Release profile: `overflow-checks = true`.

## 5. Verification summary

| Check | Result |
|---|---|
| Sable Rust tests | **57 on Windows / 59 on Unix** |
| Test Me v3 | **55 checks** (unchanged) |
| ACVP | **115 cases** (unchanged) |
| Reproducible binary | **72ee1f4119e23c73b4cef4c61740b6b49c254eb6d80e00bc91d96b720d9cc533** — **1,416,704 bytes** |
| CI | build/test with `--locked`; audit, deny, reproducible, formal; multi-OS fuzz with cargo-deny |

## 6. Known limitations (unchanged)

- **No Windows ACL hardening:** passphrase-file and key-file ACL checks remain
  Windows-missing; only the Unix permission checks exist.
- **No forward secrecy:** containers recorded today can be decrypted if the
  recipient's long-term key is later compromised.
- **No replay/freshness:** the same signed container can be replayed; there is no
  nonce/timestamp protocol.
- **Metadata is open:** file size, recipient count and recipient IDs are not hidden.
- **PQ crates are unaudited:** `ml-kem`, `ml-dsa` (and the other RustCrypto
  dependencies) have no independent audit.
- **Ed25519 verification is variable-time (public data):** the verification probe
  compares public signature validity, not secret-key differences; no masking/DPA
  resistance is implemented.
- The remaining v1.1 limits (no external audit, no code signing/SLSA, best-effort
  memory locking, no full ACVP/FIPS certification) are unchanged.

## 7. Deferred / roadmap (not included in v1.2)

- **B-003** — naming change: the user chose to keep the "Stable Untested" name in
  v1.2; the suggestion remains in the report.
- **B-007** — library-level pre-signature-publish API.
- **B-011** — fuzz seed corpus and structural mutation; not included in v1.2.
- **B-015** — release artifact signing.
- **B-019 (inspect part)** — the `inspect --json` contract is frozen and unchanged.
- **B-027** — hedged ML-DSA (API feasibility not confirmed).
- **B-036** — running the timing probes in CI.
- **B-049** — Windows reproducible CI job.
- **B-062** — osv-scanner.
- **Windows ACL hardening** — the Windows part of B-001/B-005.

## 8. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.en.md](README.en.md) / [release-notes/README.md](README.md)
- [CHANGELOG.en.md](../CHANGELOG.en.md) / [CHANGELOG.md](../CHANGELOG.md)
- [docs/FORMAT.en.md](../docs/FORMAT.en.md) / [Türkçe](../docs/FORMAT.md)
- [docs/JSON_CONTRACT.en.md](../docs/JSON_CONTRACT.en.md) / [Türkçe](../docs/JSON_CONTRACT.md)
- [docs/COMPATIBILITY.en.md](../docs/COMPATIBILITY.en.md) / [Türkçe](../docs/COMPATIBILITY.md)
- [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md) / [Türkçe](../docs/THREAT_MODEL.md)
- [docs/SIDE_CHANNEL.en.md](../docs/SIDE_CHANNEL.en.md) / [Türkçe](../docs/SIDE_CHANNEL.md)
- [SECURITY.en.md](../SECURITY.en.md) / [Türkçe](../SECURITY.md)

**This software is provided as-is under the terms of MIT OR Apache-2.0.**
