# Sable Lab — Literature Synthesis and SL-128 v0.2 Assessment

> [Türkçe](LITERATURE.md) | **English**

**Date:** 20 December 2026 (scan notes 19 December 2026)
**Status:** Research note. Not a security proof; SL-128 v0.2 is not for production.
The literature assessment here also applies to v0.2; the numerical experiment summaries
mostly come from the scans done in v0.1. Measurements made with v0.2's new RC generator
are in [ANALYSIS_v0.2.en.md](ANALYSIS_v0.2.en.md).

This document is a synthesis of four focused research notes. Detailed reviews with sources:

- [GFN literature](research/gfn.en.md) — Type-1/2/3, four-branch structure, current generic attacks
- [ARX cryptanalysis](research/arx-cryptanalysis.en.md) — differential, linear, addition models, automation
- [Key schedule and design](research/key-schedule-design.en.md) — related-key, security margin, lessons
- [Advanced attacks](research/advanced-attacks.en.md) — RX, integral, boomerang, DL, algebraic, impossible

The bibliography is at the end of this document; each note has a longer source list. Only
abstracts/full texts that were actually accessible were relied upon; inaccessible PDFs are
explicitly noted in the relevant notes. Web sources were used as data.

## 1. Executive summary

1. **There is no published cryptanalysis specific to SL-128 v0.1** (the design is new). The
   results below are either generic GFN/ARX results or our own initial experiments.
2. **The structure is a four-branch Type-2 GFN with optimal diffusion.** According to
   Suzaki–Minematsu, for four branches the cyclic shift gives `DRmax = 4`; for k=4 there is
   no better shuffle gain. 32 rounds = 8 diffusion cycles. This is not a security proof.
3. **Generic GFN attacks fall short of 32 rounds; but they do not prove 32 rounds.**
   - Zhu et al. (ePrint 2026/1519): in Type-2, full plaintext recovery with 3 encryption
     queries in 2-round CPA and 1 encryption + 2 decryption queries in 3-round CCA; the
     round functions are black boxes. Not a direct attack on 32-round SL-128.
   - Özdemir–Rijmen (ePrint 2025/2333, ToSC 2026): generic linear distinguishing up to
     `2t+3` rounds in Type-2 with non-invertible F's, key recovery up to `4t` rounds in
     the 256-bit key class. For `t=4` this is an 11-round distinguisher / 16-round key
     recovery (data complexity for 9 rounds ~2^96). 32 rounds lies outside these; but it
     must be shown separately that these results hold for the actual ARX F and the
     dependent key schedule.
   - Shen–Guo–Wang's CCA upper bound does not give a meaningful 128-bit assurance at
     practical query counts; AutoEGFN's PRP 5 / SPRP 8 round thresholds for 4 branches are
     fixed-round thresholds, not 128-bit security.
