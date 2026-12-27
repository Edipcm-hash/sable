# Sable

**[English](README.md)** | [Türkçe](README.tr.md)

Sable is a file encryption tool and Rust library built from hybrid post-quantum
primitives. It encrypts files for recipients and can optionally sign a container so
recipients can verify the sender. This is the v1.9 verification and prototype release
(Speedy — Verification & Prototype Release), under the Format-Frozen, Unaudited label. The v1.0 formats and APIs stay
frozen; the release has not been externally tested or independently audited.

> **Status: v1.9, Format-Frozen, Unaudited (Speedy — Verification & Prototype Release).**
> Formats and APIs are frozen; no external testing or independent audit has been done.
> Don't use it for production data or real secrets. See [Security policy](SECURITY.en.md)
> and [Threat model](docs/THREAT_MODEL.en.md).

## Features

- **Hybrid key encapsulation:** X25519 + ML-KEM-768 (FIPS 203), combined with HKDF-SHA-256.
- **Authenticated encryption:** AES-256-GCM over 64 KiB chunks; header, chunk counter and
  final flag are bound as AAD.
- **Optional sender signature (v2):** Ed25519 (RFC 8032) + ML-DSA-65 (FIPS 204);
  both signatures must verify. The signature covers the header, recipient entries and
  every encrypted chunk.
- **Multiple recipients:** each recipient gets a fresh hybrid encapsulation.
- **Delivery helpers:** `sable doctor [--json]` checks version, platform, temp-dir and
  passphrase-file permissions; `sable quickstart` runs a disposable signed
  encrypt → verify → decrypt tour.
- **Local signer trust:** `sable trust add/list/check/remove` manages SHA-256 signer
  fingerprints in a local TSV store. `verify --trusted` and `decrypt --trusted` require
  the signer fingerprint to be present; `--from` still pins an explicit key.
- **Password-protected identities:** Argon2id + AES-256-GCM; public encryption key
  (`.sdrpub`) and public signing key (`.sigpub`) are separate files.
- **Safe file handling:** decrypt writes to a temporary file and publishes it only on
  success; existing output is protected unless `--force` is given.
- **Memory hygiene:** `zeroize` for Sable-owned secrets, explicitly owned Argon2id
  working blocks, AES/HMAC/HKDF/SHA-2 state and x86/x86_64 GHASH/Polyval state;
  HMAC/HKDF/GHASH/Polyval zeroization comes from the crates' `zeroize` features, while
  the compile-time `ZeroizeOnDrop` assertions cover only the AES-256 and
  SHA-256/SHA-512 cores; `#![forbid(unsafe_code)]`; best-effort page-aligned
  `LockedBuffer`/`LockedKey` for transient plaintext, identity serialization, CEK/KEK,
  shared_x/shared_ml and IKM. The decrypt CLI writes plaintext straight to the
  temporary output file without an intermediate `BufWriter` copy.
  ML-DSA-65 signing uses hedged (randomized) signing, the FIPS 204 default.
  OS/allocator/compiler/dependency copies and long-lived keys are not guaranteed
  wiped; upstream aarch64 PMULL GHASH/Polyval zeroize is not yet implemented. No
  masking/DPA resistance.
- **Script-friendly inspection:** `sable inspect <file> --json` emits a stable JSON
  header summary; `signature_verified` is `null` because inspect never verifies the
  signature; use `verify --json` or `decrypt --json` for a verified result.
- **Signature verification without decryption:** `sable verify <file> [--from <sigpub>]`
  checks a v2 container's Ed25519 + ML-DSA-65 signature without a passphrase or
  recipient key. It validates header, chunk framing and footer, prints the signer
  fingerprint, rejects unsigned v1 and tampered/truncated containers, and can pin the
  expected signer with `--from`.
