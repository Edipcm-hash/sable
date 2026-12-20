# SL-128 v0.2 — Design Document

> [Türkçe](DESIGN.md) | **English**

> **SABLE LAB — RESEARCH / EDUCATION. NOT FOR PRODUCTION.**
> This document defines a new experimental block cipher. There is no independent
> cryptanalysis, and there is no security claim. For details see [../README.en.md](../README.en.md).

- **Version:** v0.2 — the only design change: the RC generator, which removes the
  `RC(4)=RC(39)` round-constant repetition of v0.1. The block, key, 32 rounds, GFN, F,
  and key_mix_pass are the same as in v0.1.
- **Status:** v0.2 reference implementation, new KAT, statistical survey, F probe,
  2-round CASCADA candidate, and linear/integral/RX and key schedule checks were
  re-run. Cryptanalysis is at an early stage; there is no security claim.
  v0.1 measurements are a historical record and do not carry over to v0.2.
- **Related:** [ANALYSIS_v0.2.en.md](ANALYSIS_v0.2.en.md), [ANALYSIS.en.md](ANALYSIS.en.md) (v0.1
  archive), [LITERATURE.en.md](LITERATURE.en.md), [RESEARCH_PLAN.en.md](RESEARCH_PLAN.en.md),
  [vectors/sl128_v0.2.txt](../vectors/sl128_v0.2.txt)

## 1. Design goals

- 128-bit block, 256-bit key.
- Simple, dependency-free reference implementation; no table (S-box) lookups, only
  32-bit addition, XOR, constant rotation (ARX). Constant-time behavior was not measured
  in this first version.
- A structure that is learnable and on which cryptanalysis tools can be built.
- **Non-goals:** production security, performance optimization, certification,
  standardization, a constant-time proof, side-channel resistance, online use.

A "completely original and independent of everything" design was not aimed for; that is
not possible anyway. Known ideas used: Type-2 generalized Feistel network, ARX
(add-rotate-xor), a mixer inspired by ChaCha's two-lane rotation sequence, XOR
whitening. The **arrangement** in this document (F, round connections, key schedule,
constants) is new and untested. Originality does not mean security.

## 2. Notation

- All words are 32-bit unsigned integers (u32).
- `+` : addition modulo 2³². `⊕` : bitwise XOR.
- `rol32(x, n)` : 32-bit circular left rotation; `n` in 0..31.
- Byte serialization: the block is 4 words little-endian; the key is 8 words
  little-endian. That is, for a 16-byte block `b[0..16]`, `x0 = LE32(b[0..4])`, ..., `x3 = LE32(b[12..16])`.
- The KAT file uses hexadecimal byte arrays in this order.

## 3. Block state and round function

Block: `(x0, x1, x2, x3) ∈ (u32)^4`.

### 3.1 Mixer F

```text
F(x, k0, k1):
    u ← x + k0
    v ← k1
    u ← u + v ;  v ← v ⊕ u ;  v ← rol32(v, 16)
    u ← u + v ;  v ← v ⊕ u ;  v ← rol32(v, 12)
    u ← u + v ;  v ← v ⊕ u ;  v ← rol32(v, 8)
    u ← u + v ;  v ← v ⊕ u ;  v ← rol32(v, 7)
    return u ⊕ v
```

Note: F need not be invertible; the Feistel structure makes the round invertible.
After the initial `v ← k1` assignment there are four rotation steps. Rust uses
`wrapping_add`; the fixed rotation amounts are less than 32.

### 3.2 Round

Let the subkeys in round `r` be `rk[r] = (a0, a1, a2, a3)` (32-bit). Input
`x = (x0,x1,x2,x3)`, output `y = (y0,y1,y2,y3)`:

```text
t0 = F(x1, a0, a1)
t1 = F(x3, a2, a3)
y0 = x1
y1 = x2 ⊕ t0
y2 = x3
y3 = x0 ⊕ t1
```

Inverse round:

```text
t0 = F(y0, a0, a1)
t1 = F(y2, a2, a3)
x0 = y3 ⊕ t1
x1 = y0
x2 = y1 ⊕ t0
x3 = y2
```

This is a 4-branch Type-2 generalized Feistel network (two F calls, branch shift).

### 3.3 Whitening and full encryption

The key schedule produces a 128-bit `pre`, 32 128-bit `rk[0..32)`, and a 128-bit `post`
(see Section 4).

```text
Encrypt_K(P):
    x ← P ⊕ pre
    for r = 0..31:
        x ← Round(x, rk[r])
    return x ⊕ post

Decrypt_K(C):
    x ← C ⊕ post
    for r = 31 down to 0:
        x ← InvRound(x, rk[r])
    return x ⊕ pre
```

The number of rounds in v0.2 is still **32**. This is an initial value; it was not
determined by cryptanalytic justification. In the 4-branch structure, full word-level
dependency is reached in 4 rounds (see ANALYSIS.md); 32 rounds = 8 such cycles. This is
not a proof of a security margin.

## 4. Key schedule

