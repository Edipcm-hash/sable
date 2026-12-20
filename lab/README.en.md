# Sable Lab — Research Track

> [Türkçe](README.md) | **English**

> **NOT FOR PRODUCTION — RESEARCH / EDUCATION / EXPERIMENT.**
> The designs, code, and vectors in this folder **make no cryptographic security claim**.
> We are studying a newly designed primitive; without independent cryptanalysis it
> cannot be called "secure". Do not encrypt your real data with this code.
>
> Production **Sable** (standard primitives: X25519 + ML-KEM-768, AES-256-GCM)
> is independent of this folder; it does not import or use this code, and does not
> rely on any result found here.

## Purpose

Sable Lab was opened to safely pursue the **research and learning** side of the idea of
"writing our own encryption algorithm from scratch":

- design an original (newly arranged) block cipher,
- document the design openly and reproducibly,
- produce independent reference implementations and test vectors,
- try to break the design: first statistical health, then structural cryptanalysis.

Here, "original" means combining known concepts (Feistel network, ARX, round constants)
in a new arrangement. No cipher is "independent of everything"; the security of a new
design comes not from its originality but from the failure of the attacks mounted
against it. For this reason the output of this track is **not promoted** to production
Sable.

## Current content: SL-128 v0.2

The first experimental cipher: **SL-128** (Sable Lab 128).

| Item | Value |
|---|---|
| Block size | 128 bits (4 × 32-bit words) |
| Key | 256 bits (8 × 32-bit words) |
| Number of rounds | 32 (unchanged in v0.2 as well; for the rationale see the design) |
| Structure | 4-branch Type-2 generalized Feistel + two-lane ARX `F` |
| Whitening | 128-bit pre- and post-whitening XOR |
| Key schedule | 34-block ARX derivation of an 8-word key state |
| Dependency | Rust reference: **zero external crates**; Python reference: standard library only |

Status: **design draft + reference implementation + KAT + statistical measurements +
literature synthesis + 2-round differential candidate**. v0.2 removes the
`RC(4)=RC(39)` round-constant repetition found in v0.1 (all other design elements are
unchanged). Cryptanalysis is at an early stage; there is no security assurance.
v0.1 measurements are a historical record.

## Files

```text
lab/
├── README.md                       this file
├── docs/
│   ├── DESIGN.md                   full SL-128 v0.2 specification and rationale
│   ├── ANALYSIS_v0.2.md            v0.2 measurements, verification and limitations
│   ├── ANALYSIS.md                 v0.1 historical analysis archive
│   ├── LITERATURE.md               sourced literature synthesis + attack/defense table
│   ├── RESEARCH_PLAN.md            next cryptanalysis steps and rules
│   └── research/                   four focused literature notes (GFN, ARX, key schedule, advanced)
├── sl128/
│   ├── Cargo.toml                  dependency-free Rust crate
│   ├── src/lib.rs                  cipher core
│   ├── src/analysis.rs             avalanche, round, bit influence matrix, key schedule measurements
│   ├── src/main.rs                 `kat`, `avalanche`, `survey`, `rounds`, `selftest`
│   ├── examples/integral_probe.rs  empirical integral/balance scan
│   └── tests/sl128.rs              KAT, invertibility, avalanche, influence-matrix tests
├── analysis/                       Python experiments (f_probe, verify_trail, rx_empirical,
│                                   linear_probe, key_schedule_probe, cascada_*)
├── reference/sl128_ref.py          design-independent Python reference
└── vectors/
    ├── sl128_v0.2.txt              current known-answer vectors (9)
    └── sl128_v0.1.txt              archived vectors (old RC; not compatible with v0.2)
```

`lab/tools/` (CASCADA, ArxPy clones, Python 3.12 venv) is not tracked by git;
installation instructions are in `lab/analysis/README.md`.

## Running

```powershell
cd lab\sl128

cargo test --offline                    # 14 Rust tests (including the v0.2 RC uniqueness test)
cargo run --release --offline -- kat    # print KAT vectors
cargo run --release --offline -- avalanche
cargo run --release --offline -- survey  # multi-sample avalanche + bit influence matrix
cargo run --release --offline --example integral_probe  # integral/balance scan
cargo run --release --offline --example trail_verify    # v0.1 3-round candidate (historical)
cargo run --release --offline -- rounds
cargo run --release --offline -- selftest

python ..\reference\sl128_ref.py        # verify the 9 vectors with the independent Python reference

# Python experiments (from the repository root; full list in lab/analysis/README.md)
python lab\analysis\f_probe.py --samples 6000
python lab\analysis\verify_trail.py
python lab\analysis\rx_empirical.py
python lab\analysis\key_schedule_probe.py
python lab\analysis\linear_probe.py        # requires numpy
```

In this development environment, Rust targets `x86_64-pc-windows-gnu` and uses
`rust-lld` as the linker via `.cargo/config.toml` in the root directory. Because the
SL-128 crate uses no external crates, it needs neither `dlltool` nor a network.
(Build notes for production Sable on this machine are in the root
[README](../README.md).)