- **Machine-readable outputs:** `inspect --json`, `verify --json`, `identity --json`
  and `decrypt --json` produce stable JSON for automation; `decrypt --json` prints
  `{"format_version":1|2, "signature_verified":true|false,
  "signer_fingerprint_hex":"hex"|null, "signer_pinned":true|false}` on stdout only on
  success; failures remain on stderr with a non-zero exit and no success JSON.
  In `inspect --json`, `signature_verified` is `null` (not checked); a boolean `true`
  only appears in `verify --json` / `decrypt --json` success output.
  Human-readable output is preserved.
- **In-place AEAD path:** chunk encryption/decryption use in-place AES-256-GCM with
  reusable ciphertext buffers. `examples/transform_bench.rs` is an in-memory throughput
  probe; its numbers are a noisy smoke measurement, not a benchmark guarantee.

## Container at a glance

![Sable v2 container layout: header, recipient entries, encrypted chunks and signature footer](docs/assets/sable-container-v2.en.svg)

The byte-level specification is in [docs/FORMAT.en.md](docs/FORMAT.en.md).
The diagram is current for v1.9; the v2 wire format itself is unchanged.

`sable inspect <file> --json` prints `version`, `suite`, `chunk_size`, `file_id_hex`,
`recipients` (objects with `recipient_id_hex`), `signature_present` and
`signature_verified` (`null`; inspect does not verify signatures). `signature_present`
reflects only the header version: it is `true` for a v2 header even when the footer is
truncated or invalid. Human-readable inspect output is unchanged.

`sable verify <file>` checks the v2 signature over the header, all chunk frames and the
footer's public-key prefix without decrypting anything. `--from <sigpub>` also requires
the signer to match that key. Verification proves that the embedded key signed the
container; it does not prove who owns that key. v1 containers are unsigned and are
rejected by `verify`. A valid signature does not mean the AEAD tag is valid or that
the content is decryptable; `verify` checks only the signature transcript.

`sable verify <file> --json` prints
`{"format_version": 2, "signature_verified": true, "signer_fingerprint_hex": "...",
"signer_pinned": false}` after a successful check. `sable identity <key> --json`
prints `kind` (`recipient` or `signer`), `fingerprint_hex`, `size_bytes`, and
`recipient_id_hex` for recipient keys. JSON is printed only on success; human-readable
output is unchanged.

## Build

Requires Rust 1.87 or newer. Dependencies are pinned in `Cargo.lock`.

```powershell
cargo build --release
target\release\sable.exe --version
```

On Windows GNU toolchains, `scripts/build.ps1` configures the local `dlltool` and build
paths: `.\scripts\build.ps1 build --release --offline`.

The `Platform builds` workflow builds and smoke-tests Linux x86_64 GNU, macOS native
and Windows MSVC packages (`sable-build-*`). v1.9 publishes those packages alongside
the Windows x86_64 GNU release package.

## Quick start

```powershell
# 1. Create an identity. Writes alice.sdrk, alice.sdrpub and alice.sigpub.
target\release\sable.exe keygen --out alice.sdrk

# 2. Show the public-key fingerprints for out-of-band verification.
target\release\sable.exe identity alice.sdrpub
target\release\sable.exe identity alice.sigpub

# 3. Encrypt an unsigned v1 container for a recipient.
target\release\sable.exe encrypt document.txt --to bob.sdrpub

# 4. Encrypt a signed v2 container. Sable asks for alice.sdrk's passphrase.
target\release\sable.exe encrypt document.txt --to bob.sdrpub --sign alice.sdrk -o document.signed.sdr

# 5. Decrypt and require a particular sender public key.
target\release\sable.exe decrypt document.signed.sdr --key bob.sdrk --from alice.sigpub

# 6. Inspect the header. This does not verify the signature or decrypt content.
target\release\sable.exe inspect document.signed.sdr
```

For automation, `--passphrase-file <FILE>` reads the passphrase from a file in
`keygen`, `decrypt` and `encrypt --sign` (on the encryption side it is only used for
`--sign`). Trailing line endings and a UTF-8 BOM are trimmed. On Unix the file's
permissions are checked and group/other access is rejected; on Windows a DACL check
rejects access by Everyone/Authenticated Users/Users/Guests. Avoid passing passphrases
as command-line arguments.

