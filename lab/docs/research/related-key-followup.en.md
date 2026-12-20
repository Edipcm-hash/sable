# SL-128 key schedule: A second scan of related-key research

> [Türkçe](related-key-followup.md) | **English**

**Scope.** This supplements the [previous note](key-schedule-design.en.md) and the [design document](../DESIGN.en.md); it reports sources accessed on December 20, 2026, and reference Python computations. There is no attack claim.

## 1. Summary

2022–2026 shows that ARX key schedules cannot be evaluated by avalanche alone: TEA's equivalent keys were rediscovered; periodicity in HIGHT's additive schedule led to a full-round preprint attack in December 2026. Most results are reduced-round, distinguishers, or weak-key classes. In SL-128, I proved that every `key_mix_pass` is invertible; I found the `RC(4)=RC(39)=0x0747F649` collision. No repeated block or boundary state was observed in 293 structured keys; these are not security proofs for 32 rounds.

## 2. Sourced findings

### 2.1 Current status of related-key results

**HIGHT.** Chai and Fan's preprint of December 13, 2026 constructs 29-round related-key boomerang distinguishers from periodicity in the additive key schedule. According to the authors, an adaptive attack recovers the 128-bit key at 32 rounds, including the whitening keys, in a class of `2^103` keys, with modeled `2^65` encryptions and 5 MiB of effective memory; this is an improvement of about `2^58` over 2010. The full-round result relies on modeling; the experiment at 25 rounds on two GPUs is a reduced-round validation [1].

**TEA, XTEA, HIGHT, LEA.** Azimi et al.'s 2022 paper applies a bit-vector differential model for addition by a constant to these ciphers and to SHACAL. It rediscovers that every key in TEA's 64 rounds has three equivalent keys; these are zero-weight trails valid for all keys. In XTEA, the 18-round strong trail has weight 57, and the 27-round weak trail has a total weight of about 46; the weak trail holds for only 7% of keys, and there are no equivalent keys. In HIGHT, the 15-round strong trail has weight 45, and the 14-round weak trail has total weight 27. In LEA-128, strong trails give weight below `128` only up to 4 rounds; weak trails valid across the entire key space reach 7 rounds. In SHACAL-1, no valid 30-round trail was found without eliminating about 900 invalid trails [2].

**Speck, SPARX, ChaCha.** I found no new, full-round, practical related-key key recovery for Speck or SPARX in 2022–2026; this is not a claim of absence. Roh checks some published Speck and CHAM differential trails with SAT; some are invalid even with independent round keys. CHAM-128/128's 47-round related-key trail is valid only up to 7 rounds [3]. Xu et al. remove the Markov assumption and show that round constants in ARX can make some trails impossible [4]. Lee et al.'s 2026 framework incorporates the key schedule into the state space and computes the expected RX probability without the independence assumption; it finds that some of the longest RX trails reported for Speck are inconsistent [5]. For ChaCha, Ghafoori and Miyaji study the 6/7-round permutation with four related keys; they give a distinguisher for ChaCha 6 while finding no deviation in some ChaCha 7 settings [6]. This is not a direct attack on the key schedule of the full ChaCha stream cipher.

### 2.2 Validity, dependence, and modeling

The ARX validity results [3,4] show that multiplying probabilities and summing weights is only heuristic in SL-128. RC and key words are dependent across rounds; a local F RX match does not become a full-cipher RX trail [5]. Boura et al., in turn, search for alternative key schedules for AES with two MILP models; they report that some alternatives underlie full-round boomerang attacks [7]. Alternative key schedules in SL-128 could also be modeled this way; this is not evidence.

### 2.3 Related-key cipher model with CASCADA/ArxPy

`round_based_cipher_ch_search` is the API of CASCADA, which took over from ArxPy, not of ArxPy itself; ArxPy 0.3 uses `round_based_search_RkCh` for related-key, and the README now points to CASCADA [8,9]. CASCADA searches for XOR/RX differential, impossible differential, and related-key characteristics with bit-vector SMT [8]. In RX, use `RXDiff` instead of `XorDiff`; `A` is an alias for `ChModelAssertType`. Usage:

```python
it = round_based_cipher_ch_search(SL128_r, 1, 3, XorDiff,
    A.ValidityAndWeight, A.ValidityAndWeight, "btor",
    extra_cipherchfinder_args={"ks_exclude_zero_input_prop": True},
    extra_findnextchweight_args={"initial_weight": 0})
for tur, ch in it: ...
```

`SL128_r` must be a class implementing the `Cipher` interface: `key_schedule`, `encryption`, and, if necessary, a custom `set_num_rounds`. `CipherChModel` combines key-schedule and encryption characteristics; the key schedule's output differences are tied to round-key differences. According to the CASCADA documentation, the key schedule's number of rounds can be set differently from the encryption's [9]; the difference between 34 blocks and 32 rounds is not an obstacle by itself. However, the existing Python reference does not use this interface: an r-round experiment requires a wrapper that produces `pre + r rk + post` and bit-vector-unrolls both passes and all in-place updates.

The scale is heavy: the full schedule is `34×2×8=544` calls to F. Each F contains five 32-bit additions, and each key update additionally contains two additions; there are about 3,808 additions per key schedule and 320 more in encryption. The documentation notes that searches over complex functions can take days and recommends starting with few rounds [8]. An optimized weight proof over all 34 blocks should not be expected in this round. CASCADA's differential model is for XOR/RX differences; it does not cover additive differences. For equivalence, two key copies must be encoded directly with bit-vector SAT/SMT.

## 3. Concrete tests and small computations for SL-128

### 3.1 Invertibility proof and round constants

At each pass, while `j` is updated, the three indices read, `j+1, j+3, j+5 (mod 8)`, are always different from `j`. When the step is reversed, the current values of the other words are known; F is recomputed and the value is recovered via

`s[j] = ror(s'[j], KEY_ROT[j]) − F(s[j+1], s[j+3]+rol(rc,r_j), s[j+5]⊕rc) (mod 2^32)`

The steps are undone in reverse order `j=7,…,0`, followed by a final right word rotation. This proves that every `key_mix_pass` is a permutation on the 256-bit state; the composition of the two passes is also bijective. In 1000 random passes, inversion succeeded 1000/1000 times. Boundary: `B(s)`, which produces 4 blocks from 8 words, is not injective because it compresses; invertibility prevents loss of the key state but does not rule out collisions in a single 128-bit block. Since `K↦S_i` is bijective at every block boundary, two different master keys cannot reach the same boundary state at the same `i`.

In the RC computation, only 67 of the 68 values for `n=0..67` are distinct: `n=4` and `n=39` give the same value `0x0747F649`; there is no zero or `0xffffffff`. This means that the same `key_mix_pass(·,rc)` function is used in the first pass of block generation for `i=2` and in the second pass of block generation for `i=19`; not all passes of the two blocks are the same. By itself, this does not give a slide attack; the RC generator should be fixed to be repetition-free.

### 3.2 Structured keys and symmetries

Zero, all-one, `0x80000000`, `0xAAAAAAAA`, `0x55555555`, and `0x00000001` repeated words; `0..7`, `7..0`, palindrome, and two-valued periodic keys; 293 keys were scanned, including 256 single-bit keys and 40 keys with a single active word. None had a repetition or zero block within 34 blocks; the 35 boundary states, including the initial state and the state after 34 blocks, were also distinct. No fixed point or short cycle was observed in these sets; this is not a proof of absence for all keys.

Rotating the words by 1–7 positions produced no match at all for the ordered `0..7` key or for a fixed random key. For bulk rotations of 1–31 bits as well, the blocks of the rotated key did not match the original blocks rotated by the same amount. For zero/all-one, rotating the words so that the key does not change is trivial; no meaningful global rotational symmetry was observed because of the constants and word-dependent rotations. A simple slide candidate that makes the state after the first block a new key also gave no shifted-block match in four sample keys; the absence of a general slide pair has not been proven.

