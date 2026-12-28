# Sable

> **English** | [Türkçe](README.tr.md)

> **Post-quantum file encryption with a built-in sender signature — one command, one file, one verifiable envelope.**

![15-second Sable demo (Turkish CLI output): encrypt, sign, ASCII armor, verify, decrypt](docs/assets/why-sable-demo.gif)

[![Status: Beta / Experimental](https://img.shields.io/badge/status-Beta%20%2F%20Experimental-d97706)](#status-and-limits)
[![Language: Rust](https://img.shields.io/badge/language-Rust-orange)](https://www.rust-lang.org/)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

**Sable** encrypts a file for one or more recipients with hybrid **X25519 + ML-KEM-768**
key encapsulation and **AES-256-GCM**, and can sign the same container with hybrid
**Ed25519 + ML-DSA-65** — in a single command. If you stop after `encrypt`, you get
confidentiality; add `--sign` and the recipient can verify who produced the file while
decrypting it.

> **Beta / Experimental — not independently audited; do not use for production secrets.**
> The old "Format-Frozen" label is retired: in v2.0 the wire format may still change as
> we learn from users and external review. v1/v2 containers remain readable here.

## What does Sable solve?

- **Harvest-now, decrypt-later risk.** Keys are encapsulated to X25519 **and** ML-KEM-768
  (FIPS 203); breaking one does not break the other. File encryption uses AES-256-GCM
  in 64 KiB authenticated chunks.
- **“Who sent this file?” without a second tool.** age and rage encrypt well but leave
  sender authenticity to a separate tool such as minisign. Sable's v2 container carries
  an Ed25519 **and** ML-DSA-65 signature footer; `decrypt --from <sigpub>` verifies the
  sender while decrypting, and `verify` checks it without a password or key.
- **Pasting a payload into email, chat or a ticket.** `--armor` wraps the container in a
  PEM-like Base64 block; `decrypt`, `verify` and `inspect` detect armor automatically.
- **Local-first privacy.** Identity files are Argon2id-protected (19 MiB, t=2 by default);
  private keys never leave your machine and there is no telemetry or network call at
  runtime.

Sable composes standard primitives; it does **not** invent a cipher. The experimental
SL-128 research lives in the separate
[Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab) repository, is not
part of this crate or binary, and is not used by Sable.

## Why Sable?

| | Sable | age / rage | minisign |
|---|---|---|---|
| Hybrid PQ encryption | ✅ X25519 + ML-KEM-768 | ✅ (age 1.4) | — |
| Built-in sender signature | ✅ Ed25519 + ML-DSA-65 | — (second tool) | ✅ signing only |
| One command, one file | ✅ `encrypt --sign` | separate steps | separate steps |
| Armored text output | ✅ `--armor` | partial | ✅ |

See [Why Sable?](docs/WHY_SABLE.en.md) for the detailed comparison and the
[format specification](docs/FORMAT.en.md) for the exact construction.

## Install in 30 seconds

### One-line release installer (no git clone)

**Linux / macOS**

```sh
curl -fsSL https://raw.githubusercontent.com/Edipcm-hash/sable/main/install.sh | sh
```

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/Edipcm-hash/sable/main/install.ps1 | iex
```

The installers fetch the latest [GitHub release](https://github.com/Edipcm-hash/sable/releases),
pick the right binary for Linux x86_64/ARM64, macOS Apple Silicon/Intel or Windows x64/ARM64, verify it against
`SHA256SUMS` and put `sable` on your PATH. Release ZIPs are also attached directly to
every release. (Windows ARM64 entered in v2.1.1; Linux ARM64 and macOS Intel were
added to v2.1.0 after its initial assets.)

**Homebrew (macOS Apple Silicon/Intel, Linux x86_64/ARM64):**

```sh
brew tap Edipcm-hash/sable
brew trust Edipcm-hash/sable
brew install sable
```

The tap is live at [Edipcm-hash/homebrew-sable](https://github.com/Edipcm-hash/homebrew-sable)
and validated in CI on Linux and macOS 15 with `brew audit --strict --online` plus an
install smoke test. Windows winget manifests are open as
[microsoft/winget-pkgs#519258](https://github.com/microsoft/winget-pkgs/pull/519258)
(2.1.1; validation complete, CLA accepted),
[microsoft/winget-pkgs#519378](https://github.com/microsoft/winget-pkgs/pull/519378)
(2.3.0; validation complete),
[microsoft/winget-pkgs#519512](https://github.com/microsoft/winget-pkgs/pull/519512)
(2.4.0; validation complete),
[microsoft/winget-pkgs#519604](https://github.com/microsoft/winget-pkgs/pull/519604)
(2.5.0; validation complete) and
[microsoft/winget-pkgs#519774](https://github.com/microsoft/winget-pkgs/pull/519774)
(2.6.0; checks 01–07 pass, 08–10 pending at the time of writing); none is merged yet.
See [packaging](packaging/README.md).

**Cargo (crates.io — v2.6.0 published):**

```sh
cargo install sable-cli --version 2.6.0
# or: cargo install sable-cli
# or, with cargo-binstall: cargo binstall sable-cli
```

The crate is **`sable-cli`** and installs the `sable` binary. The crates.io name
`sable` is owned by an unrelated game engine, so `cargo install sable` is not this
project. Verified from crates.io: `cargo install sable-cli --version 2.6.0`
installed `sable 2.6.0 (Beta / Experimental)`. Git fallback:

```sh
cargo install --git https://github.com/Edipcm-hash/sable --locked --bin sable
```

## Quickstart

```sh
# 1. Create an identity: alice.sdrk (private), alice.sdrpub (encryption), alice.sigpub (verification)
sable keygen --out alice.sdrk

# 2. Encrypt AND sign in one command
sable encrypt report.pdf --to alice.sdrpub --sign alice.sdrk -o report.pdf.sdr

# 3. Decrypt and require Alice's signature
sable decrypt report.pdf.sdr --key alice.sdrk --from alice.sigpub -o report.pdf

# 4. Verify the sender without decrypting or needing a password
sable verify report.pdf.sdr --from alice.sigpub
```

`keygen` asks for a passphrase interactively. For scripts/CI, pass
`--passphrase-file <private-file>`.

### ASCII armor (email / chat friendly)

```sh
sable encrypt report.pdf --to bob.sdrpub --sign alice.sdrk --armor -o report.pdf.sdr.asc
sable verify report.pdf.sdr.asc --from alice.sigpub
sable decrypt report.pdf.sdr.asc --key bob.sdrk --from alice.sigpub -o report.pdf
```

The armored file starts with `-----BEGIN SABLE MESSAGE-----` and ends with
`-----END SABLE MESSAGE-----`; it is the same authenticated container, just Base64 wrapped
for text channels. Armor is not encryption by itself — sign or verify the sender through
a trusted channel.

### SSH keys (classical-only)

`-R` accepts an `ssh-ed25519` public key and encrypts to it via a converted X25519 key;
`--ssh-key` decrypts with the matching OpenSSH Ed25519 private key (encrypted keys work
with `--passphrase-file` or a prompt):

```sh
sable encrypt report.pdf -R ~/.ssh/id_ed25519.pub --sign alice.sdrk --armor -o report.pdf.sdr.asc
sable verify report.pdf.sdr.asc --from alice.sigpub
sable decrypt report.pdf.sdr.asc --ssh-key ~/.ssh/id_ed25519 --from alice.sigpub -o report.pdf
```

**This recipient path is explicitly classical-only: suite 2 uses X25519, not ML-KEM.**
An Ed25519 SSH key has no ML-KEM secret half, so recipient confidentiality is not
post-quantum; the sender signature (`--sign`) remains hybrid Ed25519 + ML-DSA-65.
Sable `.sdrpub` and SSH recipients cannot be mixed in one container. RSA/ECDSA SSH keys
are rejected. Details and limits: [SSH keys](docs/SSH_KEYS.en.md).

### OpenPGP signing (v2.4.0)

`sable openpgp-sign` creates detached (binary or `--armor`), clearsigned and signed-only
OpenPGP signatures with an explicitly supplied secret key (SHA-256).
`openpgp-encrypt --sign-key` adds an OpenPGP signature before encryption; the recipient
verifies it with `openpgp-decrypt --verify-key`.

```sh
sable openpgp-sign report.txt --key alice.sec.asc --armor -o report.txt.sig.asc
gpg --verify report.txt.sig.asc report.txt
sable openpgp-encrypt report.txt --recipient bob.asc --sign-key alice.sec.asc -o report.txt.gpg
sable openpgp-decrypt report.txt.gpg --key bob.sec.asc --verify-key alice.asc -o report.txt
```

### OpenPGP password-based messages (v2.5.0)

`sable openpgp-encrypt --symmetric` writes a password-based OpenPGP message
(SKESK v4 + SEIPD v1, AES-256) instead of encrypting to certificates;
`--sign-key` adds an OpenPGP signature. `openpgp-decrypt --symmetric` opens it with
`--passphrase-file` / `--passphrase`, and `--verify-key` requires and verifies an
embedded signature. GnuPG 2.4.9 opens Sable's password messages and Sable opens
GnuPG's, unsigned and signed, in both directions.

```sh
sable openpgp-encrypt report.txt --symmetric --message-passphrase-file pass.txt -o report.txt.gpg
sable openpgp-encrypt report.txt --symmetric --message-passphrase-file pass.txt \
  --sign-key alice.sec.asc -o report.txt.gpg
sable openpgp-decrypt report.txt.gpg --symmetric --passphrase-file pass.txt \
  --verify-key alice.asc -o report.txt
gpg --pinentry-mode loopback --passphrase-file pass.txt --decrypt report.txt.gpg
```

The S2K specifier is iterated-and-salted SHA-256 (not Argon2 and not memory-hard), so
the message password must be strong. Symmetric messages are classical and carry no
Sable hybrid encryption; `--symmetric` and `--recipient` cannot be mixed.

This is classical OpenPGP (RSA/ECDH/EdDSA), not post-quantum and not a Sable sender
signature. Verification is explicit-certificate only; there is no web of trust or
RFC 9980 post-quantum support. Details and limits: [OpenPGP bridge](docs/OPENPGP_INTEROP.en.md).

### Threshold recovery shares (v2.6.0)

`recovery-split` divides an identity passphrase into 2–32 shares with a threshold
(2 or more) using Shamir secret sharing over GF(256); `recovery-combine` reconstructs
the passphrase from any threshold of them and verifies it by opening the `.sdrk` file.

```sh
sable recovery-split --key alice.sdrk --passphrase-file pass.txt \
  --shares 5 --threshold 3 --out-dir recovery-shares
sable recovery-combine --key alice.sdrk \
  --share recovery-shares/share-1-of-5.sable-recovery \
  --share recovery-shares/share-3-of-5.sable-recovery \
  --share recovery-shares/share-5-of-5.sable-recovery -o recovered-pass.txt
```

Shares contain no passphrase verifier, so fewer than `k` shares reveal no information
about the passphrase; any `k` shares are equivalent to the passphrase. This is an
offline aid, not a recovery or escrow service: the `.sdrk` file and `k` shares are both
required, corrupted shares are detected only through the `.sdrk` check, and
`sable passwd` invalidates existing shares. Details and limits:
[Recovery shares](docs/RECOVERY.en.md).

## Status and limits

- **Beta / Experimental.** No independent security audit, no external penetration test,
  no FIPS/ACVP certification. Tests, KATs, fuzz runs and CI are engineering checks, not
  proof. Do not use for production data or real secrets yet.
- **Independent audit status:** on 28 December 2026 applications for independent review
  were submitted. OTF Security Lab submission `#24991` is under review; OSTIF replied
  that it cannot take on Sable at this time (early-stage); the Anthropic OSS Scanner
  enrolment [PR #1935](https://github.com/anthropics/oss-scanner/pull/1935) was closed
  without enrolment. **Nothing has been accepted or completed, no scan was run, and no
  independent audit, external testing or report exists.** See
  [STATUS](docs/STATUS.en.md#independent-audit-status-applications-only).
- **New in v2.6.0:** offline N-of-K threshold recovery shares for the identity
  passphrase (`sable recovery-split` / `sable recovery-combine`); no new dependencies
  and no change to Sable v1/v2 formats. See the
  [v2.6.0 release notes](release-notes/RELEASE_NOTES_v2.6.0.en.md).
- **Also in v2.5.0:** OpenPGP password-based (symmetric) messages:
  `sable openpgp-encrypt --symmetric [--sign-key]` and
  `sable openpgp-decrypt --symmetric [--verify-key]`, interoperable with GnuPG 2.4.9.
  This was additive and did not change Sable v1/v2 formats. See the
  [v2.5.0 release notes](release-notes/RELEASE_NOTES_v2.5.0.en.md).
- The v1.0–v1.9 **Format-Frozen** label was retired in v2.0. Earlier release notes keep
  that historical label; current docs and the binary say **Beta / Experimental**.
- The [threat model](docs/THREAT_MODEL.en.md) lists what is protected and what is not:
  no metadata privacy, no forward secrecy, no anti-replay beyond the container counter,
  no managed key recovery/escrow service (offline N-of-K recovery shares exist), no
  KMS/HSM integration.
- v1/v2 wire containers remain readable, but format stability is no longer promised
  across v2.x while the label is Experimental.

## Verification snapshot

| Check | v2.6.0 |
|---|---:|
| Rust tests (Windows / Unix) | 106 / 108 (`--all-targets`) plus 1 doctest |
| Test Me v11 smoke | 86 checks |
| ACVP vectors | 115 (partial NIST projections) |
| SMT framing checks | 7 |
| Fuzz campaign | v2.2.0: 120 s/target × 7 targets × 3 OS (Ubuntu, Windows, macOS-15); no new v2.3.0–v2.6.0 campaign for the new rpgp/TPM/signing/symmetric/recovery paths |
| SBOM | 255 components / 256 nodes |
| Build-time provenance | 7 CI-built ZIPs (6 platform labels) verified with `gh attestation verify`; local Windows GNU and combined release files are release-file attested |

Full history, release table and how to reproduce these numbers:
[Engineering status](docs/STATUS.en.md). Benchmark numbers:
[BENCHMARK](docs/BENCHMARK.en.md).

## The story behind Sable

This started as a way to learn how modern cryptography is composed
instead of merely called. The project grew through a hybrid KEM, a second signature
layer, locked key buffers, reproducible builds, a local trust store, interop studies
and — after user feedback — a decision to stop freezing the format too early. v2.0 is
the release where we open the distribution and listen more. Read the personal
technical story: [How Sable was built](docs/STORY.en.md).

## Documentation

- [Why Sable?](docs/WHY_SABLE.en.md) · [Format specification](docs/FORMAT.en.md) · [Threat model](docs/THREAT_MODEL.en.md) · [Security policy](SECURITY.en.md)
- [Installation](docs/INSTALL.en.md) · [Key management](docs/KEY_MANAGEMENT.en.md) · [Recovery shares](docs/RECOVERY.en.md) · [SSH key note](docs/SSH_KEYS.en.md)
- [Engineering status](docs/STATUS.en.md) · [Test Me](docs/TEST_ME.en.md) · [Benchmark](docs/BENCHMARK.en.md) · [Compatibility](docs/COMPATIBILITY.en.md)
  - [Release process](docs/RELEASE_PROCESS.en.md) · [Changelog](CHANGELOG.md#english) · [All release notes](release-notes/README.en.md) · [Roadmap closure](docs/ROADMAP_NEXT.en.md)
  - [Release provenance](docs/PROVENANCE.en.md) — GitHub/Sigstore build-time provenance (v2.4.0+) plus release-file attestations; not code signing
  - [age v1 bridge](docs/AGE_INTEROP.en.md) — native X25519, scrypt, ssh-ed25519 and ASCII armor; no age1pq1/ssh-rsa/OpenPGP
  - [OpenPGP bridge](docs/OPENPGP_INTEROP.en.md) — classical public-key and password-based encrypt/decrypt via rpgp; detached/clearsigned/signed-only signing, `--sign-key` signed+encrypted and signed+symmetric messages, explicit-certificate verification; no web of trust or RFC 9980 PQC
  - [TPM-sealed passphrase](docs/TPM.en.md) — optional TPM 2.0-sealed passphrase on Windows/Linux; not hardware-backed Sable keys
- [GUI prototype](docs/GUI_PROTOTYPE.en.md) · [Contributing](CONTRIBUTING.md) · [Support](SUPPORT.md) · [Credits](CREDITS.en.md)

## Acknowledgements

Sable is possible because people gave their time, nicknames and feedback. Thank you:
**Edipcm** (Team Lead), **Xander1**, **GLoi**, **OneOneCat**, **SinaiT**, **Valar1**,
**NeoCode**, **Andar**, **IstariDAT**, **DevKiller**, **C0deGhost**, **SyntaxError**,
**NuLLPo1nt**, **ByteWizard**, **DarkC0der**, **Ph4ntomX**, **R00tKing**, **CyberNinja**,
**H4x0rLord**, **DebugDemon**, **Scr1ptKid**, **B1naryBoy**, **KernelPnc**, **LogicLord**,
**P1xelPirate**, **StackOverlow**, **QueryQueen**, **C0dagon**, **Vo1dWalker**.

Full acknowledgements: [CREDITS](CREDITS.en.md). Sable is fan-named after Cartoon Network
characters; no affiliation or endorsement is implied.

## License

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