## Compatibility and formats

- v2 reads both v1 (unsigned) and v2 (signed) containers. v1 remains accepted.
- New identities are v2 and include signing keys. v1 identity files still load, but
  cannot be used with `--sign`.
- `--from` requires a signed container whose signer matches the expected `.sigpub`.
  Without `--from`, Sable verifies the signature and prints the signer fingerprint,
  but does not establish who owns that key.
- `decrypt --require-signature` rejects unsigned v1 containers; `--from` additionally
  pins the expected signer key.
- The detailed wire format is in [docs/FORMAT.en.md](docs/FORMAT.en.md).

## Security notes

- This is the v1.9 verification and prototype release. There is no independent cryptographic or security audit or external testing;
  fuzz targets and exploratory timing probes exist, but there is no comprehensive
  fuzzing campaign, side-channel audit or official FIPS/ACVP validation.
- **Sender signatures are optional.** If `--sign` is not used, anyone who knows a
  recipient's public key can create a valid unsigned container. Use `--from` or verify
  the `.sigpub` fingerprint out of band when sender authenticity matters.
- The embedded signer key proves possession of a key, not ownership of an identity.
  Sable provides no PKI, key revocation, rotation or signature freshness/anti-replay.
- `ml-kem 0.3.8` and `ml-dsa 0.1.3` are RustCrypto implementations whose READMEs state
  they have not been independently audited. `ed25519-dalek 3.0.0` and
  `x25519-dalek 3.0.0` are also used (both on the patched `curve25519-dalek 5.1.0`).
- Metadata (file size, recipient count and recipient IDs) is not hidden. There is no
  forward secrecy, no *guaranteed* memory locking (only best-effort
  `LockedBuffer`/`LockedKey`), and no HSM/TPM support. Windows ACL hardening is
  partial: `--passphrase-file` DACL checks and `.sdrk`/temporary-file restrictions
  exist, but full HSM/TPM/key-hiding-level hardening is still absent.
- Wire formats, identity formats, CLI commands and the JSON contract are frozen in v1.0;
  changes require a new major version. "Format-Frozen" is a compatibility target, not a
  security or production-readiness claim.