### 3.3 Low-cost and long-term work

1. **Sample local trails first.** Take the observation `Δx=0x80000000 → 0x80c488c0` in F through the two passes of the key schedule for a fixed ΔK; measure how often round-key differences take the desired form in random key pairs. Compare the empirical rate with the probability computed under the independence assumption [3,5]. This cheap scan eliminates most candidates; the statistic alone is not a distinguisher.
2. **Start with few rounds in CASCADA.** For `r=1..3`, try XOR and RX searches with a wrapper that produces only `r+2` blocks; validate each trail found against fixed key pairs. Optimized weight over all 34 blocks and all 256-bit key differences is long-term; the search can be narrowed by fixing differences.
3. **Build a separate SAT model for equivalence.** Search for `K≠K'` with all 34 blocks equal using two copies of the bit-vector circuit; first restrict the key difference to low Hamming weight or to families such as word/bit rotations and complementation. If a model is found, it yields an equivalent key; UNSAT is a proof only for the restricted family. In the unrestricted 256-bit case, UNSAT is expected, but the proof cost is high.
4. **Study the RC collision and sliding separately.** Look for local state matches around the shared pass between `i=2` and `i=19`; recommend making the RC generator repetition-free. Advanced slide, full-round boomerang, integral, and linear/differential attacks are long-term; probabilities must be validated with fixed keys and the actual key schedule [4,5,7].

## 4. References

[1] R. Chai, X. Fan (2026). *Related-Key Boomerang Attacks on Full HIGHT*. IACR ePrint 2026/3341 (preprint). https://eprint.iacr.org/2026/3341

[2] S. A. Azimi et al. (2022). *A bit-vector differential model for the modular addition by a constant and its applications to differential and impossible-differential cryptanalysis*. Designs, Codes and Cryptography 90(8), 1797–1855. https://doi.org/10.1007/s10623-022-01074-8

[3] D. Roh (2023). *Validity of Differential Characteristics of ARX Block Ciphers*. IEEE Access 11, 100672–100682. https://doi.org/10.1109/ACCESS.2023.3311898

[4] Z. Xu et al. (2022). *Do NOT Misuse the Markov Cipher Assumption—Automatic Search for Differential and Impossible Differential Characteristics in ARX Ciphers*. IACR ePrint 2022/135. https://eprint.iacr.org/2022/135

[5] M. Lee et al. (2026). *Rotational-Quasidifferential Framework—A Geometric Approach to Rotational-XOR Cryptanalysis*. IACR ePrint 2026/1633. https://eprint.iacr.org/2026/1633

[6] N. Ghafoori, A. Miyaji (2026). *The Related Key Boomerang Attack on ChaCha Permutation Function*. Pragmatic Cybersecurity 1(2), 16. https://doi.org/10.53941/pc.2026.100016

[7] C. Boura, P. Derbez, M. Funk (2024). *Alternative Key Schedules for the AES*. ACNS 2024; IACR ePrint 2024/315. https://eprint.iacr.org/2024/315

[8] A. Ranea, V. Rijmen (2022). *Characteristic Automated Search of Cryptographic Algorithms for Distinguishing Attacks (CASCADA)*. IET Information Security 16(6), 470–481. https://doi.org/10.1049/ise2.12077 ; https://ranea.github.io/CASCADA/usage.html

[9] A. Ranea (2023). *ArxPy 0.3 README* (software documentation; taken over by CASCADA). https://github.com/ranea/ArxPy

**Access note.** [2] was read through its open-access full text via PMCID, [3] through the accepted IEEE Access PDF, and [8,9] through documentation/source code. Abstracts/API metadata were used for [1,4,5,6,7]; the full PDFs of [1,6] could not be accessed directly.
