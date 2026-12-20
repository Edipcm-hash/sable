# SL-128 v0.1: Linear and Zero-Correlation Cryptanalysis — A Source-Backed Research Note

> [Türkçe](linear-cryptanalysis.md) | **English**

**Access:** December 20, 2026. **Status:** Research note; SL-128 v0.1 is not production-ready and this note is not a security proof.

## 1. Summary

No published linear or zero-correlation cryptanalysis of SL-128 v0.1 exists. This note combines the literature, the CASCADA source, and a small experiment. The most important practical finding: **CASCADA's linear module does not directly model adding a constant word under modular addition.** F, however, contains two constant additions, `u=x+k0` and `u=u+k1` in the first update; a `LinearMask` model that embeds keys as numeric constants therefore cannot be constructed. Any “no linear trail” result obtained without closing this gap is meaningless. A 32×32 single-bit scan of F is a low-cost validation experiment; a 128×128 full-cipher scan is not a suitable first attack for 32 rounds. There is no known linear break at 32 rounds; this is not a security proof.

## 2. Sourced findings

### 2.1 Addition, linear trails, and hull

Wallén analyzes linear approximations of modular addition through the carry function and gives an algorithm that computes correlations efficiently [1]. Dehnavi et al. offer a more explicit closed-form formula [2]. Kaplan et al.'s 2026 preprint explains that the probability of a carry toward higher bits approaches 1/2, that this affects linear approximations, and describes algorithms for constructing LAT/DDT tables [3]. Carries depend on the bit position; there is no single “addition bias.” Fu et al.'s ARX-specific MILP method models linear approximations of addition with inequalities under the independence of inputs and rounds [4]; the weight is sensitive to this assumption.

In CASCADA, `LinearMask` uses **absolute correlation** as the “propagation probability.” The weight is `w=-log₂|C|`, so a characteristic's `ch_weight=w` means roughly `|C|=2⁻ʷ` [5]. This is not the same scale as differential weight. The correlation of a single trail is the signed product of the local correlations. At a fixed key, all trails using the same input/output masks add together with their signs: `C_K(α,β)=Στ (±)Cτ`. Ashur–Rijmen show that a linear hull can occur even within one round, and that mistaking the single-trail correlation for the hull correlation can misestimate the data complexity and the success probability of Matsui's Algorithm 1 [6]. Under the appropriate Markov/independent-key model, the expected potential is `E_K[C_K(α,β)²]=Στ Cτ²`. CASCADA optimizes a single trail; it does not provide the hull sum or the signed hull at a fixed key. Because SL-128's key schedule does not generate independent round keys, this average is only a heuristic approximation.

### 2.2 CASCADA `LinearMask`: Constant Key Words and Pitfalls

In F, the initial `u=x+k0` and `u=u+k1` in the first loop are constant additions; the remaining three `u=u+v` are between variables. In the CASCADA master source, `LinearModelBvAdd` is for two-variable `BvAdd`; there is no linear model for the partial operation of the form `BvAdd_{·,c}` [5]. In the local experiment, constructing a `LinearMask` model containing `x+Constant(k)` produced `ValueError: Linear PartialOpModel of BvAdd_{·, 0x…} is not implemented`. Leaving constants “merely embedded in the model” is not enough; the model is not constructed. The correlation of a constant addition may depend on the value of the constant. The solution is to construct a `LinearModelBvAddCt` model parameterized by the constant `c` using a Wallén-style carry automaton, register it with CASCADA, and validate it against the full LAT for 4–8 bits.

Making a key a symbolic variable and fixing its mask to zero is **not a constant-addition model**: it is a two-variable addition averaged over the variable key. For example, the same model does not recognize the exact LSB relation of `x+5` as weight 0. A free-key model is only for generating “key-averaged” candidates; candidates must be measured with actual fixed keys. In an ordinary single-key data trail, the masks of key variables are zero; `EncryptionChModel`'s free `mk*` masks also fold key bits into the approximation and are not an ordinary data trail. `var_prop2ct_prop`, on the other hand, fixes not the key value but the **mask**: if you do not explicitly specify all the words of the input/output, the others remain free; if a fixed mask is not in the model, a missing-variable warning/error is obtained. Exclude the trivial zero solution with `exclude_zero_input_prop=True`. After registering the custom model, the API skeleton is:

