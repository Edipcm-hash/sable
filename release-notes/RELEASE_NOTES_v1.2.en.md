# Sable v1.2 Format-Frozen, Unaudited (Buttercup — Security Update) — release notes

> [Türkçe](RELEASE_NOTES_v1.2.md) | **English**

**Date:** 22 December 2026
**Tag:** `v1.2.0`
**Cargo version:** `1.2.0`
**Status:** **Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**

**Nickname:** **Buttercup** (The Powerpuff Girls) — **Security Update**. Fan-chosen
name; no affiliation with or endorsement by Cartoon Network or Warner Bros. Discovery
is implied.

A security-hardening release that preserves the v1.0 format/API/JSON freeze. Wire
v1/v2, identity v1/v2 and the container format are unchanged. The CLI gained
`decrypt --json` / `--require-signature`, constant-time comparisons, passphrase-file
hardening (now including a Windows DACL check) and warnings; the library gained the
`decrypt_checked` API and hedged ML-DSA signing; independent primitive vectors, a new
fuzz target with a committed seed corpus, new CI jobs, SSH-signed release artifacts
and dependency-policy hardening were added.

**Naming (B-003):** the release identity changed from "Stable Untested" to
**"Format-Frozen, Unaudited"**; `sable --version` now prints
`sable 1.2.0 (Format-Frozen, Unaudited)`. Historical "Stable Untested" references
(v1.0/v1.1 and older release notes) are preserved.

## 0. Overview

- **CLI hardening:** passphrase-file permission checks on Unix and UTF-8 BOM trimming,
  unsigned-`encrypt` warning, `decrypt --json` + `--require-signature`, constant-time
  passphrase-confirmation and `--from` comparisons, random `--force` backup names,
  removal of the decrypt `BufWriter` copy, sub-OWASP Argon2 warnings.
- **Naming (B-003):** current identity is "Format-Frozen, Unaudited"; `--version`
  carries the "(Format-Frozen, Unaudited)" suffix.
- **Library (B-007 / B-027):** new `decrypt_checked` API (signature verified before
  plaintext is written; seekable input required) used by the decrypt CLI; hedged
  (randomized) ML-DSA signing, the FIPS 204 default.
- **Windows ACL (B-001 / B-005 Windows part):** `--passphrase-file` DACL check
  (Everyone/Authenticated Users/Users/Guests access rejected) and `.sdrk`/temporary-
  file restriction to owner+SYSTEM (best-effort) via `windows-acl 0.3.0`.
- **inspect --json (B-019 inspect part):** `signature_verified` now reports `null`
  (not checked) instead of `false`; the field set is unchanged.
- **Fuzz (B-011):** new `valid_structural` target and a committed seed corpus
  (`fuzz/corpus_seed/`); fuzz CI now runs seven targets.
- **CI (B-036 / B-049 / B-062):** `timing-probes`, `reproducible-windows` and
  `osv-scan` jobs added.
- **Release signing (B-015):** release artifacts are SSH-signed; the public key is
  `release-keys/sable-release.pub`.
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
  group/other are rejected. The Windows part is also addressed in this release: the
  file's DACL is checked and Everyone/Authenticated Users/Users/Guests access is
  rejected.
- **B-002** — Independent primitive vectors: `tests/primitive_vectors.rs` (RFC 5869
  HKDF-SHA-256, RFC 7748 X25519, RFC 8032 Ed25519, RFC 9106 Argon2id, NIST
  AES-256-GCM).
- **B-003** — Naming: the current release identity is **"Format-Frozen, Unaudited"**;
  `sable --version` now prints `sable 1.2.0 (Format-Frozen, Unaudited)`. Historical
  "Stable Untested" references (v1.0/v1.1, older release notes) are preserved.
- **B-004 / B-014** — ml-kem upgraded to 0.3.8 (stable `kem` 0.3.0; pre-release
  dependency removed). The advisories did not affect the locked version; there is
  still no independent audit.
- **B-005** — Key-file permissions: Unix 0600 was already enforced; on Windows,
  `.sdrk` writes and encrypt/decrypt temporary files are now restricted to
  owner+SYSTEM (best-effort; failures warn).
