# Sable v0.1.0-alpha.1 (Finn the Human) — ALPHA release notes

> [Türkçe](RELEASE_NOTES_v0.1.0-alpha.1.md) | **English**

**Date:** 20 December 2026
**Tag:** `v0.1.0-alpha.1`
**Status:** **ALPHA — experimental, no independent audit, do not use in production.**

This is the first Alpha release of the Sable project. It contains two separate parts
together: the production candidate **Sable** (hybrid post-quantum file-encryption MVP)
and the **Sable Lab** research line, completely separate from production (our own
experimental SL-128 block cipher). Nothing here has undergone an independent security
audit.

> **IMPORTANT:** Sable and SL-128 are not safe for protecting real secrets.
> SL-128 in Sable Lab is specifically for **research/learning** purposes and is not
> used by production Sable. No critical data should be encrypted with this release.

## 1. What is in the release?

### 1.1 Sable — hybrid post-quantum file encryption (MVP, alpha)

A file-encryption tool and Rust library for encrypting to a recipient public key:

| Layer | Choice |
|---|---|
| Key encapsulation | **X25519 + ML-KEM-768** hybrid KEM (FIPS 203) |
| Key derivation | HKDF-SHA-256 (RFC 5869) |
| Content encryption | AES-256-GCM, 64 KiB chunked stream, header/counter/final flag in AAD |
| Identity file | Argon2id + AES-256-GCM (`.sdrk`); public key `.sdrpub` |
| RNG | OS CSPRNG (`OsRng`/`getrandom`) |
| Secret memory | `zeroize`; `#![forbid(unsafe_code)]` |

Features: multi-recipient encryption, streaming support for large files, password-protected
identity, output via a temporary file (no output is published on a failed decryption), not
overwriting an existing output by default (`--force` is required).

CLI: `keygen`, `identity`, `encrypt`, `decrypt`, `inspect`.

**Hardening fixes made for this alpha in production Sable:**
plaintext buffers on encryption/decryption error paths are now zeroized with
`Zeroizing` (previously only on the success path); it was documented that `--force` output
replacement is not fully atomic; the documentation stating that structural header errors
return `Format`/`Unsupported` and changes within AEAD scope return `Authentication` was
corrected. The cryptographic design, format, and KAT values are unchanged.

### 1.2 Sable Lab — SL-128 v0.1 research line (non-production)

Our own experimental block cipher, under `lab/`:

- 128-bit block (4×32-bit words), 256-bit key, 32 rounds.
- 4-branch Type-2 generalized Feistel network; two-lane ARX F (addition, XOR,
  16/12/8/7 rotations); 128-bit pre/post XOR whitening.
- A 34-block key schedule (pre + 32 round keys + post) from an 8-word key state through
  2-pass ordered ARX mixing.
- Dependency-free Rust reference, independent Python reference, 9 KAT vectors.
- Tools: `kat`, `avalanche`, `survey`, `rounds`, `selftest`, `integral_probe`,
  `trail_verify`, and Python analysis scripts (below).

**The SL-128 v0.1 design was not changed in this release.** As a result of new
literature and experiments, no break threatening the 32 rounds was found; however, the
known defect below should be fixed in v0.2.

## 2. Research results (summary)

