# SL-128 v0.1 — Initial Analysis Note

> [Türkçe](ANALYSIS.md) | **English**

> **HISTORICAL v0.1 RECORD.** The round-constant generator was changed in v0.2; all
> numerical measurements in this document belong to v0.1 and **are not carried over
> to v0.2**. v0.2 measurements:
> [ANALYSIS_v0.2.en.md](ANALYSIS_v0.2.en.md).

> **Not cryptanalysis; not a security proof.** This note records the initial
> statistical health checks of the design and how weak a piece of evidence they are.
> SL-128 is a newly designed, independently unexamined experimental cipher.

- **Version:** SL-128 v0.1
- **Measurement date:** 2026-12-19
- **Reference implementation:** `lab/sl128` (Rust), independent verification: `lab/reference/sl128_ref.py`
- **Detailed design:** [DESIGN.en.md](DESIGN.en.md)

## 1. What was measured, and how is it reproduced?

```powershell
cd lab\sl128
cargo test --offline
cargo run --release --offline -- avalanche
cargo run --release --offline -- rounds
cargo run --release --offline -- kat
python ..\reference\sl128_ref.py
```

The fixed sample used in the measurements (generated with SplitMix64; no cryptographic purpose):

```text
anahtar     : 5e8dc401bc9d76880c87200a5ed1dbc61ad0e2c9bb9c96bdcd302f9e0f69e31c
düz metin   : 9daa8fa407387a1593d0a1349b5273d5
```

## 2. Full-round avalanche statistics

For a 128-bit output, the expected Hamming distance of a random function is 64 bits.
The table below measures, for the fixed key and plaintext sample, the change produced
by single-bit flips in the output of exactly 32 rounds.

| Measurement | Samples | Min | Max | Mean | Std dev | Expected |
|---|---:|---:|---:|---:|---:|---:|
| Plaintext 1-bit flip (128-bit output) | 128 | 55 | 80 | **64.430** | 5.060 | 64 |
| Key 1-bit flip (128-bit output) | 256 | 49 | 80 | **64.512** | 5.397 | 64 |
| Key schedule 1-bit flip (34 blocks = 4352 bits) | 256 | 2086 | 2256 | **2174.660** | 32.998 | 2176 |
| `F` single-bit input (32-bit output) | 32 | 9 | 20 | **15.219** | 2.891 | 16 |

Interpretation:

- At the full round count, the mean change from flipping either a plaintext bit or a key
  bit is around the expected 64; no anomalous clustering is visible.
- The key-schedule avalanche measurement shows that a single key bit changes on average
  ~2175 bits across all `pre` + 32 round keys + `post` blocks.
- This table is over **a single key and plaintext**. Without sampling many keys/blocks,
  no statistical generalization can be made; moreover, a statistically good appearance
  does not rule out structural attacks at all.

## 3. Per-round average avalanche (plaintext bit flip)

For each plaintext bit, the average of the Hamming distance over 128 bits after `r`
rounds (pre-whitening included, post-whitening excluded). For a 128-bit output, the
expected random mean is 64.0.

| Round | Mean | Round | Mean | Round | Mean | Round | Mean |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 8.234 | 9 | 64.336 | 17 | 64.312 | 25 | 63.750 |
| 2 | 23.539 | 10 | 64.758 | 18 | 64.203 | 26 | 62.828 |
| 3 | 39.891 | 11 | 64.398 | 19 | 64.617 | 27 | 64.320 |
| 4 | 55.906 | 12 | 63.789 | 20 | 63.680 | 28 | 64.633 |
| 5 | 64.805 | 13 | 63.055 | 21 | 62.859 | 29 | 63.766 |
| 6 | 66.086 | 14 | 63.461 | 22 | 63.555 | 30 | 64.008 |
| 7 | 65.039 | 15 | 63.961 | 23 | 63.789 | 31 | 64.656 |
| 8 | 63.547 | 16 | 64.398 | 24 | 64.344 | 32 | 64.430 |

Observations:

- In round 1 the distance is low (~8 bits) because the structure applies F to only two
  branches and the branches swap places; this is expected behavior.