## Tests

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The v1.9 tree has **67 production tests on Windows and 69 on Unix** (three
Unix-only permission tests): unit, round-trip, signed-container, CLI,
documentation, deterministic robustness, deterministic container known-answer tests
(3 golden digests), official NIST ACVP vector tests (115 ML-KEM-768/ML-DSA-65 cases),
independent primitive vectors (RFC 5869 HKDF-SHA-256, RFC 7748 X25519, RFC 8032
Ed25519, RFC 9106 Argon2id, NIST AES-256-GCM; [`tests/primitive_vectors.rs`](tests/primitive_vectors.rs)),
a truncation matrix ([`tests/truncation_matrix.rs`](tests/truncation_matrix.rs)) and
parameter/guard limits ([`tests/guards.rs`](tests/guards.rs)).
The Test Me v10 smoke adds **86 checks**. The separate
[Sable Lab](https://github.com/Edipcm-hash/sable-lab) `sl128` research crate has 19
tests and its own CI. Fuzz targets (`inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations`,
`valid_structural`) live in
[`fuzz/`](fuzz/README.md); general CI is in
[`.github/workflows/ci.yml`](.github/workflows/ci.yml), and the multi-OS fuzz workflow
(Ubuntu/macOS/Windows, seven targets seeded from the committed corpus in
`fuzz/corpus_seed/`, 180 s/target weekly default) is in
[`.github/workflows/fuzz.yml`](.github/workflows/fuzz.yml). CI also runs the indicative
`timing-probes` job (six dudect probes, 300 s each, continue-on-error), the
`reproducible-windows` job (windows-latest, GNU target, GNU-host Rust 1.100.0
pinned; the two hosted builds are byte-identical, run `52094140380`; the earlier
differences came from the default MSVC-host toolchain emitting a PE timestamp and
PDB GUID on windows-gnu) and
the `osv-scan` job (google/osv-scanner-action, repository-root scan).
The test job also runs `scripts/check_docs.py` for local-link, version, Test Me
count and support-table consistency.

The ACVP vectors are filtered from the official NIST ACVP-Server internal projections;
provenance and hashes are in [`tests/vectors/README.md`](tests/vectors/README.md).
Passing tests and ACVP vectors are not a security proof or a FIPS certification.

An attendant CycloneDX 1.5 SBOM is generated from Cargo metadata:
`python scripts/generate_sbom.py --output sbom.cdx.json`. A snapshot is committed
as [`sbom.cdx.json`](sbom.cdx.json); CI regenerates it and uploads it as a build artifact.

[`deny.toml`](deny.toml) is the dependency policy for `cargo deny check`: RustSec
advisories, license allow-list, duplicate/wildcard bans and registry/git source
restrictions. CI runs this as a separate `deny` job.

`python scripts/check_reproducible.py` builds the release binary twice in separate
target directories with `--remap-path-prefix` and `SOURCE_DATE_EPOCH=0`, then compares
SHA-256. CI runs this as a separate `reproducible` job. This is a controlled,
same-machine/same-toolchain check, not a cross-environment guarantee.
The v1.9 controlled check produced `f648236a…` (1,605,632 bytes); see the v1.9 release
notes for the full hash and scope.

Six exploratory DudeCT timing probes live in
[`examples/timing_probe.rs`](examples/timing_probe.rs); vB-0.7 added the AES-256-GCM
tag-validation and Ed25519 verification probes, and v1.1 added the AES key-bit and
HKDF IKM-bit probes. The v0.5 release notes record
one local single-run baseline; vB-0.7 observations and caveats are in
[docs/SIDE_CHANNEL.en.md](docs/SIDE_CHANNEL.en.md). These are not a constant-time
proof or a side-channel audit.

## Documentation

- [Architecture](docs/ARCHITECTURE.en.md)
- [Wire format](docs/FORMAT.en.md)
- [Threat model](docs/THREAT_MODEL.en.md)
- [Key management and operations](docs/KEY_MANAGEMENT.en.md)
- [GUI prototype](docs/GUI_PROTOTYPE.en.md) — Tkinter prototype, not audited
- [Roadmap](docs/ROADMAP.en.md)
- [Roadmap closure (v1.3–v1.9)](docs/ROADMAP_NEXT.en.md)
- [Test Me — testing and evaluation roadmap](docs/TEST_ME.en.md)
- [v1.0 Stable Untested roadmap](docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md)
- [Release process and checksums](docs/RELEASE_PROCESS.en.md)
- [vB-0.9 release-candidate checklist](docs/RELEASE_CHECKLIST.en.md)
- [v1.0 release checklist and entry gate](docs/V1_RELEASE_CHECKLIST.en.md)
- [v1.0 performance and memory notes](docs/research/v1.0-performance-notes.en.md)
- [Interoperability decision note](docs/INTEROP.en.md)
- [Indicative benchmark](docs/BENCHMARK.en.md)
- [v3 decision record](docs/V3_DECISION.en.md)
- [Credits and acknowledgements](CREDITS.en.md)
- [SMT / formal framing checks](formal/README.md)
- [Fuzz targets](fuzz/README.md)
- [Side-channel probes](docs/SIDE_CHANNEL.en.md)
- [CLI JSON contract](docs/JSON_CONTRACT.en.md)
- [Scripts index](scripts/README.md)
- [Compatibility matrix](docs/COMPATIBILITY.en.md)
- [Security policy](SECURITY.en.md)
- [Support](SUPPORT.md)
- [Contributing](CONTRIBUTING.md)
- [Changelog](CHANGELOG.en.md) and release notes: [v1.9 Format-Frozen, Unaudited (Speedy — Verification & Prototype Release)](release-notes/RELEASE_NOTES_v1.9.en.md), [v1.8 Format-Frozen, Unaudited (Kid Flash — Dependency Migration)](release-notes/RELEASE_NOTES_v1.8.en.md), [v1.7 Format-Frozen, Unaudited (Aqualad — Maintenance Release)](release-notes/RELEASE_NOTES_v1.7.en.md), [v1.6 Format-Frozen, Unaudited (Beast Boy — Decision Release)](release-notes/RELEASE_NOTES_v1.6.en.md), [v1.5 Format-Frozen, Unaudited (Cyborg)](release-notes/RELEASE_NOTES_v1.5.en.md), [v1.4 Format-Frozen, Unaudited (Starfire)](release-notes/RELEASE_NOTES_v1.4.en.md), [v1.3 Format-Frozen, Unaudited (Raven)](release-notes/RELEASE_NOTES_v1.3.en.md), [v1.2 Format-Frozen, Unaudited (Buttercup — Security Update)](release-notes/RELEASE_NOTES_v1.2.en.md), [v1.1 Stable Untested (Blossom)](release-notes/RELEASE_NOTES_v1.1.en.md), [v1.0 Stable Untested (Robin)](release-notes/RELEASE_NOTES_v1.0.en.md), [vB-0.9 Beta (Johnny Bravo)](release-notes/RELEASE_NOTES_vB-0.9-beta.en.md), [vB-0.8 Beta (Edd)](release-notes/RELEASE_NOTES_vB-0.8-beta.en.md), [vB-0.7 Beta (Ed)](release-notes/RELEASE_NOTES_vB-0.7-beta.en.md), [vB-0.6 Beta (Bloo)](release-notes/RELEASE_NOTES_vB-0.6-beta.en.md), [vB-0.5 Beta (Courage)](release-notes/RELEASE_NOTES_vB-0.5-beta.en.md), [vB-0.4 Beta (Benson)](release-notes/RELEASE_NOTES_vB-0.4-beta.en.md), [vB-0.3 Beta (Darwin Watterson)](release-notes/RELEASE_NOTES_vB-0.3-beta.en.md), [vB-0.2 Beta (Rigby)](release-notes/RELEASE_NOTES_vB-0.2-beta.en.md), [vB-0.1 Beta (Mordecai)](release-notes/RELEASE_NOTES_vB-0.1-beta.en.md), [v0.9.0-alpha.1 (Bubbles)](release-notes/RELEASE_NOTES_v0.9.0-alpha.1.en.md), [v0.8.0-alpha.1 (Jake the Dog)](release-notes/RELEASE_NOTES_v0.8.0-alpha.1.en.md), [v0.7.0-alpha.1 (Steven Universe)](release-notes/RELEASE_NOTES_v0.7.0-alpha.1.en.md), [v0.6.0-alpha.1 (Ben Tennyson)](release-notes/RELEASE_NOTES_v0.6.0-alpha.1.en.md), [v0.5.0-alpha.1 (Garnet)](release-notes/RELEASE_NOTES_v0.5.0-alpha.1.en.md), [v0.4.0-alpha.1 (Gumball Watterson)](release-notes/RELEASE_NOTES_v0.4.0-alpha.1.en.md), [v0.3.0-alpha.1 (Dexter)](release-notes/RELEASE_NOTES_v0.3.0-alpha.1.en.md), [v0.2.0-alpha.1 (Samurai Jack)](release-notes/RELEASE_NOTES_v0.2.0-alpha.1.en.md), [v0.1.0-alpha.1 (Finn the Human)](release-notes/RELEASE_NOTES_v0.1.0-alpha.1.en.md) — [all release notes](release-notes/README.en.md)
- [Sable Lab](https://github.com/Edipcm-hash/sable-lab/blob/main/README.en.md) — experimental cryptography research, separate from production Sable and not used by it.

Sable Lab is an independent repository of research and educational material, not part
of this encryption product. It contains SL-128, an experimental block cipher with no
security claim, and its own CI and release notes. Every document has an English and a
Turkish counterpart; use the language switch at the top of a page.

## Test Me

Want to try or evaluate Sable? Start with the [Test Me roadmap](docs/TEST_ME.en.md)
and the black-box smoke script:

```powershell
cargo build --release --locked --offline
python scripts/test_me.py --binary target/release/sable.exe
```

It creates disposable synthetic identities/files in a temporary directory and runs
the **Test Me v10** smoke: 86 checks including exact JSON field sets and error-output
shape. It is a smoke test, not an audit; use only synthetic or expendable data,
never real secrets. The [v1.0 Stable Untested roadmap](docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md)
describes the v1.0 entry gate and post-v1.0 path.

## Test snapshot

![Sable v1.9 test snapshot: 67/69 Rust tests, 86 Test Me checks (v8), 115 ACVP cases, 19/19 Lab tests](docs/assets/test-summary-v1.9.en.png)

![Sable v1.9 fuzz map: seven libFuzzer targets](docs/assets/fuzz-targets-v1.9.en.png)

These are v1.9 engineering snapshots, not a security proof or independent audit.
Sources: [v1.9 release notes](release-notes/RELEASE_NOTES_v1.9.en.md),
[v3 decision](docs/V3_DECISION.en.md) and [Test Me roadmap](docs/TEST_ME.en.md).

## Release names

| Release | Nickname |
|---|---|
| v0.1.0-alpha.1 | Finn the Human |
| v0.2.0-alpha.1 | Samurai Jack |
| v0.3.0-alpha.1 | Dexter |
| v0.4.0-alpha.1 | Gumball Watterson |
| v0.5.0-alpha.1 | Garnet |
| v0.6.0-alpha.1 | Ben Tennyson |
| v0.7.0-alpha.1 | Steven Universe |
| v0.8.0-alpha.1 | Jake the Dog |
| v0.9.0-alpha.1 | Bubbles |
| vB-0.1 Beta | Mordecai |
| vB-0.2 Beta | Rigby |
| vB-0.3 Beta | Darwin Watterson |
| vB-0.4 Beta | Benson |
| vB-0.5 Beta | Courage |
| vB-0.6 Beta | Bloo |
| vB-0.7 Beta | Ed |
| vB-0.8 Beta | Edd |
| vB-0.9 Beta | Johnny Bravo |
| v1.0 Stable Untested | Robin (retroactive) |
| v1.1 Stable Untested | Blossom |
| v1.2 Format-Frozen, Unaudited | Buttercup — Security Update |
| v1.3 Format-Frozen, Unaudited | Raven |
| v1.4 Format-Frozen, Unaudited | Starfire |
| v1.5 Format-Frozen, Unaudited | Cyborg |
| v1.6 Format-Frozen, Unaudited | Beast Boy — Decision Release |
| v1.7 Format-Frozen, Unaudited | Aqualad — Maintenance Release |
| v1.8 Format-Frozen, Unaudited | Kid Flash — Dependency Migration |
| v1.9 Format-Frozen, Unaudited | Speedy — Verification & Prototype Release |

Release nicknames are fan-chosen Cartoon Network character names. No affiliation with
or endorsement by Cartoon Network or Warner Bros. Discovery is implied.

## Repository layout

```text
src/                  Sable library: container, identity, signing, errors, exports
src/main.rs           command-line interface
tests/                round-trip, signed-container and CLI tests
docs/                 architecture, wire format, threat model, roadmaps, Test Me guide
release-notes/        all bilingual release notes and their index
scripts/              Windows GNU build helper, Test Me smoke, SBOM + reproducibility checker
fuzz/                 libFuzzer targets for untrusted input
sbom.cdx.json         CycloneDX 1.5 SBOM snapshot
deny.toml             cargo-deny dependency policy
examples/             exploratory timing probe
```

## License

Sable is dual-licensed under **MIT OR Apache-2.0**; Copyright (c) 2026 Sable contributors.
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE). `publish = false`
remains set in `Cargo.toml` (not published to crates.io); the license applies to source use.