Input: 256-bit key `K = (k0,...,k7)` (little-endian 8×u32).

### 4.1 Constants

```text
GOLDEN = 0x9E3779B9
KS_XOR = 0xA5A55A5A
KEY_ROT[8] = [3, 7, 11, 13, 17, 19, 23, 29]
KS_PASSES = 2
C1 = 0xBF58476D1CE4E5B9
C2 = 0x94D049BB133111EB
```

All constants are public; there are no secret constants. The v0.2 round constant (SplitMix64 finalizer):

```text
z0 = ((KS_XOR << 32) | GOLDEN) XOR n          // 64-bit, n starts from 0
z1 = (z0 XOR (z0 >> 30)) · C1 mod 2^64
z2 = (z1 XOR (z1 >> 27)) · C2 mod 2^64
z3 = z2 XOR (z2 >> 31)
RC(n) = low32(z3) XOR high32(z3)
```

**Difference from v0.1:** the old generator was
`KS_XOR ⊕ rol32(GOLDEN·(n+1), ((7n) mod 31)+1)` and led to the `RC(4)=RC(39)`
repetition. In v0.2, for n=0..=67, all 68 constants are unique and nonzero;
the Rust unit test and `key_schedule_probe.py` confirm this. This change alters all
round keys and KAT values.

### 4.2 Key mixing pass

`key_mix_pass(s, rc)` takes the 8-word state `s` as input and updates it **in place,
in increasing order `j = 0,1,...,7`**:

```text
for j = 0..7:
    r  = ((5·j) mod 31) + 1
    x  = s[(j+1) mod 8]
    k0 = s[(j+3) mod 8] + rol32(rc, r)
    k1 = s[(j+5) mod 8] ⊕ rc
    t  = F(x, k0, k1)
    s[j] ← rol32(s[j] + t, KEY_ROT[j])

s ← (s[1], s[2], s[3], s[4], s[5], s[6], s[7], s[0])   // rotate the word array left by 1
```

**Critical:** the loop is ordered and in place; the indices read by `j` may already
have been updated. This definition is exactly the same in the Rust and Python references.

### 4.3 Generating the blocks

```text
s ← K
for i = 0..33:                                  // 34 blocks: pre + 32 rounds + post
    for p = 0..1:
        rc = RC( i·KS_PASSES + p )
        s ← key_mix_pass(s, rc)
    blocks[i] =
        ( s[0] ⊕ rol32(s[5], 7),
          s[1] + rol32(s[6], 11),
          s[2] ⊕ rol32(s[7], 13),
          s[3] + rol32(s[4], 17) )   (mod 2^32)

pre        = blocks[0]
rk[r]      = blocks[r+1]       (r = 0..31)
post       = blocks[33]
```

The key schedule produces `blocks[0..=33]` in order for `i=0..=33`; after the block is
extracted, `s` continues unchanged into the next iteration. Key expansion produces all
subkeys, including the whitening values in the block cipher.

## 5. Design rationale (hypothesis level)

| Choice | Rationale / status |
|---|---|
| 128-bit block, 4×32 words | Simple ARX implementation; 32-bit word operations are widespread |
| Type-2 GFN | F need not be invertible; Feistel invertibility comes from the structure; two F in parallel |
| 32 rounds | Initial value; 8 full diffusion cycles. No attack analysis yet |
| Two-lane ARX F | Table-free, constant rotation, hardware-friendly; the rotation constants resemble the ChaCha QR convention |
| 128-bit pre/post whitening | The hypothesis that it makes structural constants/symmetries harder to break; no proof |
| 8-word key state + 2 passes per round | Re-mixing of the key state every round; good avalanche in the first measurement (ANALYSIS.md) |
| Round constant formula | Public, deterministic; no known constants; lightweight |
| Full word dependency in 4 rounds | Word-level dependency trace: after 4 rounds every output word is affected by all inputs |

None of these rationales is a cryptographic security proof. In particular, "good
avalanche" and "full diffusion" do not rule out distinguishers.

## 6. Known gaps / prima facie weak points

The following have **not yet been examined**; this is the risk list of the design draft:

1. **Most structural attacks were not performed:** on the differential side, a 2-round
   candidate trail was found and verified (CASCADA weight estimate 7; empirical p≈2^-7).
   The 3-round candidate with weight estimate 26.313 gave 0/2^32 matches in the
   empirical test (not verified; probably invalid). The CASCADA weight model is
   approximate for this circuit (`ch_model.error()≈7.94>0`); therefore these were not
   shown to be optimal.
   Single-bit linear correlation scans (at noise level for 2–8 rounds) and 16/20-bit
   integral/balance scans (non-constant balance only up to 4 rounds) were performed.
   Multi-bit masks, linear hull, zero-correlation, boomerang, algebraic degree,
   division-property proof, and RX/related-key SMT search with the key schedule are
   absent. Details: [ANALYSIS.en.md](ANALYSIS.en.md), [LITERATURE.en.md](LITERATURE.en.md).