4. **On the ARX side, the most mature tools are SMT/MILP-based trail search and
   addition-probability computations.** We built our fixed-key SL-128 model with CASCADA
   (ArxPy's predecessor). First result in v0.1: at 2 rounds, a candidate characteristic with
   weight estimate **7** was found by giving x0 the difference 0x80000000, and its empirical
   probability was measured as ~0.0077. In v0.2, 705/100000≈0.00705 was measured for the
   same candidate ([ANALYSIS_v0.2.en.md](ANALYSIS_v0.2.en.md)). In v0.1, for 3 rounds too,
   a candidate with weight estimate **26.313** was found (839 s); however, this candidate
   gave **0/2^32** matches in the empirical test (model expectation ≈51.5). So the 3-round
   candidate could not be verified; CASCADA's weight model is approximate for this circuit
   (`ch_model.error()` ≈ 7.94 > 0) and may have missed dependencies. Therefore it should be
   called a "found candidate" and not used as a distinguisher. The 2-round candidate has
   been verified empirically; none threatens 32 rounds.
5. **F is non-injective** (collision example in v0.1: with the fixed key
   `F(0x0000d51c) = F(0x0000e876)`; in v0.2 collisions are again found with different
   keys, e.g. `F(0x0001594b)=F(0x00018a2c)`). This shows that integral/active S-box
   arguments that rely on a bijective S-box cannot be carried over to SL-128; generic
   attack models already cover non-invertible F's. Non-bijectivity alone is not a break.
6. **The empirical RX scan (α=0, 1–3 rounds, 9 rotations, 20k samples/configuration) gave
   no signal.** This is only for that sample and starting difference; a full RX/related-key
   trail search including the key schedule was not done.
7. **The key schedule is the least examined surface.** Each `key_mix_pass` and the 256-bit
   internal state transition are invertible (F does not read the updated `s[j]`); however,
   equivalent-key collisions of the 34×128-bit extraction and related-key/weak-key attacks
   on the key schedule were not investigated. The HIGHT and LEA examples show that good
   avalanche does not eliminate structural key weaknesses.
8. **Conclusion: we can say there is no known break for 32 rounds; we cannot say "32 rounds
   are secure".** This line is for research purposes and will not enter production Sable.

## 2. Attack and defense types

| Attack family | What it does / source | Applicability to SL-128 v0.1 | Defense / research stance |
|---|---|---|---|
| Generic GFN plaintext recovery | Full plaintext recovery with black-box F in low-round Type-1/2 GFN; Zhu et al. ePrint 2026/1519 | Only 2–3 rounds; outside 32 rounds | Keep the round count sufficient; testing low-round claims is instructive |
| Generic multidimensional linear | 2t+3-round distinguishing, 4t-round key recovery with non-invertible F's; Özdemir–Rijmen ePrint 2025/2333 | t=4: 11-round distinguisher, 16-round key recovery; outside 32 rounds, assumes independence of F | Test the 11–16 round range on reduced rounds; measure the deviation of the actual F |
| GFN PRP/SPRP proofs | Hoang–Rogaway CRYPTO 2010; Shen–Guo–Wang ToSC 2020; AutoEGFN ePrint 2026/1057 | Random/independent F assumption; bounds are weak in practice, thresholds are not a 128-bit guarantee | Do not confuse proofs with "no attack found"; use only as context |
| Structural diffusion analysis | Suzaki–Minematsu FSE 2010; Type-2 four branches `DRmax=4`, optimal shuffle | In SL-128 word dependency is complete at 4 rounds; not bit-level mixing | More rounds = more cycles; do not count "full diffusion" as a security margin |
| Differential cryptanalysis (XOR) | Addition carry probabilities (Lipmaa–Moriai 2001; Wallén 2003; Azimi et al. 2020; Fu et al. 2016; Window Heuristic ePrint 2024/1743) | At 2 rounds a candidate trail with weight estimate 7 (empirical p≈2^-7); at 3 rounds the candidate with weight estimate 26.31 gave 0/2^32 in the empirical test → not verified. No known trail at 32 rounds | Verify candidate trails with empirical weight; model error >0; the 3-round candidate is invalid/very low probability; develop tools for longer rounds |
| Linear cryptanalysis / linear hull | Wallén 2003; Fu et al. 2016; Mouha–Preneel Markov warning for Salsa | Not yet done on SL-128 | Follow up with the CASCADA `LinearMask` model; verify correlations by sampling |
| Rotational / rotational-XOR (RX) | Khovratovich–Nikolić FSE 2010; Khovratovich et al. ePrint 2015/095; Ashur–Liu ePrint 2016/826; Liu et al. ePrint 2017/1036; Biryukov et al. FSE 2025 RXDP | Same key, α=0 empirical scan shows no signal at 1–3 rounds. If the keys are also rotated in F, ~2^-9 matches were observed at r=±1; the key schedule is not rotation-symmetric | SMT search with exact RXDP and key-schedule masks; do not multiply as if "every addition is 3/8" |
| Boomerang / rectangle | Cid et al. BCT ePrint 2018/161; Hadipour et al. ePrint 2022/745 (CLEFIA 9 rounds); Wang et al. ePrint 2023/202 | Not done; CLEFIA numbers cannot be carried over to SL-128 | First the high-probability differentials of F; GFS switch model; 4–7 round quartet experiments |
| Integral / division property | Todo 2015; Boura–Canteaut 2016; Sun et al. ARX 2017; Zhang–Wu: Type-2 integral lower bound 2m+1=9 rounds; Alzette 2019/1378 (stops at 6 rounds) | Not done; classical saturation arguments are invalid because F is non-bijective; full space of a 32-bit word needs 2^32 data | Word/bit-based division property; verify on a small version; cost is high at 32 rounds |
| Differential-linear / DL | Beierle et al. ePrint 2020/775; Gong et al. ePrint 2025/1667 (hourglass) | Not done; the c^-2 data rule quickly exceeds 2^64 at 32 rounds | Measure the DL correlation of F at 4–6 rounds; proceed only if promising |
| Algebraic / cube / interpolation | Alzette 2019/1378; Boura–Canteaut 2013; Dinur–Shamir 2008 | Not done; degree grows rapidly in ARX | Derive ANF/degree in a 4/8-bit toy; do not expect low degree at 32 rounds, and even if so the cost is high |
| Impossible differential / zero-correlation | Chakraborty et al. ToSC 2024; Cui et al. ePrint 2016/689; Blondeau–Minier FSE 2015 | Not done; CP/SAT that fully models modular addition is needed | Try tools at 4–10 rounds; cross-check with integral/DL transitions |
| Related-key / weak-key on the key schedule | Slide (Biryukov–Wagner 1999); HIGHT full-round related-key (Koo et al. 2011); LEA related-key (Azimi et al. 2020); Grassi et al. weak-key AES ePrint 2019/852 | Not done; the highest-priority structural surface. Changing a single bit in all 34 blocks changes every round key and the avalanche looks good; this is not enough | SMT equivalence/collision for the key state, RC repetition, fixed point/cycle, slide, XOR/additive/RX difference trails |
| Implementation / side channel | ARX has fixed rotations, no tables; however compiler/CPU behavior was not measured | Out of scope in this literature round | `dudect`, constant-timeness, secret zeroization, key memory locking as a separate work package |

## 3. Defense principles from the literature

- **Justify the round margin with the best attack + margin, not with proof.** NISTIR 8319
  defines the security margin as extra rounds beyond the best known attacks; it cannot be
  reduced to a single number. Without measuring the best reached round `r*`, we do not call
  32 rounds "secure".
- **Use structural arguments for the right model.** They belong to wide-trail SPNs and do
  not apply directly to ARX. SPARX establishes its own Long Trail strategy for its own
  structure. GFN theorems assume the round function is random/independent; our F is neither
  independent nor a random function.
- **Good avalanche and high key sensitivity are not security.** Weak-key classes, equivalent
  keys, slide and related-key differences must be searched for separately for the key
  schedule.
- **Verify the finding.** The theoretical weight given by SMT can deviate under the
  independence assumption; empirical probability (thousands of random pairs) and testing
  with multiple keys are required. CASCADA has the `empirical_ch_weight` safeguard; our
  separate Python verification found ~0.00777 for the 2-round trail (theoretical
  2^-7 = 0.0078125).
- **A negative result is also a result, and its scope is stated.** "Not found in this
  sample/tool" is not "secure".

## 4. Summary of the new experiments in this round

Details are in the [ANALYSIS.en.md](ANALYSIS.en.md) update. Brief list:

- Multi-sample avalanche: at 32 keys/blocks the plaintext full-round average is **63.893/128**
  (sample means 63.094–64.508); at 8 keys/blocks the key avalanche is **64.065/128**;
  the per-round average is 1→8.412, 4→55.372, 5→63.577, then ~64.0.
- 128×128 bit influence matrix (1 fixed key, 64 random blocks): mean **0.5000**,
  min 0.2500, max 0.7344, std 0.0626; <0.40: 845 cells, >0.60: 880 cells. Consistent with
  the random Binom(64, 0.5) expectation; no anomalous structure was seen.
- F single-bit difference scan (6k samples/difference; MSB difference with 9 different
  keys): for `Δx=0x80000000` the most likely output difference is `0x80c488c0`,
  p≈0.006–0.009 (appears largely key-independent). This is the basis of the 2-round trail
  (weight 7).
- With CASCADA in the fixed-key model, the candidate with **weight estimate 7 at 2 rounds**:
  `(80000000,0,0,0) → (0,0,80000000,80c488c0)`. 777 matches in 100.000 samples
  (p≈0.00777); across four random keys also ~0.0073–0.0081. The targeted search for a
  2-round input with x1 MSB found a candidate with weight estimate ~27.23 (input difference
  fixed for all words). Since the model error is >0, these were not shown to be optimal.
- F collision: with the first-round key `F(0x0000d51c)=F(0x0000e876)=0x99e0c2f1`; so F is
  non-injective. Global rotation symmetry (same key, rotated input) was not seen in the
  1–3 round RX α=0 scan.
- CASCADA optimal search (over all input differences) did not complete within 5+ minutes
  for 2 rounds; with a fixed input difference, 2 rounds was found in 1–5 seconds. The
  candidate found for 3 rounds (weight estimate 26.313) gave **0 matches** in 2^32 samples
  with `trail_verify` (model expectation ≈51.5) → not verified; details in ANALYSIS.en.md
  §8.5. The 1-round RX SMT search did not complete.

## 5. Priority next steps (from the literature synthesis)

1. **3–8-round differential trails:** weight search with CASCADA for fixed input
   differences; empirical verification of trail weights; success rate with different keys.
2. **Linear trails / zero-correlation:** CASCADA `LinearMask` model; empirical testing of
   the independence assumption.
3. **RX/key schedule:** RXDP models for F and the key schedule; SMT trail search with fixed
   key masks; related-key differences (XOR, additive, RX).
4. **Integral / division property:** bit-based tool modeling ARX addition; verify first on
   small words; report the data cost for a 32-bit word.
5. **Limits of generic GFN attacks:** compare the assumptions of the Özdemir–Rijmen-style
   framework in the 11–16 round range with the real SL-128 F; we do not say "32 rounds are
   secure" without measuring the dependency deviation.
6. **Design change only with evidence:** currently there is no break for v0.1; therefore
   there is also no cryptanalytic reason to change the design. The 2-round trail and the
   statistics found are not for the v0.2 design; they serve to validate the analysis tools
   and measure the round margin. A next version is issued only with a new weakness or a
   better structural rationale.

## 6. Bibliography (highlights)

Full lists are in the four research notes. URLs here were accessed on 19–20 December 2026.

### GFN

1. Zhu, Shi, Yang, Yang — *Classic Full Plaintext Recovery Attacks on Low Round
   Generalized Feistel Networks*, ePrint 2026/1519.
   https://eprint.iacr.org/2026/1519
2. Özdemir, Rijmen — *Analysis of Diffusion Properties in Generalized Feistel Ciphers
   under Multidimensional Linear Cryptanalysis*, ePrint 2025/2333 (ToSC 2026).
   https://eprint.iacr.org/2025/2333
3. Chen, Guo, Li, Peng, Lei, Zeng, Wang — *Computer-Aided Proof for Extended
   Generalized Feistel Networks*, ePrint 2026/1057 (ToSC 2026).
   https://eprint.iacr.org/2026/1057
4. Shen, Guo, Wang — *Improved Security Bounds for Generalized Feistel Networks*,
   ToSC 2020(1):425–457, ePrint 2020/285. https://eprint.iacr.org/2020/285
5. Hoang, Rogaway — *On Generalized Feistel Networks*, CRYPTO 2010, ePrint 2010/301.
   https://eprint.iacr.org/2010/301
6. Suzaki, Minematsu — *Improving the Generalized Feistel*, FSE 2010.
   https://link.springer.com/chapter/10.1007/978-3-642-13858-4_2
7. Zhang, Wu — *Structural Evaluation for Generalized Feistel Structures and
   Applications to LBlock and TWINE*, INDOCRYPT 2015.
   https://link.springer.com/chapter/10.1007/978-3-319-26617-6_12
8. Hadipour, Nageler, Eichlseder — *Throwing Boomerangs into Feistel Structures*,
   ePrint 2022/745. https://eprint.iacr.org/2022/745
9. Wu, Wang — *Automatic Search of Truncated Impossible Differentials for
   Word-Oriented Block Ciphers*, ePrint 2012/214. https://eprint.iacr.org/2012/214

### ARX, trail search and tools

10. Lipmaa, Moriai — *Efficient Algorithms for Computing Differential Properties of
    Addition*, FSE 2001, ePrint 2001/001. https://eprint.iacr.org/2001/001
11. Azimi, Ranea, Salmasizadeh, Mohajeri, Aref, Rijmen — *A Bit-Vector Differential
    Model for the Modular Addition by a Constant*, ASIACRYPT 2020, ePrint 2020/1025.
    https://eprint.iacr.org/2020/1025
12. Fu, Wang, Yu, Sun — *MILP-Based Automatic Search Algorithms for Differential and
    Linear Trails for Speck*, FSE 2016, ePrint 2016/407.
    https://eprint.iacr.org/2016/407
13. Bellini, Gérault, Grados, Peyrin — *The Window Heuristic: Automating Differential
    Trail Search in ARX Ciphers*, CT-RSA 2025, ePrint 2024/1743.
    https://eprint.iacr.org/2024/1743
14. Dinu, Perrin, Udovenko, Velichkov, Großschädl, Biryukov — *Design Strategies for
    ARX with Provable Bounds: SPARX and LAX*, ASIACRYPT 2016, ePrint 2016/984.
    https://eprint.iacr.org/2016/984
15. Ranea, Rijmen — *CASCADA*, IET Information Security 2022, ePrint 2022/513.
    https://eprint.iacr.org/2022/513 ; code: https://github.com/ranea/CASCADA
16. Bellini et al. — *CLAASP: a Cryptographic Library for the Automated Analysis of
    Symmetric Primitives*, SAC 2023, ePrint 2023/622. https://eprint.iacr.org/2023/622
17. Beaulieu et al. — *Notes on the design and analysis of SIMON and SPECK*,
    ePrint 2017/560. https://eprint.iacr.org/2017/560
18. Abed, List, Lucks, Wenzel — *Cryptanalysis of the Speck Family of Block Ciphers*,
    ePrint 2013/568. https://eprint.iacr.org/2013/568
19. Mouha, Preneel — *Towards Finding Optimal Differential Characteristics for ARX:
    Application to Salsa20*, ePrint 2013/328. https://eprint.iacr.org/2013/328
20. CryptoSMT: https://github.com/kste/cryptosmt ; ArxPy: https://github.com/ranea/ArxPy
    (README: states that ArxPy 0.3 is superseded by CASCADA)

### Rotational-XOR, DL, integral, boomerang, algebraic

21. Khovratovich, Nikolić — *Rotational Cryptanalysis of ARX*, FSE 2010.
    https://doi.org/10.1007/978-3-642-13858-4_19
22. Khovratovich, Rechberger, Savelieva, Tischhauser — *Rotational Cryptanalysis of
    ARX Revisited*, FSE 2015, ePrint 2015/095. https://eprint.iacr.org/2015/095
23. Ashur, Liu — *Rotational Cryptanalysis in the Presence of Constants*,
    ePrint 2016/826. https://eprint.iacr.org/2016/826
24. Liu, De Witte, Ranea, Ashur — *Rotational-XOR Cryptanalysis of Reduced-round
    SPECK*, ePrint 2017/1036. https://eprint.iacr.org/2017/1036
25. Biryukov, Lambin, Udovenko — *Exact Formula for RX-Differential Probability
    Through Modular Addition for All Rotations*, FSE 2025 slides.
    https://iacr.org/submit/files/slides/2025/fse/fse2025/1_6/1_6_slides.pdf
26. Todo — *Structural Evaluation by Generalized Integral Property*, EUROCRYPT 2015,
    ePrint 2015/090. https://eprint.iacr.org/2015/090
27. Sun et al. — *Automatic Search of Bit-Based Division Property for ARX Ciphers and
    Word-Based Division Property*, ASIACRYPT 2017, ePrint 2017/860.
    https://eprint.iacr.org/2017/860
28. Hu, Yap — *Perfect Monomial Prediction for Modular Addition*, ToSC 2024(3).
    https://doi.org/10.46586/tosc.v2024.i3.177-199
29. Beierle et al. — *Alzette: a 64-bit ARX-box*, CRYPTO 2020, ePrint 2019/1378.
    https://eprint.iacr.org/2019/1378
30. Wang, Wang, Sun — *SAT-aided Automatic Search of Boomerang Distinguishers for ARX
    Ciphers*, ToSC 2023, ePrint 2023/202. https://eprint.iacr.org/2023/202
31. Chakraborty et al. — *Finding Complete Impossible Differential Attacks on AndRX
    Ciphers and Efficient Distinguishers for ARX Designs*, ToSC 2024(3).
    https://doi.org/10.46586/tosc.v2024.i3.84-176
32. Gong et al. — *Persistence of Hourglass(-like) Structure: Improved Differential-Linear
    Distinguishers for Several ARX Ciphers*, ASIACRYPT 2025, ePrint 2025/1667.
    https://eprint.iacr.org/2025/1667

### Key schedule, design principles

33. Mouha — *Review of the Advanced Encryption Standard*, NISTIR 8319, 2021.
    https://doi.org/10.6028/NIST.IR.8319
34. Turan — *Design Trends in Lightweight Ciphers*, 2024 (NIST PDF).
    https://tsapps.nist.gov/publication/get_pdf.cfm?pub_id=932406
35. Huang, Lai — *Revisiting key schedule's diffusion in relation with round
    function's diffusion*, Designs, Codes and Cryptography 73(1), 2014.
    https://doi.org/10.1007/s10623-013-9804-9
36. Biryukov, Wagner — *Slide Attacks*, FSE 1999.
    https://doi.org/10.1007/3-540-48519-8_18
37. Koo, Hong, Kwon — *Related-Key Attack on the Full HIGHT*, ICISC 2010.
    https://doi.org/10.1007/978-3-642-24209-0_4
38. Grassi et al. — *Weak-Key Distinguishers for AES*, SAC 2020, ePrint 2019/852.
    https://eprint.iacr.org/2019/852
39. Klinec et al. — *Large-scale Randomness Study of Security Margins for 100+
    Cryptographic Functions*, SECRYPT 2022.
    https://doi.org/10.5220/0011267600003283

## 7. Second-scan addenda — 20 December 2026, second phase

The following three new notes were written to fill the gaps in the first synthesis. They
should be read together with the previous notes.

- [linear-cryptanalysis.en.md](research/linear-cryptanalysis.en.md) — Wallén/Dehnavi/Kaplan
  modular addition linear probabilities; CASCADA `LinearMask`, linear hull, zero-correlation,
  Özdemir–Rijmen. **Critical implementation finding:** CASCADA's linear module does not
  provide a partial model for constant addition `BvAdd_{·,c}`; therefore the constant
  additions `x+k0` and the first `u+k1` in F cannot be modeled with the numeric constant
  embedded (`ValueError: Linear PartialOpModel ... not implemented`). Without writing a
  custom `LinearModelBvAddCt`, CASCADA linear SMT search cannot be done. Also, CASCADA
  optimizes a single trail and does not give the linear hull sum. Our empirical single-bit
  scan is only a crude first scan of this gap; at N=100k the random level is ~0.014, so it
  eliminates only strong signals above that.
  New sources: Wallén 2003, Dehnavi et al. ePrint 2015/026, Kaplan et al. ePrint
  2026/775, Ashur–Rijmen ePrint 2016/088, Bogdanov–Rijmen ePrint 2011/123, Lv et al.
  DCC 2024, CLAASP ePrint 2023/622.
- [integral-algebraic.en.md](research/integral-algebraic.en.md) — Todo division property,
  Boura–Canteaut, Sun et al. ARX bit-based search, Hu–Yap "perfect monomial prediction"
  (ToSC 2024). Zhang–Wu's `2m+1=9` value for Type-2 (m=4) is a **structural distinguisher
  length lower bound; not the security margin of 32 rounds.**
  Alzette has 16 balanced bits at 6 rounds (CRYPTO 2020), HIGHT a 19-round integral
  characteristic; under a fixed key SL-128 has 320 additions in 32 rounds (192 of them
  variable–variable); 2^32 blocks = 64 GiB raw data. 2^16/2^24 cubes are only limited
  empirical evidence. CASCADA is not an integral/MP/ANF engine. Current: CLAASP-MP
  ePrint 2026/735, Split-and-Cancel ePrint 2026/1402 (preprint), Zhang et al.
  EUROCRYPT 2026, Beierle et al. integral key-recovery warning (EUROCRYPT 2026). Our
  `integral_probe` experiment showed non-constant balanced words up to 4 rounds with
  16-bit/20-bit subspaces, and none at 5–10 rounds; the full 32-bit word was not scanned,
  no division-property proof was made.
- [related-key-followup.en.md](research/related-key-followup.en.md) — A December 2026
  preprint on HIGHT (Chai–Fan ePrint 2026/3341) claims a full-round related-key boomerang
  attack from the periodicity of the additive key schedule (2^103 weak-key class, 2^65
  encryptions; it relies on full-round modeling, with reduced-round verification at 25
  rounds). Azimi et al. 2022 automatically find equivalent keys of TEA; in
  LEA/XTEA/HIGHT weak-key trails are in limited classes. Roh 2023 and Xu et al. 2022
  question the Markov independence assumption in ARX and the validity of some published
  trails. Our finding: `key_mix_pass` is invertible (2000/2000 test), but there is the
  round-constant repetition `RC(4)=RC(39)=0x0747f649`; among 293 structured keys no
  repeated/zero block among the 34 blocks was seen (narrow sample). CASCADA's related-key
  cipher model (`round_based_cipher_ch_search`) exists; optimized weight search with the
  full 34-block key schedule is heavy (544 F, ~3808 key-schedule additions). New sources:
  ePrint 2026/3341, the DCC 2022 bit-vector article, IEEE Access 2023, ePrint 2022/135,
  ePrint 2026/1633, ePrint 2024/315.