```python
from cascada.linear.mask import LinearMask
from cascada.linear.chmodel import ChModel
from cascada.smt.chsearch import ChFinder, ChModelAssertType
# SL128Lin: a custom LinearModelBvAddCt must be registered for constant-addition BvAdd
cm = ChModel(SL128Lin, LinearMask, ["x0", "x1", "x2", "x3"])
f = ChFinder(cm, ChModelAssertType.ValidityAndWeight, "z3",
    var_prop2ct_prop={cm.input_mask[0]: LinearMask(0x80000000),
                      cm.output_mask[0]: LinearMask(0x80000000)},
    exclude_zero_input_prop=True)
ch = next(f.find_next_ch_increasing_weight(0))
print(ch.ch_weight, ch.input_mask, ch.output_mask)
```

### 2.3 Multidimensional linear, zero-correlation in GFNs, and tools

Özdemir–Rijmen combine key-independent multidimensional linear trails with non-invertible round functions in Type-1, Type-2, and U-Type-1 GFNs [7]. For Type-2, the generic distinguishing bound is `2t+3` rounds and the key-recovery bound is `4t` rounds; the result is independent of the branch permutation. For `t=4`, these are 11 and 16 rounds. This generic bound assumes independent round functions; it does not prove anything about SL-128's ARX F, its constants, or its dependent key schedule. 32 rounds is outside its scope.

Zero-correlation uses linear hulls whose correlation is exactly zero for all keys; Bogdanov–Rijmen formalize this and give examples in structures such as AES, Feistel, and CLEFIA [8]. Chakraborty et al. search for zero-correlation distinguishers in ARX/AndRX with a CP method that covers indirect contradictions [9]. Lv et al. present a method using the FWT in last-round key recovery, applied to KATAN and SPARX [10]. Open-source tools: MIT-licensed CASCADA (Python/pySMT; linear, zero-correlation, and other modes) [5] and GPLv3, SageMath-based CLAASP (SAT/SMT/CP/MILP models from DAG components and statistical tests) [11].

## 3. Concrete and Low-Cost Experiment Proposals for SL-128

**P0 — Empirical single-bit scan of F (sensible; do this first).** F has a 32-bit input/output: there are `32×32=1024` pairs, not 128×128. For each `(k0,k1)`, draw `N` random `x` and compute `S=Σ(-1)^{α·x⊕β·F(x)}`, `Ĉ=S/N`, `ε̂=Ĉ/2`. Under the null hypothesis, the standard deviation of the correlation estimate is roughly `1/√N`; at the ~5σ threshold for 1024 tests, `N=2²⁰` reveals roughly `|C|>2⁻⁸`, and `N=2²⁴` roughly `|C|>2⁻¹⁰`. For a random 32-bit function reference, typical values are `|C|≈2⁻¹⁶`, `ε≈2⁻¹⁷`, `w≈16`; seeing this at 5σ requires `N≈25/C²≈2³⁶·⁶` samples. Therefore, with `2²⁰–2²⁴` samples, only structurally strong exceptions are sought. Use at least 8–16 distinct expanded-key pairs, because the sign and magnitude of a constant addition may depend on the key. Ranking small `|Ĉ|` also ranks the absolute-value bias of noise; compare against a shuffled baseline.

**P1 — Full-cipher 128×128 single-bit scan: a limited diagnostic tool.** For a random permutation reference, typical values are `|C|≈2⁻⁶⁴`, `ε≈2⁻⁶⁵`; for a single approximation, `N≈2¹²⁸`. With `N=2²⁰–2²⁴`, only coarse deviations with `|C|≳2⁻⁸…2⁻¹⁰` are visible. At 1 round there are weight-0, trivial single-bit relations due to the `y0=x1`, `y2=x3` copies; these serve as implementation checks. For 2–4 rounds, no SL-128-specific published figure exists for the typical magnitude of single-bit correlations; F's structural correlations can carry over, but “full-word diffusion in 4 rounds” does not prove that the linear correlation is zero or negligible. Therefore, for 2–4 rounds, focus on multi-bit/word masks, strong pairs from the F scan, and low-weight trails. The sample-increase rule is `N≈z²/C²=z²/(4ε²)`; in terms of `w`, `N≈2²ʷ` (for constant `z`).

