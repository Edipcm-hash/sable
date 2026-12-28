# Sable v0.9.0-alpha.1 (Bubbles) — ALPHA release notes

> [Türkçe](RELEASE_NOTES_v0.9.0-alpha.1.md) | **English**

**Date:** 20 December 2026
**Tag:** `v0.9.0-alpha.1`
**Status:** **ALPHA — not independently audited, do not use in production.**

v0.9 does not change the wire format, cryptographic construction or existing
human-readable output. This release adds **`verify --json`**, **`identity --json`** and
a new **`verify` fuzz target**.

## 1. `verify --json`

```powershell
sable verify file.sdr --json
sable verify file.sdr --from alice.sigpub --json
```

After successful verification, stdout contains only JSON:

```json
{
  "format_version": 2,
  "signature_verified": true,
  "signer_fingerprint_hex": "…",
  "signer_pinned": false
}
```

| Field | Meaning |
|---|---|
| `format_version` | Verified signed format version (2) |
| `signature_verified` | Shows that this command verified the v2 signature with Ed25519 + ML-DSA-65 |
| `signer_fingerprint_hex` | SHA-256 fingerprint of the signature public key in the footer |
| `signer_pinned` | `true` when `--from` was given and matched, otherwise `false` |

- On error, **no success JSON is written** to stdout; the error goes to stderr and the
  exit code is non-zero. The same rule applies to a `--from` mismatch.
- `signature_verified: true` only says the signature transcript was verified; it does
  not prove the AEAD tag is valid or the content is decryptable.
- With `signer_pinned: false`, ownership of the key is not established; compare the
  fingerprint over a trusted channel or use `--from`.
- Human-readable `sable verify <file>` output is unchanged.

## 2. `identity --json`

```powershell
sable identity alice.sdrpub --json
sable identity alice.sigpub --json
```

For a recipient public key:

```json
{
  "kind": "recipient",
  "recipient_id_hex": "…",
  "fingerprint_hex": "…",
  "size_bytes": 1216
}
```

For a signing public key:

```json
{
  "kind": "signer",
  "fingerprint_hex": "…",
  "size_bytes": 1984
}
```

- `kind` is the file type: `recipient` or `signer`.
- JSON is printed only on success; read/parse errors go to stderr with a non-zero exit.
- Human-readable `sable identity <key>` output is unchanged.

## 3. New fuzz target: `verify`

- `fuzz/fuzz_targets/verify.rs`: feeds arbitrary bytes to
  `sable::container::verify_signature` to check for panics and error returns.
- The `fuzz.yml` smoke job now runs five targets: `inspect`, `decrypt`,
  `public_keys`, `identity`, `verify`.
- `fuzz/README.md` and `fuzz/README.tr.md` were updated with the new target.
- The new target is not a comprehensive fuzzing campaign or independent audit.

## 4. Release nickname

The character for v0.9.0-alpha.1 is **Bubbles** (The Powerpuff Girls).

All releases: v0.1.0-alpha.1 (Finn the Human), v0.2.0-alpha.1 (Samurai Jack),
v0.3.0-alpha.1 (Dexter), v0.4.0-alpha.1 (Gumball Watterson), v0.5.0-alpha.1 (Garnet),
v0.6.0-alpha.1 (Ben Tennyson), v0.7.0-alpha.1 (Steven Universe), v0.8.0-alpha.1
(Jake the Dog), v0.9.0-alpha.1 (Bubbles). Previous names and git tags are preserved.
Nicknames are fan-chosen; no affiliation with or endorsement by Cartoon Network or
Warner Bros. Discovery is implied.

## 5. Tests and verification status

| Check | Result |
|---|---|
| Production tests | **35 on Windows, 36 on Unix** (11 unit; unchanged) |
| ACVP vectors | **115 cases** |
| Sable Lab tests | **14/14** |
| Clippy (`-D warnings`) / fmt | clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| `scripts/check_reproducible.py` | two release builds byte-identical (controlled environment) |
| GitHub CI | test, audit, deny and reproducible jobs |
| Independent verification | [independent-verification-v0.9.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.9.en.md) |

JSON field assertions were added to existing CLI tests; no new test function was
added. The independent verification report was added before release. Passing tests,
ACVP vectors or `cargo deny` is not a security proof.

## 6. Compatibility and dependencies

- Wire format, identity format, cryptographic construction and existing human-readable
  command output are the same as v0.8.0-alpha.1.
- New options: `verify --json`, `identity --json`.
- New fuzz target: `verify` (five targets total).
- No new normal or dev dependencies. The SBOM root version becomes `0.9.0-alpha.1`
  (CycloneDX 1.5, 139 components, 140 dependency nodes).
- `inspect --json`, `cargo deny`, the SBOM drift check and the `reproducible` CI job
  remain.

## 7. Known limitations

- **ALPHA; no independent audit.**
- `verify --json` verifies only the signature transcript; it does not prove AEAD
  validity, content decryptability, key ownership, freshness/replay protection or
  revocation. `signature_verified: true` is not a security/ownership approval.
- `identity --json` only reads a public-key file; `kind` and size are based on the file
  type and do not prove ownership of the signing key.
- `inspect --json` and human-readable `inspect` do not verify signatures;
  `signature_verified` is always `false`.
- Reproducibility was verified only in a controlled same environment; there is no
  signed release or cross-environment guarantee.
- No comprehensive side-channel measurement, masking review or independent evaluation.
- Memory locking is limited to short-lived buffers and best-effort; no Windows
  ACL/DPAPI/TPM/HSM or long-lived key locking.
- No comprehensive libFuzzer campaign; five targets and a smoke job exist.
- Character names are release nicknames only; they make no technical or security claim.

## 8. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md) / [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [fuzz/README.md](../fuzz/README.md) / [fuzz/README.tr.md](../fuzz/README.tr.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [lab/docs/research/independent-verification-v0.9.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.9.en.md)

**This software is provided as-is; no express or implied warranty is given.**
