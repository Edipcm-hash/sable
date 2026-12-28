# Sable v0.8.0-alpha.1 (Jake the Dog) — ALPHA release notes

> [Türkçe](RELEASE_NOTES_v0.8.0-alpha.1.md) | **English**

**Date:** 20 December 2026
**Tag:** `v0.8.0-alpha.1`
**Status:** **ALPHA — not independently audited, do not use in production.**

v0.8 does not change the wire format, identity format or existing command output.
This release adds **v2 signature verification without decryption** (`sable verify`)
and the corresponding library API.

## 1. `sable verify`

```powershell
sable verify file.sdr
sable verify file.sdr --from alice.sigpub
```

`sable verify` validates a v2 container's sender signature **without a passphrase,
identity file or recipient key**:

- validates the header and all chunk frames (length, final-chunk flag, truncation
  and trailing data);
- computes the SHA-512 transcript digest over the header + all chunk frames + the
  footer's public-key prefix;
- verifies **both** the Ed25519 **and** ML-DSA-65 signatures in the footer;
- prints the signer's SHA-256 fingerprint.

If `--from <sigpub>` is given, the signer must match that key; a different key is an
error. Without `--from`, the signature is valid but ownership of the key is not
established; compare the fingerprint over a trusted channel.

Rejected cases: unsigned v1 container, corrupt/truncated chunk or footer, invalid
Ed25519/ML-DSA-65 signature, trailing data after the final chunk.

`sable verify` writes no plaintext, does not ask for a recipient identity and does not
decrypt the encrypted content. Verification proves that **the key in the footer signed
the container**; it does not prove who owns that key or that the file is fresh/one-time.
Real ownership requires `--from` or an out-of-band fingerprint comparison.
A valid signature does not mean the AEAD tag is valid or that the content is
decryptable; `verify` checks only the signature transcript.

## 2. Library API

```rust
pub fn verify_signature<R: Read>(input: &mut R) -> Result<SignerPublic>
```

- Returns the embedded signature public key (`SignerPublic`) on success.
- Unsigned v1 containers return `Error::Signature`.
- Format/length errors are `Error::Format`/`Error::Unsupported`; a failed signature
  verification is `Error::Signature`.
- `decrypt_with_info` and `decrypt` behavior is unchanged.

## 3. Release nickname

The character for v0.8.0-alpha.1 is **Jake the Dog** (Adventure Time).

All releases: v0.1.0-alpha.1 (Finn the Human), v0.2.0-alpha.1 (Samurai Jack),
v0.3.0-alpha.1 (Dexter), v0.4.0-alpha.1 (Gumball Watterson), v0.5.0-alpha.1 (Garnet),
v0.6.0-alpha.1 (Ben Tennyson), v0.7.0-alpha.1 (Steven Universe), v0.8.0-alpha.1
(Jake the Dog). Previous release names and git tags are preserved. Nicknames are
fan-chosen; no affiliation with or endorsement by Cartoon Network or Warner Bros.
Discovery is implied.

## 4. Tests and verification status

| Check | Result |
|---|---|
| Production tests | **35 on Windows, 36 on Unix** (11 unit; unchanged) |
| ACVP vectors | **115 cases** |
| Sable Lab tests | **14/14** |
| Clippy (`-D warnings`) / fmt | clean |
| `cargo deny check` | advisories, bans, licenses, sources — passed |
| `scripts/check_reproducible.py` | two release builds byte-identical (controlled environment) |
| GitHub CI | test, audit, deny and reproducible jobs |
| Independent verification | [independent-verification-v0.8.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.8.en.md) |

Verify assertions were added to existing CLI and signing tests: valid v2 signature
(with fingerprint), `--from` pinning, wrong-signer rejection, unsigned v1 rejection,
and corrupt-signature/truncated-footer rejection. The independent verification report
was added before release. Passing tests, ACVP vectors or `cargo deny` is not a security
proof.

## 5. Compatibility and dependencies

- Wire format, identity format, cryptographic construction and existing command
  behavior are the same as v0.7.0-alpha.1.
- New command: `sable verify <file> [--from <sigpub>]`.
- New public API: `sable::container::verify_signature`.
- No new normal or dev dependencies. The SBOM root version becomes `0.8.0-alpha.1`
  (CycloneDX 1.5, 139 components, 140 dependency nodes).
- Fuzz targets, `inspect --json`, `cargo deny`, the SBOM drift check and the
  `reproducible` CI job remain.

## 6. Known limitations

- **ALPHA; no independent audit.**
- `sable verify` validates the signature and that the embedded key signed the file;
  it does not prove key ownership, sender identity, freshness/replay protection or
  revocation. For ownership use `--from` or an out-of-band fingerprint comparison.
- v1 containers are unsigned; `verify` rejects them. `decrypt` continues to read v1.
- `inspect --json` and human-readable `inspect` do not verify signatures;
  `signature_verified` is always `false`. `signature_present` comes only from the
  header version.
- Reproducibility was verified only in a controlled same environment; there is no
  signed release or cross-environment guarantee.
- No comprehensive side-channel measurement, masking review or independent evaluation.
- Memory locking is limited to short-lived buffers and best-effort; no Windows
  ACL/DPAPI/TPM/HSM or long-lived key locking.
- No comprehensive libFuzzer campaign; four targets and a smoke job exist.
- Character names are release nicknames only; they make no technical or security claim.

## 7. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [docs/ROADMAP.en.md](../docs/ROADMAP.en.md) / [docs/ROADMAP.md](../docs/ROADMAP.md)
- [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md) / [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md)
- [SECURITY.en.md](../SECURITY.en.md) / [SECURITY.md](../SECURITY.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [lab/docs/research/independent-verification-v0.8.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.8.en.md)

**This software is provided as-is; no express or implied warranty is given.**
