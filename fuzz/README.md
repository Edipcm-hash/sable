# Fuzz targets

> **English** | [Türkçe](README.tr.md)

The `fuzz/` crate contains libFuzzer targets for untrusted input to Sable's parsing
and decryption layer:

- `inspect` — container header parsing.
- `decrypt` — complete v1/v2 container processing against a generated recipient identity.
- `public_keys` — raw/text public-key decoding for recipient and signer keys.
- `identity` — password-free `.sdrk` header parsing (`inspect_identity_header`).
- `verify` — v2 signature verification without decryption (`verify_signature`).

Run locally (nightly toolchain and `cargo-fuzz` required; Linux/macOS or Windows MSVC):

```powershell
cargo install cargo-fuzz --locked
cargo +nightly fuzz run inspect
cargo +nightly fuzz run decrypt
cargo +nightly fuzz run public_keys
cargo +nightly fuzz run identity
cargo +nightly fuzz run verify
```

A short smoke run is available from GitHub Actions: **Actions → Fuzz smoke → Run
workflow**.

`cargo-fuzz` currently cannot link its libFuzzer runtime with this repository's
`x86_64-pc-windows-gnu` development toolchain. The deterministic mutation tests in
`tests/robustness.rs` run on all supported CI platforms as a lightweight regression
net; they do not replace coverage-guided fuzzing.

Corpus and artifact directories are ignored by git.
