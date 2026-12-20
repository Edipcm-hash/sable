# SL-128 v0.2 — Measurement and Verification Note

> [Türkçe](ANALYSIS_v0.2.md) | **English**

**Date:** 20 December 2026 — Sable v0.2.0-alpha.1
**Status:** Research note; not a security proof. SL-128 v0.2 is not for production.

## 0. What changed from v0.1?

SL-128 v0.2 changes v0.1's **round constant generator**; the block/key sizes, number of
rounds (32), GFN structure, F, key mixing pass, and all other constants are the same.

In v0.1 the repetition `RC(4) = RC(39) = 0x0747f649` had been found. In v0.2 the RC
generator was moved to the SplitMix64 finalizer; all of the first 68 generated constants
(n=0..=67) are unique and nonzero. This change **changes all key schedules and all
ciphertexts**. Therefore:

> **The numerical measurements in v0.1 ANALYSIS.md are not valid for v0.2.** This document
> contains new measurements made on v0.2; the old document remains as a historical record.

New generator:
`RC(n) = low32(z) XOR high32(z)`, where `z = SplitMix64_final( (KS_XOR<<32 | GOLDEN) XOR n )`.
The full definition is in [DESIGN.en.md](DESIGN.en.md) §4.1.

### Verifications performed in v0.2

| Check | Result |
|---|---|
| Rust lab tests | **14/14** (7 unit + 7 integration; including the RC uniqueness/repetition test) |
| Independent Python reference | new `sl128_v0.2.txt` vectors: **9/9** |
| RC uniqueness | 68/68 unique, none zero, RC(4)≠RC(39) |
| key_mix_pass invertibility | 2000/2000 |
| CASCADA model ↔ Python reference | same at 0,1,2,4,8 rounds |
| `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` | clean |

The old KAT file `lab/vectors/sl128_v0.1.txt` is preserved in the archive; the v0.2
reference does not verify it (different RC). The new file `lab/vectors/sl128_v0.2.txt`
and the default Python reference use this new file.

## 1. Statistical health (`sl128 survey`, `rounds`)

`cargo run --release --offline -- survey` (32 random keys/blocks):

| Measurement | Result |
|---|---|
| Plaintext avalanche mean | **64.232/128** (sample mean 63.195–65.109, std 0.459; bit range 44–85) |
| Key avalanche mean (8 keys/blocks) | **63.834/128** (63.207–64.348; bit range 43–83) |
| 128×128 bit influence matrix (64 blocks, 16384 cells) | mean **0.4999**, std 0.0625, min 0.2656, max 0.7500 |
| Influence-matrix cell distribution | <0.40: 864; >0.60: 803 |
| Round average (32 samples) | 1→8.497, 2→23.981, 3→40.001, 4→55.396, 5→63.313, 6→63.959, 8→63.925, 16→63.873, 32→64.232 |

For a random 128-bit output the expected avalanche is 64; the influence-matrix cells are
consistent with Binom(64,0.5). This is not a security proof.

## 2. F differential and 2-round candidate trail

`f_probe.py --samples 6000`: over 6 sample keys (with different first-round keys), the
best single-bit difference is `Δx=0x80000000 → Δout=0x80c488c0`; p̂ **0.00617–0.00950**.
F is non-injective (for example, with the first-round key,
`F(0x0001594b)=F(0x00018a2c)=0xa1822285`). For rotated input under the same key there is
no global rotational symmetry; when input+two subkeys are rotated together, ~33–34/20000
matches are seen at r=1 and r=31 (F level, not full-cipher symmetry).

`CASCADA` targeted search (v0.2 model, same fixed sample key; `ch_model.error()≈8.3985`):
for 2 rounds and `Δin=(80000000,0,0,0)`, the candidate with **estimated weight 7**:

```text
Δin  = 80000000 00000000 00000000 00000000
Δout = 00000000 00000000 80000000 80c488c0
```

`verify_trail.py` (v0.2): sample key **705/100000 = 0.00705**; four random keys
0.00700–0.00765 (20k samples/key). Theoretical model 2^-7≈0.0078125; a sampling
deviation of this magnitude is possible. The CASCADA weight model is approximate
(`ch_model.error()>0`); **the weight is not shown to be optimal** and this is not an
attack on 32 rounds.

### Caveat carried over from v0.1 (not re-searched for v0.2)

In v0.1, the 3-round candidate with weight estimate 26.313 gave **0 matches** in 2^32
samples with `trail_verify` (model expectation ≈51.5) and was not verified. That
candidate belonged to the v0.1 key schedule; the 3-round CASCADA search was not re-run
in v0.2. Hence there is no 3+ round differential result for v0.2.

## 3. Linear correlation (`linear_probe.py`)

Settings: for F, N=200000 × 3 keys; for the full cipher, N=100000, 2–8 rounds, single-bit
masks, one fixed key.

| Measurement | v0.2 result |
|---|---|
| F max |corr| (sample/first-round key) | **0.00765**; across three keys 0.00725–0.00834 |
| F mean |corr| | 0.00173–0.00185 (random reference ~0.0017–0.002) |
| Full cipher 2–8 rounds max |corr| | **0.01214–0.01296** |
| Full cipher 2–8 rounds mean |corr| | 0.00250–0.00254 |
| Number of cells with |corr|>0.02 | 0 (every round and F) |

The sampling floor of the single-bit scan is ~0.014; differences below this table are
not a security proof. Multi-bit masks, linear hull, zero-correlation, and CASCADA linear
SMT were not done in this round either; CASCADA's `LinearMask` does not support the
constant-addition partial model `BvAdd_{·,c}`.

## 4. Integral / balance (`integral_probe`)

With 16-bit lower/upper and 20-bit subspaces, rounds 1–10 were scanned. Non-constant
balanced output words were observed **only in rounds 1–4**; there is no candidate in
rounds 5–10. For x0, r=1→word 3, r=2→word 2, r=3→word 1, r=4→word 0; x1 and x2 extend
similarly up to 3 rounds, x3 up to 3 rounds. This is not a division-property proof; the
full 32-bit word (2^32 blocks) was not scanned.

## 5. RX and related-key scans

- `rx_empirical.py`: fixed key, α=0, rounds 1–3, r∈{1,2,3,7,8,12,16,24,31},
  20k samples/configuration: **no configuration had a repetition >1/20000**; no signal.
- `key_schedule_probe.py`: 68 constants unique/nonzero; `key_mix_pass` invertible
  2000/2000; for 6 special/symmetric keys, 34 blocks unique, no zero blocks;
  `K'=rol(K,r)`, `P'=rol(P,r)` (r∈{1,8,16,31}, rounds 1–2) at 20k samples best
  repetition 1/20000. This is a very small slice of the related-key space.

## 6. Scope and next work

This note does not claim that all of v0.1's analyses were reproduced in v0.2.
Re-run for v0.2: statistical survey, F probe, 2-round CASCADA targeted search +
empirical verification, linear single-bit scan, integral balance scan, RX scan, key
schedule probes, KAT and Rust/Python tests.

Not yet done: 3+ round CASCADA searches, all-input optimal searches, multi-bit
linear/linear hull/zero-correlation, boomerang, DL, division-property/MP, algebraic
degree, and related-key SMT with CASCADA. There is no 32-round security margin or proven
security. The design is still experimental.