Details: [lab/docs/ANALYSIS.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/ANALYSIS.en.md),
[lab/docs/LITERATURE.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/LITERATURE.en.md),
[lab/docs/research/](https://github.com/Edipcm-hash/sable-lab/tree/main/docs/research/). There are four initial notes + three
second-round notes + an independent verification report (~100 source records, 39
selected sources in the synthesis).

### 2.1 From the literature

- In four-branch Type-2 GFN, word diffusion is optimal (`DRmax=4`) —
  Suzaki–Minematsu, FSE 2010.
- Generic GFN attacks: low-round full plaintext recovery (2–3 rounds;
  ePrint 2026/1519); distinguishing up to 11 rounds under the assumption of a
  non-invertible F, and key recovery up to 16 rounds in the 256-bit key class
  (Özdemir–Rijmen, ePrint 2025/2333). 32 rounds is outside these; these results do not
  prove the actual ARX F or the dependent key schedule.
- GFN PRP/SPRP thresholds are fixed-round theorems; they are not a 128-bit security
  guarantee.
- The differential/linear trail search in ARX (MILP/SAT/SMT), RX, boomerang, integral,
  DL, and algebraic literature was reviewed; we built our own model with CASCADA.

### 2.2 Found in experiments

- **Multi-sample avalanche:** over 32 keys/blocks, plaintext 63.893/128, key
  64.065/128; 128×128-bit effect matrix mean 0.5000 (consistent with the random
  expectation).
- **F differentials:** `Δx=0x80000000 → 0x80c488c0`, p≈0.006–0.009 (the same for nine
  different keys). F is **non-injective** (collision examples).
- **2-round candidate trail confirmed:** CASCADA weight estimate 7;
  `(80000000,0,0,0) → (0,0,80000000,80c488c0)`; empirical p≈0.00777
  (777/100000; ~0.0073–0.0081 for four random keys).
- **3-round CASCADA candidate could not be confirmed:** the candidate with weight
  estimate 26.313 gave **0 matches** in 2^32 random pairs with `trail_verify` (model
  expectation ≈51.5). CASCADA's weight model is approximate for this circuit
  (`ch_model.error()≈7.94>0`); it was not shown to be optimal, nor can the candidate be
  used as a distinguisher.
- **Linear scan:** single-bit correlations at 2–8 rounds are at noise level in 100k
  samples (no |corr|>0.02); 64 structural deterministic correlations at 1 round (not an
  attack). In F, max |corr| ≈0.0074–0.0083 over 200k samples (random reference 0.00833).
  A linear SMT search could not be done because CASCADA's `LinearMask` does not support
  the constant-addition `BvAdd_{·,c}` partial model.
- **Integral/balance:** with 16-bit/20-bit subspaces, non-constant balanced output words
  only up to 4 rounds; none at 5–10 rounds. A full 32-bit word (2^32 blocks) and a
  division-property proof were not done.
- **Key schedule:** `key_mix_pass` is invertible (2000/2000 tests). **Known defect:**
  the round-constant repetition `RC(4) = RC(39) = 0x0747f649` (block 2/pass 0 and block
  19/pass 1). 67 of the 68 constants are unique; none is zero. It could not be turned
  into an attack in the short term; the RC generator should be made repetition-free in
  v0.2.
- **Related-key:** for `K'=rol(K,r)`, `P'=rol(P,r)`, rounds 1–2 show no signal in 20k
  samples. The 34 blocks of 6 special keys are unique, with no zero block. No optimized
  weight search was performed with CASCADA over the full 34-block key schedule.
- Empirical RX scan (fixed key, α=0, rounds 1–3, 9 rotations, 20k samples): no signal
  in this sample.

### 2.3 Not done / open work

- Independent cryptographic audit; formal proof; FIPS/ACVP compliance.
- No proven security for 32 rounds. One can say "no attack found", not "secure".
- A CASCADA constant-addition model was not written for linear/zero-correlation;
  boomerang, DL, algebraic degree/division-property, and full related-key SMT searches
  were not done.
- The all-input optimal 2-round search and the 1-round RX SMT search were not completed.
- The RC constant repetition will be fixed in v0.2; the design was not changed in this
  release.

## 3. Verification and tests

| Check | Result |
|---|---|
| Production Sable tests | **18/18** (5 unit, 9 integration, 3 CLI, 1 documentation) |
| Sable Lab Rust tests | **13/13** (6 unit, 7 integration) + examples compile |
| `cargo clippy --all-targets -- -D warnings` (root and lab) | clean |
| `cargo fmt --check` | clean |
| Independent Python reference | **9/9 KAT** |
| CASCADA model ↔ Python reference | identical at 0, 1, 2, 4, 8 rounds |
| `sl128 survey` measurements | exact match with ANALYSIS.md §7.1 values |
| `f_probe.py --samples 6000` | MSB p≈0.00850, 0x80c488c0; collisions match exactly |
| `verify_trail.py` | 777/100000 matches, p≈0.00777 |
| `key_schedule_probe.py` | RC(4)=RC(39) repetition; invertibility 2000/2000 |
| `integral_probe` | non-constant balance up to 4 rounds; none at 5–10 rounds |
| `trail_verify` (3-round candidate) | 0/2^32 matches → candidate could not be verified |
| Independent verification agent | report: [independent-verification.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification.en.md) |

The independent verification agent also reviewed the repository and tests on 20 December
2026; it confirmed the numerical claims exactly. The methodological/documentation issues
it found were fixed before this release: the CASCADA "optimal" interpretation, full
8-hex-digit validation in the input-difference decomposition, `Zeroizing` on production
error paths, the `--force` atomicity statement, the header error-type documentation, and
the `scripts/build.ps1` `-DenyWarnings` switch. The initial review in that report was on
pre-release commit `d2cac9b` and the ongoing fixes; for the final state, all tests were
rerun before release.

### Reproduction commands

```powershell
# Production Sable
.\scripts\build.ps1 test --offline --quiet
.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings
.\scripts\build.ps1 build --release --offline
.\target\release\sable.exe --version      # sable 0.1.0-alpha.1

# Sable Lab
cd lab\sl128
cargo test --offline --quiet
cargo clippy --offline --all-targets --quiet -- -D warnings
cargo fmt --check
cargo run --release --offline --quiet -- survey
cargo run --release --offline --quiet --example integral_probe
cargo run --release --offline --quiet --example trail_verify
cd ..\..
python lab\reference\sl128_ref.py
python lab\analysis\f_probe.py --samples 6000
python lab\analysis\verify_trail.py
python lab\analysis\rx_empirical.py
python lab\analysis\key_schedule_probe.py
python lab\analysis\linear_probe.py
```

The CASCADA (external, MIT) clone/venv is kept under `lab/tools/` and is not included
in the repository; installation and running: [lab/analysis/README.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/analysis/README.en.md).

## 4. Quick start

```powershell
# Generate an identity (prompts for a password; alice.sdrk + alice.sdrpub)
target\release\sable.exe keygen --out alice.sdrk
target\release\sable.exe identity alice.sdrpub

# Encrypt / decrypt / inspect
target\release\sable.exe encrypt belge.txt --to alice.sdrpub
target\release\sable.exe decrypt belge.txt.sdr --key alice.sdrk
target\release\sable.exe inspect belge.txt.sdr
```

Installation, license note, format details: [README.md](../README.md),
[docs/FORMAT.en.md](../docs/FORMAT.en.md), [docs/ARCHITECTURE.en.md](../docs/ARCHITECTURE.en.md),
[docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md), [docs/ROADMAP.en.md](../docs/ROADMAP.en.md).
Use is for evaluation and research only; for production distribution, gates such as an
independent audit, ML-DSA sender signature, official KAT/ACVP, fuzzing/side-channel, and
certification must be completed.

## 5. Known limitations (summary)

- **No sender authentication** (no ML-DSA signature layer); anyone who knows the
  recipient's public key can produce a file that the recipient can decrypt.
- No metadata privacy; no forward secrecy; no HSM/TPM, Windows ACL hardening. Password
  strength is critical; loss of the password/key is loss of data.
- The libraries used and the combination construction have not been independently
  audited; the `ml-kem 0.2.3` README states that there has been no independent audit.
- SL-128 is an experimental research cipher; its 32 rounds do not rest on a justified
  security proof. The RC constant repetition is a known defect.
- Format v1/SL-128 v0.1 are pre-alpha experimental; no backward-compatibility guarantee.
- The license has not yet been determined (`publish = false` in the source).

## 6. Source code / attribution

This repository: the `sable` and `lab/sl128` Rust crates; the Python reference and
analysis scripts; documentation and tests. For literature citations see
[lab/docs/LITERATURE.en.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/LITERATURE.en.md) and the notes under
`lab/docs/research/`. Detailed production documentation is in the README and under
`docs/`.

There is no independent security audit, academic peer review, or any certification. This
software is provided "as is"; no express or implied warranty is given. To report bugs
privately, see [SECURITY.en.md](../SECURITY.en.md).
