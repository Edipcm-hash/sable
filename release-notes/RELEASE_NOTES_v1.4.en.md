# Sable v1.4 Format-Frozen, Unaudited (Starfire) — release notes

> [Türkçe](RELEASE_NOTES_v1.4.md) | **English**

**Date:** 27 December 2026
**Tag:** `v1.4.0`
**Cargo version:** `1.4.0`
**Status:** **Format-Frozen, Unaudited — not externally tested or independently audited; do not use in production.**

The second release of the roadmap without independent testing: **Trust & Interop Groundwork**.
The focus is making signer trust manageable with a **local trust store** and wiring it into
verify/decrypt via `--trusted`. Wire format, v1/v2 containers and identity format are unchanged.

## 0. Release name

- Nickname: **Starfire** (Teen Titans).
- Fan-chosen; no affiliation with or endorsement by DC Comics or Warner Bros. Discovery
  is implied.
- Previous names: v1.3 **Raven**, v1.2 **Buttercup**, v1.1 **Blossom**.

## 1. New: local trust store (`sable trust`)

```powershell
sable trust add alice.sigpub --label "Alice (legal)"
sable trust list
sable trust list --json
sable trust check alice.sigpub --json
sable trust remove <64-hex-fingerprint>
```

- Default store: `%APPDATA%\sable\trusted_signers.tsv` on Windows, or
  `$XDG_CONFIG_HOME/sable/trusted_signers.tsv` / `~/.config/sable/trusted_signers.tsv`
  on Unix.
- `SABLE_TRUST_STORE` overrides the path (automation/tests).
- File lines are `fingerprint<TAB>label`; malformed lines fail **closed**.
- On Unix the store is written `0600`; on Windows an owner-only ACL is applied best-effort.
- The store keeps only **fingerprints**, not the signer public keys themselves.

## 2. New: verify and decrypt with `--trusted`

```powershell
sable verify signed.sdr --trusted --json
sable decrypt signed.sdr --key alice.sdrk --trusted --json
```

- The signature is verified **and** the signer fingerprint must be in the local trust store.
- A signer not in the store is rejected; on decryption this check happens **before output is
  published**.
- `--from <sigpub>` continues to pin an explicit public key; `--trusted` is store-based
  trust. They can be combined (both key match and store membership).
- `signer_pinned` becomes `true` when `--from` or `--trusted` is used; the JSON key set is
  unchanged.
- `--trusted` requires a signature: unsigned v1 containers are rejected.

## 3. Tests and Test Me

- Test Me **v5**: **86 checks** (was 70). New checks: unknown signer rejection with
  `--trusted`, `trust add/list/check/remove`, store-based verify, `--trusted` decrypt fields
  and roundtrip.
- New `tests/trust.rs`: 2 tests — add/list/check/remove + `--trusted` verify/decrypt; corrupt
  store fail-closed behaviour.
- Total: **67 tests on Windows / 69 on Unix** (previous 65/67 + 2 new trust tests).
- README, test/compatibility docs updated; independent audit remains out of scope.

## 4. Roadmap status

Completed:

- Core of W3: local trust store, `trust` commands, `--trusted` verify/decrypt, fail-closed
  store parsing, Test Me v5, trust tests.
- `doctor` / `quickstart` and Test Me v4 behaviour from v1.3 are preserved.

Not yet done / remaining for later releases:

- age 1.4 and RFC 9980 bridges (design note + PoC in v1.5)
- Benchmark table, parallel chunk streaming, 10 GiB tests
- KMS/HSM, hardware key, GUI prototype
- Metadata privacy, key commitment and v3 decision research

24-week plan: [ROADMAP_NEXT.en.md](../docs/ROADMAP_NEXT.en.md) / [Türkçe](../docs/ROADMAP_NEXT.md).

## 5. Verification summary

| Check | Result |
|---|---|
| Sable Rust tests | **67 Windows / 69 Unix** |
| Test Me v5 | **86 checks** PASS |
| ACVP | **115 cases** (unchanged) |
| SBOM | CycloneDX 1.5, root `sable@1.4.0`, **140 components / 141 nodes** |
| Reproducible binary (this environment) | `9c32cb06ca2fdf3907e9562394b9022a0304f60f11726d5e40f89938de58a8c6` — **1,550,336 B** |
| Formal | 7 SMT obligations (model-level, unchanged) |
| Fuzz | 7 targets; multi-OS workflow; no new change |
| Independent audit/external testing | **Not performed (out of scope)** |

## 6. Known limits

- No independent audit, external testing, certification, code signing/SLSA provenance.
- Only the Windows x86_64 GNU artifact is published.
- The trust store is a fingerprint list; it does not provide key discovery, certificate
  validation, offline timestamping or PKI. Verifying the signer key over a trusted channel
  remains the user's responsibility.
- Keyring passwords/rotation, age/OpenPGP bridges, KMS/HSM, GUI, parallel streaming and
  metadata privacy are not present yet.
- No absolute guarantee for OS/allocator/compiler/dependency copies or aarch64 GHASH/Polyval
  zeroize; no masking/DPA resistance.

## 7. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [ROADMAP_NEXT.en.md](../docs/ROADMAP_NEXT.en.md) / [Türkçe](../docs/ROADMAP_NEXT.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Türkçe](../CHANGELOG.md#turkce)
- [docs/TEST_ME.en.md](../docs/TEST_ME.en.md) / [Türkçe](../docs/TEST_ME.md)
- [release-notes/README.en.md](README.en.md) / [Türkçe](README.md)
- [v1.3 release notes](RELEASE_NOTES_v1.3.en.md) / [Türkçe](RELEASE_NOTES_v1.3.md)

**This software is provided as-is under the terms of MIT OR Apache-2.0.**
