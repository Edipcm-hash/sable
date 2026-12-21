# Fuzz targets

> **English** | [Türkçe](README.tr.md)

The `fuzz/` crate contains libFuzzer targets for untrusted input to Sable's parsing
and decryption layer:

- `inspect` — container header parsing.
- `decrypt` — complete v1/v2 container processing against a generated recipient identity.
- `public_keys` — raw/text public-key decoding for recipient and signer keys.
- `identity` — password-free `.sdrk` header parsing (`inspect_identity_header`).
- `verify` — v2 signature verification without decryption (`verify_signature`).
- `valid_mutations` — applies the fuzz input as XOR mutations over a fixed, valid
  signed v2 container and runs `inspect`, `verify_signature` and `decrypt_with_info`;
  the first `container.len()` input bytes are used; this reaches parser/AEAD paths
  that fully random input rarely reaches. The manifest registers it as a `[[bin]]`
  target alongside the other five.

Run locally (nightly toolchain and `cargo-fuzz` required; Linux/macOS or Windows MSVC):

```powershell
cargo install cargo-fuzz --locked
cargo +nightly fuzz run inspect
cargo +nightly fuzz run decrypt
cargo +nightly fuzz run public_keys
cargo +nightly fuzz run identity
cargo +nightly fuzz run verify
cargo +nightly fuzz run valid_mutations
```

The multi-OS workflow (`.github/workflows/fuzz.yml`) runs Ubuntu, macOS and Windows
runners for all six targets: 180 s per target by default on a weekly schedule, with a
longer manual dispatch option; corpus/crash artifacts are uploaded. Pinned
`cargo-fuzz 0.13.2` is installed by the workflow.

`cargo-fuzz` currently cannot link its libFuzzer runtime with this repository's local
`x86_64-pc-windows-gnu` development toolchain; the workflow uses the Windows MSVC
runner for the Windows leg. The deterministic mutation tests in
`tests/robustness.rs` run on all supported CI platforms as a lightweight regression
net; they do not replace coverage-guided fuzzing.

Corpus and artifact directories are ignored by git.
