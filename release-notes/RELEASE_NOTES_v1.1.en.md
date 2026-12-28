# Sable v1.1 Stable Untested (Blossom) — release notes

> [Türkçe](RELEASE_NOTES_v1.1.md) | **English**

**Date:** 21 December 2026
**Tag:** `v1.1.0`
**Cargo version:** `1.1.0`
**Status:** **Stable Untested — not externally tested or independently audited; do not use in production.**

A maintenance release that preserves the v1.0 format/API/JSON freeze. A license was
selected; memory locking/zeroization coverage expanded; SMT framing checks, a multi-OS
fuzz workflow, new side-channel probes and Test Me v3 were added. Wire v1/v2, identity
v1/v2 and the CLI JSON contract are unchanged.

## 0. Release name

- Nickname of this release: **Blossom** (The Powerpuff Girls).
- The nickname is fan-chosen; no affiliation with or endorsement by Cartoon Network or
  Warner Bros. Discovery is implied. Previous release names and tags are preserved.

## 1. License

- Sable is now dual-licensed under **MIT OR Apache-2.0**; Copyright (c) 2026 Sable contributors.
- [LICENSE-MIT](../LICENSE-MIT) and [LICENSE-APACHE](../LICENSE-APACHE) were added;
  `Cargo.toml` has `license = "MIT OR Apache-2.0"` (`publish = false` remains).
- This closes v1.0's "no license selected" open risk; it is not legal advice.

## 2. Memory locking and zeroization scope

- `LockedKey` now also covers **`shared_x`, `shared_ml` and the HKDF IKM** in addition to
  CEK/KEK; these hybrid shared secrets no longer live in ordinary heap `Vec`s.
- Argon2id working blocks are caller-owned `Vec<Block>` and cleared on success/error.
- `aes`/`aes-gcm`, `argon2`, `ghash`/`polyval`, `sha2` 0.11.3 and `hmac` 0.13 are used
  with `zeroize` features; `hkdf` 0.13 has no separate `zeroize` feature and its HMAC
  state is zeroized through the hmac→digest→sha2/block-buffer drop chain. AES,
  SHA-256/SHA-512 and their state cores have compile-time `ZeroizeOnDrop` assertions.
  GHASH/Polyval state zeroizes on drop in the x86/x86_64 backends.
- **Honest limit:** the upstream aarch64 PMULL GHASH/Polyval backend does not yet
  implement zeroize; no guarantee is made for that platform. No absolute wipe guarantee
  exists for long-lived `Identity`/signing keys, Argon2id blocks, OS/allocator/compiler/
  dependency copies or copies made outside Sable. This is stated explicitly in the docs.

## 3. SMT / formal framing checks

- New [scripts/check_formal.py](../scripts/check_formal.py) uses Z3 (`z3-solver==5.5.0.0`)
  for seven proof obligations: BE32 counter injectivity, nonce injectivity, counter-wrap
  guard, `chunk_length + 16 ≤ u32::MAX`, distinct v1/v2 AAD domains, `domain||counter||final`
  injectivity and HKDF info-label separation.
- Documentation: [formal/README.en.md](../formal/README.md) / [Türkçe](../formal/README.tr.md).
  A `formal` CI job runs the same checks.
- **Limit:** model-level arithmetic/byte-layout proofs; not a proof of the Rust
  implementation, cryptographic primitives or the whole protocol. KAT/roundtrip tests
  remain the model–code bridge.

## 4. Multi-OS / longer fuzz

- `fuzz.yml` now runs an **Ubuntu + macOS + Windows** matrix; each of the six targets gets
  180 s by default (weekly scheduled), with a longer manual dispatch option.
  `cargo-fuzz 0.13.2` is pinned; corpus and crash artifacts are uploaded.
- An initial multi-OS 60 s/target verification run passed on all three runners
  (Actions run 50811206486; an earlier Windows-only ASan DLL failure was fixed by
  adding the MSVC runtime directory to PATH). This is not a long-duration coverage proof.

## 5. Side-channel measurements — not masking

- Two new exploratory DudeCT probes: `aes256gcm_key_bit` and `hkdf_sha256_ikm_bit`
  (six total). Three local runs each had |max t| < 1.5; this is not proof.
- [docs/SIDE_CHANNEL.en.md](../docs/SIDE_CHANNEL.en.md) / [Türkçe](../docs/SIDE_CHANNEL.md)
  were updated with observations, memory scope and limits.