- **B-006** — `decrypt --json` and `decrypt --require-signature` added.
- **B-007** — Library-level pre-signature-publish API: `decrypt_checked` verifies the
  v2 signature before any plaintext is written and requires a seekable input; the
  decrypt CLI now uses it.
- **B-008** — FORMAT status block and §5 test-vector section corrected.
- **B-009** — README "no *guaranteed* memory locking" correction.
- **B-010** — THREAT_MODEL actor A7 (multi-tenant host / cloud provider) added.
- **B-011** — Fuzz seed corpus and structural mutation: new `valid_structural` target
  (length-changing structural mutations) and a committed seed corpus
  (`fuzz/corpus_seed/`); fuzz CI now runs seven targets seeded from the corpus.
- **B-012** — Truncation-matrix test added (`tests/truncation_matrix.rs`).
- **B-013** — Argon2 parameter bounds and `MAX_RECIPIENTS` guard tests added
  (`tests/guards.rs`).
- **B-015** — Release artifact signing: artifacts are signed with an SSH key; the
  public key is committed as `release-keys/sable-release.pub`, and `SHA256SUMS.sig`
  plus `<zip>.sig` are uploaded with each release.
- **B-016 / B-017 / B-059 / B-063** — `deny.toml` hardened: `yanked = "deny"`,
  `unmaintained`/`unsound` enabled, `multiple-versions = "deny"` (legitimate
  duplications in the skip list), macOS target added; CI build/test steps use
  `--locked`.
- **B-018** — SBOM component SHA-256 hashes (`scripts/generate_sbom.py`,
  `scripts/validate_sbom.py`).
- **B-019** — The `inspect --json` field set is unchanged, but
  `signature_verified` now reports `null` (not checked) instead of `false`; a boolean
  `true` only appears in `verify --json` / `decrypt --json` success output. A new
  `decrypt --json` field set was added for automation.
- **B-020** — stderr warning when `encrypt` runs without `--sign`.
- **B-021** — `keygen` warns on sub-OWASP Argon2id parameters.
- **B-025** — `decrypt` no longer copies plaintext through an intermediate
  `BufWriter`.
- **B-027** — Hedged ML-DSA: signing is now hedged (randomized), the FIPS 204 default.
- **B-028** — `overflow-checks = true` in the release profile.
- **B-030** — `--force` backup file name is now random (`OsRng`).
- **B-034** — Password-confirmation comparison is constant-time (`subtle`).
- **B-036** — Timing probes in CI: an indicative `timing-probes` job runs the six
  dudect probes on ubuntu, 300 s each, with continue-on-error (noisy environment;
  not evidence).
- **B-037** — SIDE_CHANNEL x25519 Left/Right table corrected.
- **B-042 / B-043** — `decrypt --from` comparison is constant-time; a mismatch error
  no longer prints the fingerprint.
- **B-045** — UTF-8 BOM trimmed from `--passphrase-file` input.
- **B-046 / B-047** — CLI tests for `encrypt --force` and temporary-file cleanup.
- **B-049** — Windows reproducible CI job: `reproducible-windows` on windows-latest
  with the GNU target and msys2 binutils dlltool.
- **B-050** — README "compile-time-checked" scope clarified (AES-256 and
  SHA-256/SHA-512 cores only; HMAC/HKDF/GHASH/Polyval via crate `zeroize` features).
- **B-051..B-058** — Documentation synchronisation: six probes, stale version
  statements, 43→55 checks, `--force` description, `--passphrase-file` scope,
  key-substitution threat, temp-wipe note.
- **B-060** — `fuzz/deny.toml` and a cargo-deny step in `fuzz.yml`.
- **B-062** — osv-scanner: an `osv-scan` CI job using google/osv-scanner-action
  scanning the repository root.

## 2. CLI hardening

- `--passphrase-file <FILE>` is accepted by `keygen`, `decrypt` and `encrypt --sign`
  (on the encryption side it is only used for `--sign`). Trailing line endings and a
  UTF-8 BOM are trimmed. On Unix the file's permissions are checked and group/other
  access is rejected; on Windows the file's DACL is checked and
  Everyone/Authenticated Users/Users/Guests access is rejected. `.sdrk` writes and
  encrypt/decrypt temporary files are restricted to owner+SYSTEM on Windows
  (best-effort; failures produce a warning).
