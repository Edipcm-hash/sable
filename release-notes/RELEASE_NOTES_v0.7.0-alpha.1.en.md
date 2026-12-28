# Sable v0.7.0-alpha.1 (Steven Universe) — ALPHA release notes

> [Türkçe](RELEASE_NOTES_v0.7.0-alpha.1.md) | **English**

**Date:** 20 December 2026
**Tag:** `v0.7.0-alpha.1`
**Status:** **ALPHA — not independently audited, do not use in production.**

v0.7 does not change the wire format, cryptographic construction or existing CLI
output. This release brings **`inspect --json`** and **Cartoon Network character
nicknames for every release**.

## 1. `inspect --json`

`sable inspect <file> --json` prints the password-free header summary with stable JSON
fields. Human-readable output is unchanged; there is no new runtime dependency.

```json
{
  "version": 2,
  "suite": 1,
  "chunk_size": 65536,
  "file_id_hex": "…",
  "recipients": [{"recipient_id_hex": "…"}],
  "signature_present": true,
  "signature_verified": false
}
```

| Field | Meaning |
|---|---|
| `version` | Format version (1 unsigned, 2 signed) |
| `suite` | Suite identifier (1: X25519 + ML-KEM-768 / HKDF-SHA-256 / AES-256-GCM) |
| `chunk_size` | Plaintext upper bound per chunk (bytes) |
| `file_id_hex` | Lowercase hex of the 16-byte file identifier |
| `recipients` | Recipient objects, each with `recipient_id_hex` |
| `signature_present` | Whether the v2 signature footer is present (from header version) |
| `signature_verified` | Always `false` — `inspect` does not verify signatures |

`inspect` only parses the header: it performs no authentication, AEAD opening, signature
verification or recipient-key ownership check. `signature_present: true` does not mean
the file has a valid signature. The human-readable note states the same. JSON fields
are produced from the existing `HeaderInfo` values; all string fields are hex
identifiers.

## 2. Release nicknames

Every release has a real, popular Cartoon Network character in parentheses:

| Release | Character |
|---|---|
| v0.1.0-alpha.1 | Finn the Human |
| v0.2.0-alpha.1 | Samurai Jack |
| v0.3.0-alpha.1 | Dexter |
| v0.4.0-alpha.1 | Gumball Watterson |
| v0.5.0-alpha.1 | Garnet |
| v0.6.0-alpha.1 | Ben Tennyson |
| v0.7.0-alpha.1 | Steven Universe |

- GitHub release titles and bodies, release-note/README headings, changelog headings
  and roadmap tables were updated accordingly.
- Existing git tags (`v0.1.0-alpha.1` … `v0.6.0-alpha.1`) were not changed; they are
  permanent release identifiers.
- Nicknames are fan-chosen. No affiliation with, connection to or endorsement by
  Cartoon Network or Warner Bros. Discovery is implied.

## 3. Tests and verification status

| Check | Result |
|---|---|
| Production tests | **35 on Windows, 36 on Unix** (11 unit; unchanged) |
| ACVP vectors | **115 cases** |
| Sable Lab tests | **14/14** |
| Clippy (`-D warnings`) / fmt | clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| `scripts/check_reproducible.py` | two release builds byte-identical (controlled environment) |
| GitHub CI | test, audit, deny and reproducible jobs |
| Independent verification | [independent-verification-v0.7.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.7.en.md) |

JSON field assertions were added to existing CLI tests. The independent verification
report was added before release. Passing tests, ACVP vectors, `cargo deny` or the
reproducibility check is not a security proof.

## 4. Compatibility and dependencies

- Wire format, identity format, cryptographic construction and existing CLI behavior
  are the same as v0.6.0-alpha.1.
- The only new option is `inspect --json`; old `sable inspect <file>` output is
  preserved exactly.
- No new normal or dev dependencies. The SBOM root version becomes `0.7.0-alpha.1`
  (CycloneDX 1.5, 139 components, 140 dependency nodes).
- Fuzz targets, the `cargo deny` policy, the SBOM drift check and the `reproducible`
  CI job remain.

## 5. Known limitations

- **ALPHA; no independent audit.**
- `inspect --json` and human-readable `inspect` do not verify signatures, ask for a
  passphrase or open content; `signature_verified` is always `false`. For real signature
  verification use `decrypt --from`.
- Reproducibility was verified only in a controlled same environment; there is no
  signed release or cross-environment guarantee.
- No comprehensive side-channel measurement, masking review or independent evaluation.
- Memory locking is limited to short-lived buffers and best-effort; no Windows
  ACL/DPAPI/TPM/HSM or long-lived key locking.
- No comprehensive libFuzzer campaign; four targets and a smoke job exist.
- `cargo deny` only warns about duplicate versions.
- Sender signing is optional; without `--from` or an out-of-band-verified `.sigpub`,
  ownership of the signing key is not proven.
- Character names are release nicknames only; they make no technical or security claim.

## 6. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [lab/docs/research/independent-verification-v0.7.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.7.en.md)

**This software is provided as-is; no express or implied warranty is given.**
