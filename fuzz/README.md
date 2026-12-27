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
  target.
- `valid_structural` — interprets the fuzz input as a *structural* mutation over a
  fixed, valid signed v2 container. Byte 0 selects the operation: truncate, insert a
  byte, delete a range, duplicate a range, swap two adjacent ranges, or XOR a range;
  the remaining bytes derive position/length/value with clamped, saturating
  arithmetic (no panics). This covers the length-changing corruption classes that
  the XOR-only `valid_mutations` cannot produce, followed by the same `inspect`,
  `verify_signature` and `decrypt_with_info` checks.

Run locally (nightly toolchain and `cargo-fuzz` required; Linux/macOS or Windows MSVC):

```powershell
cargo install cargo-fuzz --locked
cargo +nightly fuzz run inspect fuzz/corpus_seed/inspect
cargo +nightly fuzz run decrypt fuzz/corpus_seed/decrypt
cargo +nightly fuzz run public_keys fuzz/corpus_seed/public_keys
cargo +nightly fuzz run identity fuzz/corpus_seed/identity
cargo +nightly fuzz run verify fuzz/corpus_seed/verify
cargo +nightly fuzz run valid_mutations fuzz/corpus_seed/valid_mutations
cargo +nightly fuzz run valid_structural fuzz/corpus_seed/valid_structural
```

## Latest run

On 27 December 2026, the multi-OS workflow run `52032046784` completed all seven
targets at **180 seconds per target** on Ubuntu, macOS and Windows. That is a timed
run, not a continuous/long campaign; longer scheduled runs still need to accumulate.

## Seed corpus

`fuzz/corpus_seed/` is a committed seed corpus with one directory per target. It was
generated with the repository's built `target/debug/sable.exe` from a throwaway
identity (passphrase `corpus-passphrase-123`, used only by this corpus):

- `public_keys/seed.sdrpub` (recipient key) and `public_keys/seed.sigpub` (signer key);
- `identity/seed.sdrk` (password-protected identity) and `identity/seed.sdrpub`;
- in `inspect/`, `decrypt/`, `verify/`, `valid_mutations/` and `valid_structural/`:
  - `seed-1.sdr` — unsigned v1 container of a 3 KiB text payload;
  - `seed-2.sdr` — signed v2 container of the same payload;
  - `seed-3.sdr` … `seed-5.sdr` — truncated copies cut at three different points
    (v1 at 25 %, the first 8 bytes of v2, v2 at 75 %).

The workflow passes `fuzz/corpus_seed/$target` as the starting corpus to every
`cargo +nightly fuzz run` call, so campaigns start from valid structures. To
regenerate the corpus (a built `target/debug/sable.exe` is required):

```powershell
# from the repository root; TEMP/TMP must point inside the workspace
$work = Join-Path $PWD 'target\corpus-work'
New-Item -ItemType Directory -Force $work, (Join-Path $PWD 'target\tmp') | Out-Null
$env:TEMP = Join-Path $PWD 'target\tmp'; $env:TMP = $env:TEMP
Set-Content -NoNewline -Path (Join-Path $work 'passphrase.txt') -Value 'corpus-passphrase-123'
$unit = "sable fuzz corpus payload 0123456789 ABCDEFGHIJKLMNOPQRSTUVWXYZ`n"
$sb = [System.Text.StringBuilder]::new()
while ($sb.Length -lt 3072) { [void]$sb.Append($unit) }
[System.IO.File]::WriteAllText((Join-Path $work 'payload.txt'), $sb.ToString().Substring(0, 3072))
Push-Location $work
..\..\target\debug\sable.exe keygen --out alice.sdrk --public-out alice.sdrpub --signer-public-out alice.sigpub --passphrase-file passphrase.txt
..\..\target\debug\sable.exe encrypt payload.txt --to alice.sdrpub --output v1.sdr
..\..\target\debug\sable.exe encrypt payload.txt --to alice.sdrpub --sign alice.sdrk --passphrase-file passphrase.txt --output v2.sdr
$v1 = [System.IO.File]::ReadAllBytes('v1.sdr')
$v2 = [System.IO.File]::ReadAllBytes('v2.sdr')
[System.IO.File]::WriteAllBytes('truncated-1.sdr', $v1[0..([math]::Floor($v1.Length * 0.25) - 1)])
[System.IO.File]::WriteAllBytes('truncated-2.sdr', $v2[0..7])
[System.IO.File]::WriteAllBytes('truncated-3.sdr', $v2[0..([math]::Floor($v2.Length * 0.75) - 1)])
Pop-Location
# then copy the files into fuzz\corpus_seed\<target>\ as documented above
```

The multi-OS workflow (`.github/workflows/fuzz.yml`) runs Ubuntu, macOS and Windows
runners for all seven targets: 180 s per target by default on a weekly schedule, with
a longer manual dispatch option; corpus/crash artifacts are uploaded. Pinned
`cargo-fuzz 0.13.2` is installed by the workflow. The committed seed corpus is passed
as the starting corpus on every run; persisting and restoring the weekly corpus
between runs is a known TODO (see the comment in the workflow).

`cargo-fuzz` currently cannot link its libFuzzer runtime with this repository's local
`x86_64-pc-windows-gnu` development toolchain; the workflow uses the Windows MSVC
runner for the Windows leg. The deterministic mutation tests in
`tests/robustness.rs` run on all supported CI platforms as a lightweight regression
net; they do not replace coverage-guided fuzzing.

The seed corpus (`fuzz/corpus_seed/`) is committed to git; the fuzzing-produced
`corpus/` and `artifacts/` directories are still ignored. `fuzz/.gitignore`
re-includes `corpus_seed/` against the repository-root `*.sdr` / `*.sdrk` /
`*.sdrpub` ignore patterns.