## Results (summary)

For details see [docs/ANALYSIS_v0.2.en.md](docs/ANALYSIS_v0.2.en.md) and
[docs/LITERATURE.en.md](docs/LITERATURE.en.md). v0.1 figures are a historical record and
do not carry over to v0.2.

### v0.2 measurements (summary)

- With 32 keys/blocks, plaintext avalanche **64.232/128**, key avalanche **63.834/128**;
  influence matrix mean **0.4999** (std 0.0625, 16384 cells); round averages
  1→8.497, 4→55.396, 5→63.313, 32→64.232.
- In F, `Δx=0x80000000 → 0x80c488c0`, p̂≈0.0062–0.0095; F is non-injective.
- CASCADA 2-round candidate: estimated weight **7**, same `Δin/Δout`; in v0.2
  empirical 705/100000≈0.00705 (random keys 0.00700–0.00765). Optimality was not shown.
- Linear: over 2–8 rounds the maximum single-bit |corr| is 0.01296 (none >0.02), mean ~0.0025.
  F maximum |corr| 0.00834 (N=200000).
- Integral: non-constant balanced words only in rounds 1–4; none in rounds 5–10.
- RX (rounds 1–3) and related-key rotation (rounds 1–2) scans: no signal.
- `key_mix_pass` invertibility 2000/2000; **68/68 RC unique, none zero, RC(4)≠RC(39)**.
- KAT: new `sl128_v0.2.txt` 9/9 (Rust and independent Python); Rust lab tests 14/14.

### v0.1 archive results (do not carry over to v0.2)

Initial single-sample measurement (v0.1, 19 December): plaintext 1-bit avalanche **64.430/128**,
key 1-bit avalanche **64.512/128**, key schedule **2174.660/4352**, F avalanche **15.219/32**;
round average 1→8.234, 4→55.906, 5→64.805.

Added on 20 December after the literature review:

- Multi-sample avalanche with 32 random keys/blocks: plaintext **63.893/128**, key
  **64.065/128**; round averages 1→8.412, 4→55.372, 5→63.577, 32→63.893.
- 128×128 bit influence matrix (64 blocks): mean **0.5000**, std 0.0626; consistent
  with the random Binom(64, 0.5) expectation.
- For `F`'s `Δx=0x80000000` difference, the most probable output difference is `0x80c488c0`,
  p≈0.006–0.009 (the same across nine keys); F is **non-injective** (a collision example was found).
- A candidate characteristic with **estimated 2-round weight 7** via CASCADA/SMT:
  `(80000000,0,0,0) → (0,0,80000000,80c488c0)`; empirical p≈0.00777 (100k samples),
  and ~0.0073–0.0081 across four random keys. This does not threaten 32 rounds.
- A **3-round** CASCADA candidate (estimated weight **26.313**):
  `(80000000,0,0,0) → (0,80000000,004007c0,02040204)` (839 s). With `trail_verify`,
  **0 matches** in 2^32 random pairs (model expectation ≈51.5): the candidate could not
  be verified / is invalid. Because the CASCADA weight model is approximate for this
  circuit (`ch_model.error()≈7.94>0`), these weights were **not shown to be optimal**.
- Empirical RX scan (fixed key, α=0, rounds 1–3): no signal in this sample.
- Empirical linear correlation: over 2–8 rounds, single-bit correlations are at noise
  level in 100k samples (no |corr|>0.02); in 1 round there are 64 structural correlations.
- Empirical integral: with 16-bit/20-bit subspaces, non-constant balanced words only
  up to 4 rounds; none in rounds 5–10. No full 32-bit word and no division-property proof.
- Key schedule: every `key_mix_pass` is invertible (2000/2000 tests); in v0.1 an
  **RC(4)=RC(39)** round-constant repetition was found (fixed in v0.2); the first
  related-key rotation scan (rounds 1–2) gave no signal.
- The all-input optimal 2-round search and the 1-round RX SMT search were not completed;
  limitations are in [docs/ANALYSIS.en.md](docs/ANALYSIS.en.md) §7–§8. Independent
  verification: [docs/research/independent-verification.en.md](docs/research/independent-verification.en.md).

**These numbers are not a security proof.** Random-looking output, good avalanche, or
invertibility do not make a new cipher secure. Literature synthesis and priorities:
[docs/LITERATURE.en.md](docs/LITERATURE.en.md), [docs/RESEARCH_PLAN.en.md](docs/RESEARCH_PLAN.en.md).

## Rules

1. No primitive here is used in production Sable or to protect real secrets.
2. A security claim can be discussed, cautiously, only after years of independent
   cryptanalysis and review. "The tests passed" is not a security proof.
3. Negative results (broken rounds, weak-key classes, distinguishers) are not hidden;
   the design version and KAT file are updated.
4. A design change gets a new version number (v0.2, v0.3, ...); old KATs remain in the archive.
5. No code, dependency, or cryptographic material is shared with the production line.