- `encrypt` without `--sign` prints an "unsigned container" warning to stderr so
  automation is not surprised by an unauthenticated container.
- `decrypt --json` prints a JSON object on stdout only on success:
  `format_version` (1 or 2), `signature_verified` (always `false` for v1),
  `signer_fingerprint_hex` (64-hex string or `null` for v1) and `signer_pinned`
  (`true` only with `--from`). On failure the exit code is non-zero, the explanation
  goes to stderr and stdout stays empty. See
  [docs/JSON_CONTRACT.en.md](../docs/JSON_CONTRACT.en.md).
- `inspect --json` now reports `signature_verified` as `null` (not checked) instead
  of `false`; the field set is unchanged. Use `verify --json` or `decrypt --json`
  for a verified result.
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
- Test counts: **62 Rust tests on Windows / 64 on Unix**.
- New fuzz target `valid_structural` (length-changing structural mutations) with a
  committed seed corpus (`fuzz/corpus_seed/`); the multi-OS fuzz workflow now runs
  seven targets and seeds from the corpus.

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
- `windows-acl 0.3.0` added for the Windows DACL checks/restrictions. It is
  Windows-only, has a small surface and has not been updated since 2021; its use is
  limited to the passphrase-file check and owner+SYSTEM restrictions.

## 5. Verification summary

| Check | Result |
|---|---|
| Sable Rust tests | **62 on Windows / 64 on Unix** |
| Test Me v3 | **55 checks** (unchanged) |
| ACVP | **115 cases** (unchanged) |
| Reproducible binary | **61925ce25fc0db33c563ab3aece31d4bdba89484d748b1d9a71880d4346e702a** — **1,465,856 bytes** |
| Release artifacts signed | SSH key; public key `release-keys/sable-release.pub`; `SHA256SUMS.sig` + `<zip>.sig` uploaded |
| CI | build/test with `--locked`; audit, deny, reproducible, formal; multi-OS fuzz with cargo-deny; timing-probes, reproducible-windows, osv-scan |

## 6. Known limitations

- **Windows ACL hardening is best-effort and partial:** the `--passphrase-file` DACL
  check (Everyone/Authenticated Users/Users/Guests rejected) and the owner+SYSTEM
  restriction for `.sdrk` writes and encrypt/decrypt temporary files exist, but
  failures only warn; full HSM/TPM support and key-hiding-level hardening remain
  absent.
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
- The remaining v1.1 limits (no external audit, no code signing/SLSA — the
  SSH-signed artifacts are integrity evidence, not code signing — best-effort memory
  locking, no full ACVP/FIPS certification) are unchanged.

## 7. Deferred / roadmap

No deferred items remain from the v1.1 audit action plan: B-003 (naming),
B-007 (`decrypt_checked`), B-011 (fuzz seed corpus / structural mutation), B-015
(release artifact signing), the B-019 inspect part (`signature_verified` → `null`),
B-027 (hedged ML-DSA), B-036 (timing probes in CI), B-049 (Windows reproducible CI),
B-062 (osv-scan) and the Windows ACL part of B-001/B-005 are all addressed in v1.2.

## 8. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.en.md](README.en.md) / [release-notes/README.md](README.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/FORMAT.en.md](../docs/FORMAT.en.md) / [Türkçe](../docs/FORMAT.md)
- [docs/JSON_CONTRACT.en.md](../docs/JSON_CONTRACT.en.md) / [Türkçe](../docs/JSON_CONTRACT.md)
- [docs/COMPATIBILITY.en.md](../docs/COMPATIBILITY.en.md) / [Türkçe](../docs/COMPATIBILITY.md)
- [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md) / [Türkçe](../docs/THREAT_MODEL.md)
- [docs/SIDE_CHANNEL.en.md](../docs/SIDE_CHANNEL.en.md) / [Türkçe](../docs/SIDE_CHANNEL.md)
- [SECURITY.en.md](../SECURITY.en.md) / [Türkçe](../SECURITY.md)

**This software is provided as-is under the terms of MIT OR Apache-2.0.**