- At round 4 the mean reaches 55.9, and at round 5, 64.8; it then fluctuates in the
  range 62.8–66.1. This shows that in the fixed sample the average behavior approaches
  the random value quickly; it is **not a security proof**.
- Upper deviations such as 66.086 at round 6 are noise of a single sample; they should
  not be read as a sign of weakness or strength.

Word-level dependency (assuming F is an ideal mixer, 4 words):

| After round | y0 dependency | y1 | y2 | y3 |
|---|---|---|---|---|
| 1 | {x1} | {x1,x2} | {x3} | {x0,x3} |
| 2 | {x1,x2} | {x1,x2,x3} | {x0,x3} | {x0,x1,x3} |
| 3 | {x1,x2,x3} | {x0,x1,x2,x3} | {x0,x1,x3} | {x0,x1,x2,x3} |
| 4 | all | all | all | all |

This table describes the rate of structural diffusion; not the actual bit-level
dependency of F or distinguishing probabilities.

## 4. Verification results

| Check | Result |
|---|---|
| Rust unit tests (lib) | 6 / 6 passed |
| Rust integration tests | 7 / 7 passed (bit influence matrix test added on 20 December) |
| Full-round invertibility (`decrypt(encrypt(x)) == x`) | 500 random samples + all blocks in the KATs |
| Reduced-round invertibility (0..=32 rounds) | 500 random samples, round = i mod 33 |
| Known-answer vectors (Rust) | 9 / 9 matched |
| Independent Python reference | 9 / 9 vectors verified |
| `sl128 selftest` | 200 random key/block invertibility rounds: OK |
| KAT file | [vectors/sl128_v0.1.txt](../vectors/sl128_v0.1.txt) |

The "independent Python reference" was written in a separate language from the same
design document and is compared with the Rust output; it is not a security verification
across different hardware/compilers.

## 5. What this note does not prove

- Resistance to differential, linear, boomerang, integral, zero-correlation, rotational-XOR,
  algebraic, and related-key attacks.
- A security margin or best trail probability for any number of rounds.
- Constant-timeness / side-channel resistance; `mlock`, hardware behavior, and compiler
  optimizations were not examined.
- Weak-key classes, key equivalence, slide attacks, fixed-point / short-cycle structures.
- Results of statistical randomness test suites (e.g. NIST SP 800-22) — moreover, these
  are not suitable evidence for the security of a block cipher.
- Real performance and memory behavior (not yet measured).

## 6. Next analysis steps

The detailed plan is in [RESEARCH_PLAN.en.md](RESEARCH_PLAN.en.md). Priority order:

1. Expand the avalanche and per-round diffusion sampling to many random keys/blocks.
2. Distinguishing (differential/linear) attack attempts on reduced rounds and probability
   analysis of ARX addition/rounding transitions.
3. Related-key and slide attack attempts against the key schedule.
4. Change the round count/design according to the findings (new version + new KAT).
5. Only after all of this and independent review should security be discussed — this
   line was not designed for production.

---

## 7. Second round of experiments after the literature review (20 December 2026)

Sources and synthesis: [LITERATURE.en.md](LITERATURE.en.md), detailed notes
[research/](research/). Unless stated otherwise, the new numbers in this section were
produced by the Rust release binary (`sl128 survey`) or by the Python scripts under
`lab/analysis/`.

### 7.1 Multi-sample avalanche and the 128×128 bit influence matrix

To reduce the single-fixed-sample fallacy, `sl128 survey` samples 32 random key/block
pairs (deterministic SplitMix fixture; no cryptographic purpose).

| Measurement | Result |
|---|---|
| Plaintext full-round avalanche, 32 samples | Sample means: mean **63.893**, min 63.094, max 64.508, std 0.361; min/max over all bits 45/84 |
| Key full-round avalanche, 8 samples | Sample means: mean **64.065**, min 63.449, max 64.410; min/max over all bits 46/82 |
| Per-round mean (32 samples) | 1: 8.412; 2: 23.927; 3: 39.878; 4: 55.372; 5: 63.577; 6: 64.037; 8: 64.078; 16: 64.080; 32: 63.893 |
| Bit influence matrix (1 fixed key, 64 random blocks, 16384 cells) | mean **0.5000**, min 0.2500, max 0.7344, std 0.0626; <0.40: 845 cells, >0.60: 880 cells |