- **Masking was not added:** no side-channel masking or DPA resistance exists for
  AES-GCM/GHASH/HKDF/HMAC/X25519/ML-KEM/ML-DSA. No "comprehensive side-channel/masking"
  claim is made.

## 6. Test Me v3

- `scripts/test_me.py` is now v3 with **55 checks**: help/version status, unpinned
  `verify --json`, v1 `inspect --json`, missing-input error shape and preservation of an
  existing directory output under `--force` were added. Earlier JSON exact-field/type/hex
  and failure-output checks remain.

## 7. Verification summary

| Check | Result |
|---|---|
| Sable Rust tests | **38 Windows / 39 Unix** (unchanged; tests strengthened) |
| Test Me v3 | **55 checks** PASS |
| ACVP | **115 cases** |
| Sable Lab | **19/19**, Python 9/9 |
| SBOM | CycloneDX 1.5, root `sable@1.1.0`, **138 components / 139 nodes**, structural + schema validation |
| Reproducible binary | `002f54043620c194334da1340b07450f67ebf8f4abe62ae426e5ca63185a2d0b` — **1,371,648 B** |
| Formal | 7 SMT obligations UNSAT with Z3 5.5.0 (model-level) |
| Fuzz | 3 OS × 6 target workflow; initial 60 s/target run 50811206486 passed on all three; longer campaign scheduled |
| Side channel | 6 exploratory DudeCT probes; new two run three times locally; no masking |
| CI | test, windows-test, audit, deny, reproducible, formal; multi-OS fuzz is separate |
| Independent verification | [docs/research/independent-verification-v1.1.en.md](../docs/research/independent-verification-v1.1.en.md) |

## 8. Known limits

- **No external test/audit:** "Stable Untested" is not a security approval or production
  suitability claim; no independent external evaluation or certification.
- **No code signing/SLSA:** only the Windows x86_64 GNU artifact is published; other
  platforms need separate builds/tests.
- **Formal SMT limit:** model-level only; not proof of Rust code/crypto primitives/protocol.
- **Fuzz limit:** multi-OS workflow and schedule exist; no long/proven coverage guarantee.
  The Windows runner passed this 60 s smoke after the ASan PATH fix; long campaigns are
  still unproven.
- **No side-channel masking:** exploratory measurements only; no DPA/masking/comprehensive
  side-channel evaluation.
- **Memory:** best-effort locks; no absolute wipe guarantee for OS/allocator/compiler/
  dependency copies or long-lived keys; aarch64 GHASH/Polyval zeroize is upstream-missing.
- **Scope:** Windows ACL/DPAPI/TPM/HSM, KMS/key rotation, full ACVP/FIPS certification
  are absent.
- v1.1 is a starting point for independent evaluation, not a security approval.

## 9. References

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.en.md](README.en.md) / [release-notes/README.md](README.md)
- [Changelog (English)](../CHANGELOG.md#english) / [Changelog (Türkçe)](../CHANGELOG.md#turkce)
- [LICENSE-MIT](../LICENSE-MIT) / [LICENSE-APACHE](../LICENSE-APACHE)
- [formal/README.md](../formal/README.md) / [Türkçe](../formal/README.tr.md)
- [docs/SIDE_CHANNEL.en.md](../docs/SIDE_CHANNEL.en.md) / [Türkçe](../docs/SIDE_CHANNEL.md)
- [docs/TEST_ME.en.md](../docs/TEST_ME.en.md) / [Türkçe](../docs/TEST_ME.md)
- [docs/COMPATIBILITY.en.md](../docs/COMPATIBILITY.en.md) / [Türkçe](../docs/COMPATIBILITY.md)
- [docs/JSON_CONTRACT.en.md](../docs/JSON_CONTRACT.en.md) / [Türkçe](../docs/JSON_CONTRACT.md)
- [docs/RELEASE_PROCESS.en.md](../docs/RELEASE_PROCESS.en.md) / [Türkçe](../docs/RELEASE_PROCESS.md)
- [docs/research/independent-verification-v1.1.en.md](../docs/research/independent-verification-v1.1.en.md)
- [Sable Lab v1.1.0](https://github.com/Edipcm-hash/sable-lab/releases/tag/v1.1.0)

**This software is provided as-is under the terms of MIT OR Apache-2.0.**