**P2 — Hull and zero-correlation.** Using the custom constant-addition model, run `ValidityAndWeight` searches for 1–8 rounds and compare the weight found against empirical correlations for the same fixed keys. Sum several low-weight trails and report the `ΣCτ²` hull-potential lower bound and its distribution across different keys. For zero-correlation, `round_based_invalidprop_search(..., LinearMask, ...)` can be used; however, the same constant-addition model requirement applies. Report the searches with rounds, solver, timeout, and the scope of “not found.”

**Full 32-round expectation and an honest boundary.** For 32 rounds, there is no SL-128-specific published weight or weight computed in this note. If the single-trail weight is `w`, the crude data requirement is `~2²ʷ`; at the random 128-bit permutation level, `w=64`, this is `2¹²⁸`. A hull may lower this, but that requires many correlated trails or a structural weakness; there is no evidence. The known generic GFN bounds are 11 rounds for distinguishing / 16 rounds for key recovery [7]. The correct statement is “there is no known linear attack on 32 rounds; it is outside the generic bounds,” not “32 rounds is linearly secure.” A negative scan holds only for the masks, sample size, and keys tested.

## 4. References

[1] J. Wallén, “Linear Approximations of Addition Modulo 2ⁿ,” FSE 2003, LNCS 2887, 261–273. https://doi.org/10.1007/978-3-540-39887-5_20 (full PDF inaccessible; IACR record and [2] were used).

[2] S. M. Dehnavi, A. Mahmoodi Rishakani, M. R. Mirzaee Shamsabad, “A More Explicit Formula for Linear Probabilities of Modular Addition Modulo a Power of Two,” IACR ePrint 2015/026, 2015. https://eprint.iacr.org/2015/026

[3] H. İ. Kaplan, A. Doğan, G. Yetişer, “Differential and Linear Cryptanalysis of Modular Addition,” IACR ePrint 2026/775, 2026 (preprint). https://eprint.iacr.org/2026/775

[4] K. Fu, M. Wang, Y. Guo, S. Sun, L. Hu, “MILP-Based Automatic Search Algorithms for Differential and Linear Trails for Speck,” FSE 2016; ePrint 2016/407. https://eprint.iacr.org/2016/407

[5] A. Ranea, V. Rijmen, “Characteristic Automated Search of Cryptographic Algorithms for Distinguishing Attacks (CASCADA),” IET Information Security 16(6):470–481, 2022; ePrint 2022/513. https://eprint.iacr.org/2022/513 ; source: https://github.com/ranea/CASCADA (master, 20.12.2026).

[6] T. Ashur, V. Rijmen, “On Linear Hulls and Trails,” INDOCRYPT 2016, LNCS 10095, 269–286; ePrint 2016/088. https://eprint.iacr.org/2016/088

[7] B. Askin Özdemir, V. Rijmen, “Analysis of Diffusion Properties in Generalized Feistel Ciphers under Multidimensional Linear Cryptanalysis,” IACR ToSC 2026; ePrint 2025/2333. https://eprint.iacr.org/2025/2333

[8] A. Bogdanov, V. Rijmen, “Linear Hulls with Correlation Zero and Linear Cryptanalysis of Block Ciphers,” Designs, Codes and Cryptography 70(3):369–383, 2014; ePrint 2011/123. https://eprint.iacr.org/2011/123

[9] D. Chakraborty, H. Hadipour, P. H. Nguyen, M. Eichlseder, “Finding Complete Impossible Differential Attacks on AndRX Ciphers and Efficient Distinguishers for ARX Designs,” IACR ToSC 2024(3):84–176; ePrint 2024/1359. https://eprint.iacr.org/2024/1359

[10] Y. Lv, D. Shi, L. Hu, Y. Guo, “Utilizing FWT in linear cryptanalysis of block ciphers with various structures,” Designs, Codes and Cryptography 92(11):3813–3842, 2024. https://doi.org/10.1007/s10623-024-01458-y (index abstract only; full text inaccessible).

[11] E. Bellini et al., “CLAASP: a Cryptographic Library for the Automated Analysis of Symmetric Primitives,” IACR ePrint 2023/622, 2023. https://eprint.iacr.org/2023/622

**Access limitation:** Most ePrint PDFs returned 403; official abstracts, IACR records, the CASCADA source code, and a small local Python experiment were used. For [10], the index abstract was read.