Comment: The sample mean converges toward ~64; 55.372 at round 4 and 63.577 at round 5.
The bit influence matrix has mean 0.5 and standard deviation 0.0626 ≈ √(0.25/64),
consistent with the Binom(64, 0.5) expectation. The density of cells with extremely
low/high influence is at the random expectation level. These are only **health checks**;
not a cryptographic security proof.

### 7.2 Differential structure of F, collisions, and rotation behavior

`python lab/analysis/f_probe.py --samples 6000` (first-round keys of the sample key
`k0=ba939539`, `k1=9b63beb7`; 6000 samples per bit difference):

| Input XOR difference Δx | Most likely output difference ΔF | Empirical p | Second-best p |
|---:|---:|---:|---:|
| `0x80000000` (bit 31) | `0x80c488c0` | 0.00850 | 0.00467 |
| `0x00008000` (bit 15) | `0x88c080c4` | 0.00317 | 0.00183 |
| `0x00800000` (bit 23) | `0xc080c488` | 0.00267 | 0.00183 |
| `0x00000080` (bit 7) | `0xc488c080` | 0.00200 | 0.00117 |
| `0x00040000` (bit 18) | `0xc6040664` | 0.00183 | 0.00133 |

- For `Δx=0x80000000` the best output difference is **the same in nine different keys**
  (`0x80c488c0`); empirical p is in the range 0.00617–0.00933. This explains why the
  2-round characteristic appears largely key-independent.
- **F is non-injective.** Examples (with the first-round key): `F(0x0000d51c) = F(0x0000e876)
  = 0x99e0c2f1` (x⊕y = `0x00003d6a`); with the fixed key `F(0x0001271c)=F(0x000162bb)`,
  with the zero key `F(0x0000cfc7)=F(0x000120c6)`. So F is not a permutation;
  integral/active S-box arguments that rely on a bijective S-box cannot be carried over
  directly.
- **Rotated input under the same key** (`F(rol(x,r),k0,k1) = rol(F(x,k0,k1),r)`):
  for the tested r∈{1,7,8,12,16,31}, 0/20000 matches (no global rotation symmetry).
- **If the input and both subkeys are rotated together:** 33/20000 matches for r=1,
  34/20000 for r=31; 0 or 1 for the other tested r. This is a weak rotational relation
  at the F level; since the key schedule is not rotation-symmetric, it is NOT a
  full-cipher RX distinguisher, and it needs investigation.
- **Empirical RX scan (fixed key, α=0, x'=rol(x,r)):** 1, 2 and 3 rounds; r∈{1,2,3,7,
  8,12,16,24,31}; 20000 pairs in each configuration. The output RX difference is entirely
  distinct across 20000 samples (best repeat 1/20000). No signal in this sample; a negative
  result is not a security proof, and other α and key masks were not scanned.

### 7.3 Automated XOR-differential trail search with CASCADA

Setup: `lab/tools/CASCADA` (MIT; clone, `lab/tools/` ignored), Python 3.12 venv,
`z3` solver. The model is `lab/analysis/cascada_sl128.py`; it agreed with the Rust/Python
reference at 0, 1, 2, 4, 8 rounds. Fixed-key model: pre-whitening + first r rounds;
key fixed (single-key differential model).

| Search | Result |
|---|---|
| 1–2 rounds, optimal weight over all input differences (`weight` mode) | Did not complete within 300 s; at 2 rounds, weight search among many candidates is hard. `validity` mode produced valid characteristics for 1 round and 2 rounds (weights ~21.28, ~245.58, respectively); these are not optimized, only existence examples. |
| **2 rounds, fixed input difference `(80000000,0,0,0)`** | Found characteristic, CASCADA weight estimate **7**: `(80000000,00000000,00000000,00000000) → (00000000,00000000,80000000,80c488c0)`. 1.3 s. |
| 2 rounds, fixed input difference `(0,80000000,0,0)` | Found characteristic, CASCADA weight estimate **27.228** (246.5 s), output `(004007c0,02040204,00000000,80000000)`. |
| 3 rounds, fixed input difference `(80000000,0,0,0)` | CASCADA candidate, weight estimate **26.313** (839 s): `(80000000,00000000,00000000,00000000) → (00000000,80000000,004007c0,02040204)`. **Empirical verification failed:** 0 matches in 2^32 random pairs (expected ≈51.5); see §8.5. |
| 1-round RX (`RXDiff`), weight search | Did not complete within 300 s; see §7.2 for the empirical RX scan. |