2. **Key schedule:** relies on our own ARX mixer; related-key behavior, weak-key classes,
   slide attack, and key equivalence were not examined. Although the key schedule's
   avalanche statistics look good, that is not enough.
3. **Number of rounds:** 32 is an arbitrary starting point. In the literature, generic
   attacks on 4-branch Type-2 GFNs are at the level of 11-round distinction / 16-round
   key recovery (assuming an idealized F); 32 rounds is outside these, but that is not a
   security proof. The best round reached, `r*`, must be measured.
4. **ARX differentials:** a single-bit difference scan of F was performed; for
   `Δx=0x80000000`, output difference `0x80c488c0` was found with p≈0.006–0.009. With a
   fixed input difference, a 2-round candidate was verified; the 3-round candidate could
   not be verified (0/2^32). The all-input optimal 2-round search and the 1-round RX SMT
   search were not completed. For linear cryptanalysis, CASCADA's constant-addition
   partial model (`LinearModelBvAddCt`) is missing, so only empirical scanning could be done.
5. **Algebraic structure:** algebraic normality/degree of F; degree growth with rounds.
6. **Rotational symmetries:** no global symmetry was observed for rotated input under
   the same key. If the input and two subkeys are rotated together, at F level there are
   ~2^-9 matches for r=±1; since the key schedule is not rotation-symmetric, this is not
   a full-cipher RX distinguisher and should be investigated.
7. **Implementation side channels:** constant-time behavior was not measured; although
   Rust and Python appear not to use input-dependent branching, compiler/CPU behavior
   was not verified.
8. **Claimed 256-bit key security:** there is no justification beyond the assumption
   that 2²⁵⁶ brute force is sufficient; there may be structural weaknesses. F is
   non-injective (collision examples found); arguments based on bijective S-boxes do not
   transfer directly.
9. **Round-constant repetition — fixed in v0.2:** in v0.1, `RC(4) = RC(39) = 0x0747f649`
   (block 2/pass 0 and block 19/pass 1); 67 of the 68 constants were unique. In v0.2 the
   new SplitMix64-based generator gives 68/68 unique and nonzero results (Rust test and
   `key_schedule_probe.py`). Old round keys/KAT values are no longer valid. This change
   could not be turned into an attack in the short term; the fix is for hygiene purposes.
10. **First linear/integral measurements (re-run in v0.2):** over 2–8 rounds,
    single-bit linear correlations are at sample-noise level (100k samples, no
    |corr|>0.02). With 16/20-bit structures, a non-constant balanced output word was
    seen only up to 4 rounds; none in 5–10 rounds. No full 32-bit word (2^32 data) and
    no division-property proof. Details: [ANALYSIS_v0.2.en.md](ANALYSIS_v0.2.en.md).

## 7. Parameters and performance (first version)

- Block: 16 bytes; key: 32 bytes.
- 2 `F` calls per round; full encryption 64 `F` + 1 key expansion (34 blocks ×
  2 passes × 8 updates = 544 `F`).
- The reference implementation is deliberately not optimized. No dependency outside `std`.
- Measurement (release) has not been reported yet; it will be added as a research
  question if needed.
- There is no 1.0 target. If this design is ever published, its parameters and version
  number will change after independent analysis.

## 8. Implementation mapping

| Document | Rust (`sl128/src/lib.rs`) | Python (`reference/sl128_ref.py`) |
|---|---|---|
| F | `mix_f` | `mix_f` |
| Round / inverse round | `forward_round` / `inverse_round` | inside `encrypt_block` / `decrypt_block` |
| Key schedule | `expand_key`, `key_mix_pass`, `key_schedule_rc` | `expand_key`, `key_mix_pass`, `key_schedule_rc` |
| Byte conversion | `block_from_bytes`, `block_to_bytes`, `key_from_bytes`, `key_to_bytes` | `bytes_to_words`, `words_to_hex` |
| Avalanche measurement | `analysis.rs`; `sl128 avalanche`, `sl128 rounds` | — (KAT comparison only) |

Rust and Python were written independently; they give the same result on 9 KAT vectors
(`python reference/sl128_ref.py`).

## 9. Test vectors and values

KAT file: [../vectors/sl128_v0.2.txt](../vectors/sl128_v0.2.txt). First vector:

```text
case=zero-key_zero-pt key=0000000000000000000000000000000000000000000000000000000000000000 pt=00000000000000000000000000000000 ct=249256696a0cf1ae2460236ca9d950c1
```

The full list contains 9 vectors (zero, sequential, all-FF, and SplitMix-generated examples).
These vectors check the **correctness of the design** (that tools in the same language
give the same result); they do not prove security. Archive: the v0.1 KAT file
`vectors/sl128_v0.1.txt` was not deleted; it is not verified by the v0.2 reference.

## 10. Change policy

- Design changes get a new `v0.x` version; the KAT file is kept under the new version
  name (the old file is not deleted, it is archived).
- This document is not a security claim; when an attack is found it is published openly
  in ANALYSIS.md and the design is either fixed or withdrawn.
- No output of this track is taken into production Sable without independent review.