**Methodological caveat (finding of the independent verification agent):** For this
combined ARX circuit, CASCADA's weight model is approximate: `ch_model.error() ≈ 7.9408 > 0`.
According to the CASCADA documentation, the first characteristic produced is proven
optimal only when the error is zero; when error>0, the optimal result is the last element
produced by the generator. Because our script stopped at the first element, the weights
above are **candidate values not shown to be optimal**. The empirical probability of the
"weight 7" trail was nevertheless verified as ≈2^-7. In the new version, the heading/output
was corrected to "found characteristic"; optimality is not claimed.

Empirical verification of the 2-round weight-7 characteristic (`lab/analysis/verify_trail.py`):

| Key | Samples | Matches | p |
|---|---:|---:|---:|
| Sample key | 100000 | 777 | **0.00777** |
| Random-0 | 20000 | 150 | 0.00750 |
| Random-1 | 20000 | 158 | 0.00790 |
| Random-2 | 20000 | 145 | 0.00725 |
| Random-3 | 20000 | 161 | 0.00805 |

Consistent with the theoretical 2^-7 = 0.0078125. Explanation: the difference placed in
x0 moves to x3 in round 1 without entering F (weight 0); in round 2, the `0x80000000`
difference in x3 exits F as `0x80c488c0` with p≈2^-7. This is an expected "delayed active
branch" behavior at 2 rounds; it is not an attack on 32 rounds. To extend this difference
directly into round 3, no high-probability output difference was found for F at input
difference `Δ=0x80c488c0` (highest repeat ~3e-5 in 40k samples). The 3-round candidate
reached via a different path (CASCADA weight estimate 26.313) is given in the table above;
however, it did not occur at that probability in the empirical test (§8.5). **Neither the
2-round nor the 3-round weights are proven optimal**; they are candidate characteristics
found under `ch_model.error()>0`, and the 3-round candidate could not be verified for this
key.

### 7.4 Current verification summary

- Rust tests: **13** (6 unit + 7 integration); `cargo clippy --all-targets -- -D
  warnings` clean; `cargo fmt --check` clean.
- Independent Python reference: **9/9 KAT** vectors verified.
- CASCADA model agrees with the reference at 0,1,2,4,8 rounds for the fixed values.
- New analysis scripts: `sl128 survey`, `lab/analysis/f_probe.py`,
  `verify_trail.py`, `rx_empirical.py`, `cascada_sl128.py`, `cascada_targeted.py`.

### 7.5 Limitations and next steps

The results in this section are still the easiest layer of the cryptanalysis literature:
statistics, an F differential scan, and a 2-round SMT trail. Linear trails, 3+ round
differentials, integral/division property, boomerang/DL, related-key and key-schedule
equivalence analyses were not done. The detailed source synthesis and priority order are
in [LITERATURE.en.md](LITERATURE.en.md) §5. None of the results is a claim about 32 rounds
or production security.

---

## 8. Third round of experiments (20 December 2026, second phase)

The experiments in this section close some of the linear, integral, and key-schedule
questions left open in §7. Again, none of them is a full-cipher security claim.

### 8.1 Empirical linear correlation scan

Script: `python lab/analysis/linear_probe.py` (numpy). For single-bit input masks ×
single-bit output masks, the sample correlation
`corr(a,b) = E[(-1)^{<a,x> ⊕ <b,f(x)>}]` is measured. For a random
function, the expected largest |corr| (with the number of tested cells accounted for)
is on the order of `sqrt(2 ln(M)/N)`; the mean |corr| of all cells is ~`0.8/sqrt(N)`.

| Measurement | N | Highest \|corr\| | Randomness reference | Result |
|---|---:|---:|---:|---|
| F, sample key | 200000 | 0.007400 (input bit 12 → output bit 6) | 0.00833 | none of the 1024 cells >0.02; mean \|corr\| 0.001841 (expected ~0.00178) |
| F, zero key | 200000 | 0.008340 | 0.00833 | none of the 1024 cells >0.02; mean 0.001734 |
| F, random key | 200000 | 0.007250 | 0.00833 | mean 0.001820 |
| SL-128, 1 round | 100000 | 1.000000 (64 cells) | — | Structural: deterministic linear relations arising from branch duplication; not an attack |
| SL-128, 2 rounds | 100000 | 0.012100 | 0.01393 | \|corr\|>0.02: 0; mean 0.002510 |
| SL-128, 3 rounds | 100000 | 0.012500 | 0.01393 | \|corr\|>0.02: 0; mean 0.002533 |
| SL-128, 4 rounds | 100000 | 0.012500 | 0.01393 | \|corr\|>0.02: 0; mean 0.002537 |
| SL-128, 5 rounds | 100000 | 0.012960 | 0.01393 | \|corr\|>0.02: 0; mean 0.002498 |
| SL-128, 6 rounds | 100000 | 0.014220 | 0.01393 | \|corr\|>0.02: 0; mean 0.002504 |
| SL-128, 7 rounds | 100000 | 0.014220 | 0.01393 | \|corr\|>0.02: 0; mean 0.002512 |
| SL-128, 8 rounds | 100000 | 0.012660 | 0.01393 | \|corr\|>0.02: 0; mean 0.002513 |

Comment: At 2–8 rounds all single-bit correlations are at the finite-sample noise level;
the 0.01422 at 6–7 rounds is slightly above the expected maximum for 16384 cells (0.01393)
and was not confirmed by increasing the sample. This is **for single-bit masks, a single
fixed key and ≤100k samples**; multi-bit masks, linear hull and zero-correlation are not
covered. Since at N=100k the randomness baseline of the single-bit scan is ~0.014, only
strong deviations above this threshold can be ruled out; seeing a correlation at random
level (2^-64) requires 2^128 samples. The CASCADA `LinearMask` SMT search could not be
attempted: CASCADA's linear module does not support the partial model for constant
addition `BvAdd_{·,c}` (`ValueError: Linear PartialOpModel of BvAdd_{·, ...} is not implemented`);
the constant additions in F therefore cannot be modeled with the numeric constant
embedded. Also, CASCADA optimizes a single trail and does not give the linear hull sum.
Details and a custom model proposal:
[linear-cryptanalysis.en.md](research/linear-cryptanalysis.en.md).

### 8.2 Empirical integral/balance scan

Tool: `cargo run --release --offline --example integral_probe` (`lab/sl128/examples/`).
All of the lower/upper 16 bits of one word (2^16 = 65536 inputs) or all of the lower 20
bits (2^20 = 1.048.576 inputs) are varied; the XOR sum of the output words after 1..=10
rounds is taken. A word that stays constant trivially has an XOR of zero; therefore words
that are "varying (non-constant) and whose XOR sum is zero" are additionally reported.

| Varying word | Non-constant balanced output words for lower/upper 16 bits and lower 20 bits |
|---|---|
| x0 | 1 round: word 3; 2 rounds: word 2; 3 rounds: word 1; 4 rounds: word 0; 5+ rounds: none |
| x1 | 1 round: word 0; 2 rounds: word 3; 3 rounds: word 2; 4+ rounds: none |
| x2 | 1 round: word 1; 2 rounds: word 0; 3 rounds: word 3; 4 rounds: word 2; 5+ rounds: none |
| x3 | 1 round: word 2; 2 rounds: word 1; 3 rounds: word 0; 4+ rounds: none |

The 16-bit lower/upper halves and the 20-bit lower part gave the same pattern; that is,
the extra bits did not carry the balance beyond 4 rounds for these structures. The balanced
words up to 4 rounds are structural "integral-like" properties explained by the varying
word being carried between branches before it enters F (consistent with the word
dependency trail). In none of the structures tried at 5–10 rounds was a non-constant
balanced word seen. The full 2^32 values of a 32-bit word (64 GiB raw data) were not
scanned in this round; no division-property/bit-based proof was made. Therefore the result
goes no further than "with these structures there is no balance beyond 4 rounds". New
literature: [integral-algebraic.en.md](research/integral-algebraic.en.md) (if any).

### 8.3 Key schedule: invertibility, constants, and the first related-key scan

Script: `python lab/analysis/key_schedule_probe.py`.

- **Invertibility:** The explicit inverse of `key_mix_pass` was applied; for 2000 random
  256-bit states and a random round constant, **2000/2000** returned successfully. Rationale:
  F does not read the updated `s[j]` word; hence the steps can be undone in reverse order
  j=7..0. Each pass and the 256-bit internal state transition are invertible. **This does
  not prove that the 34×128-bit extraction (compression) is collision-free.**
- **Round constants:** In `RC(n), n=0..67` **one repetition** was found:
  **`RC(4) = RC(39) = 0x0747f649`**. These correspond to block 2 / pass 0 and block 19 /
  pass 1, respectively. 67 of the 68 constants are unique, none is zero. This is a design
  flaw (a repeated constant); it has not been shown to turn into an attack in the short
  term, but fixing it is recommended for v0.2.
- **Special keys:** for zero, all-1s, repeated `0x01234567`, repeated `0xdeadbeef`, and
  sequential/`değişken-1` keys, all 34 blocks are unique and none is zero (only these
  classes were scanned).
- **Related-key rotation scan:** `K' = rol(K,r)`, `P' = rol(P,r)`; r∈{1,8,16,31}, 1–2 rounds,
  20k samples: in each configuration the output RX differences are entirely distinct
  (best repeat 1/20000) → no signal in this sample. This is a small part of the
  related-key space; no SMT related-key trail search was done.
- **Round count:** no new attack; 32 rounds unchanged.

### 8.4 Current verification (end of this section)

- Rust lab tests: **13** (6 unit + 7 integration) + `integral_probe` and `trail_verify`
  examples compile.
- `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` clean.
- Production Sable: **18** tests pass.
- Python reference 9/9 KAT.
- New: `linear_probe.py`, `key_schedule_probe.py`, `sl128/examples/integral_probe.rs`.
- CASCADA 3-round search **completed**: for fixed input difference
  `(80000000,0,0,0)` a candidate with weight estimate 26.313 was found (839.3 s); empirical
  verification failed (0/2^32, §8.5), and it was not shown to be optimal. The RX SMT weight
  search did not complete in 300 s; see §7.2 for the empirical RX scan.
- Independent verification agent report: [research/independent-verification.en.md](research/independent-verification.en.md).
  In line with the findings in this report, the "optimal" claims were corrected, a length
  validation was added to the input-difference decomposition, and the use of `Zeroizing`
  in error paths on the production side was strengthened.
- Even the completed ones mean only "no attack was found in these limited experiments".

### 8.5 Empirical test of the 3-round CASCADA candidate

Tool: `cargo run --release --offline --example trail_verify -- <örnek_sayısı>`
(`lab/sl128/examples/trail_verify.rs`; fixed `KEY_HEX` sample key, 3 rounds,
pre-whitening; post-whitening does not change the difference, so the same Δ). Candidate
tested: `Δin=(80000000,0,0,0) → Δout=(0,80000000,004007c0,02040204)`.

| Sample count | Matches | Model expectation (p=2^-26.3126) |
|---:|---:|---:|
| 2^28 = 268.435.456 | **0** | ≈3.2 |
| 2^32 = 4.294.967.296 | **0** | ≈51.5 |

If the model were correct, the probability of zero matches in 2^32 samples would be on
the order of e^{-51.5} (~10^-23). For this single fixed key the candidate's true probability
is far below the CASCADA estimate (probably zero): with the weight model's error margin >0,
it may have missed dependencies. This is a concrete example of the warning in the CASCADA
documentation to "verify the theoretical weight empirically". The 2^32 samples do not cover
all possible pairs; however, for p≈2^-26.3 this observation is a strong rejection. The
2-round weight-7 candidate, however, was separately verified with `verify_trail`. Conclusion:
the 3-round "candidate" should not be used as a distinguisher; more search/verification is
needed. The summary in 8.4 has been updated with this result.
