# GFN Literature and Applicability Note for SL-128 v0.1

> [Türkçe](gfn.md) | **English**

## 1. Brief summary

SL-128 v0.1 is a four-branch, cyclic left-rotation Type-2 GFN. The literature confirms that this class is known and has optimal diffusion for 4 branches: full-word diffusion takes 4 rounds, i.e. 8 cycles in 32 rounds; this is not a security proof. The IACR announcement you cited is real, but it belongs to **ePrint 2026/1519**, dated **27 July 2026**, not 2025. It claims full plaintext recovery with black-box round functions only on 2–3 round Type-2 GFNs; it is not an attack on 32-round SL-128. A more important recent warning is that a generic linear framework targeting non-invertible Fs predicts distinguishing up to 11 rounds with 4×32-bit parameters and key recovery up to 16 rounds in the 256-bit key class. 32 rounds lies outside these bounds; however, the CCA security proof is also weak. The priority is F's actual structure and the key schedule.

## 2. Findings from the literature

### 2.1 Structure, diffusion, and SP motivation

- Suzaki–Minematsu [6] show that in a cyclic Type-2 GFS, the number of rounds, `DRmax`, required for one branch input to spread to all output branches equals the number of branches `k`: for SL-128, `k=4`, hence `DRmax=4`. In the authors' search for the optimal shuffle for k=4, there is no gain over the cyclic shift; improvements begin at k≥6. The full-word dependency in the design document matches this symbolic dependency measure; it is not bit-level mixing.
- The same paper explicitly states that the round function in a Type-2 GFS need not be invertible. However, the authors' saturation (integral) attack relies on an invertible F and on the XOR sum of a permutation over its full input space being zero; their differential/linear evaluations also use SP-type Fs and S-boxes. These results cannot be transferred directly to an ARX-based F.
- Bogdanov–Shibutani [7a, 7b] show that among four-branch GFNs with a single shift per round, the non-contracting classes are essentially only Type-1 and Type-2. With double SP (SPS) functions and MDS diffusion, they report a differential/linear active S-box ratio up to 33% higher in Type-1 and 50% higher in Type-2 compared with single SP. This is a security gain that depends on the internal structure of F; there is no numerical equivalent for SL-128's ARX F. I could not verify a work by Bogdanov titled “telescopic diffusion” in the accessible sources; this term should not be used as a citation.

### 2.2 Security in the idealized model and its limits

- Hoang–Rogaway [5] prove that, in the independent random function model, Type-1/2/3, unbalanced, and alternating GFNs are secure in the CCA sense up to `q ≈ N^(1−ε)` queries with sufficiently many rounds, where `N` is the domain size of the round function. For SL-128's 32-bit F, `N=2^32`. The result shows that the required number of rounds grows with the query volume and that the key schedule/ARX structure remains outside the proof.
- Shen–Guo–Wang [4] bound the CCA advantage for Type-2 at `r=2kt+1` rounds by `2q^(t+1)(2k(k−1)q/2^n)^t` (here `k` is the number of branches). For `k=4, n=32`, the `t=3` (25-round) bound is `27648·q^7/2^96`; the threshold for `t=4` is 33 rounds. For `q=2^16` the upper bound is `≈2^30.8`, and for `q=2^10` it is `≈2^-11.2`, so at practical query volumes 32 rounds yields no meaningful CCA advantage from this theorem.
- AutoEGFN [3], meanwhile, gives a PRP threshold of 5 rounds and an SPRP threshold of 8 rounds for four-branch Type-2; it models the EGFN as a permutation built from non-invertible Fs. These are fixed-round assurance thresholds; they do not claim 128-bit security or contradict the weak query upper bound above.

### 2.3 Recent attack results

- Zhu et al. [1] achieve full plaintext recovery for Type-2 (`d≥4`) in 2 rounds with 3 encryption queries under CPA, and in 3 rounds with 1 encryption + 2 decryption queries under CCA; the query count is independent of `d`. For Type-1, `d` rounds cost `d+1` queries under CPA and `2d` rounds cost `d` queries under CCA. The attacks treat the round functions as black boxes; they demonstrate a low-round topological weakness and do not extend to 32 rounds or to key recovery. The official PDF was inaccessible; the details are limited to the official abstract and the IACR announcement.
- Özdemir–Rijmen [2] systematize the multidimensional linear attack in the KPA setting for independent random and **non-invertible** Fs. For Type-2, distinguishing reaches `2t+3` rounds and key recovery for a 256-bit key reaches `4t` rounds; the branch permutation in SL-128's even-odd shift does not change this. For `t=4, n=32`, this means an 11-round distinguisher and 16-round key recovery; the data complexity of the 9-round distinguisher is on the order of `2^96`. The framework does not prove anything about the actual SL-128 F and its dependent key schedule; it is the highest-priority attack family for reduced-round tests.
- CLEFIA belongs to the four-branch Type-2 family. Hadipour et al. [10] report a 9-round boomerang distinguisher and 11-round key recovery for CLEFIA. Wu–Wang [11] use their automated tool to rediscover 72 known 9-round truncated impossible differentials in CLEFIA; the tool targets word-oriented ciphers with bijective S-boxes. These numbers are specific to CLEFIA's S-box/linear layer and cannot be copied to SL-128's ARX F. I also could not find a transferable full-round result for (non-impossible) truncated differentials.
- Zhang–Wu [8] give a length bound of order `2m+1` (9 for m=4) for Type-2 when searching for integral distinguishers in GFSs; they emphasize that the results depend on branch size and the algebraic degree of F. Sung [9] constructs a 5-round distinguisher and a 6-round generic MITM attack for GFN-II-4. These do not threaten the full round count, and the algebraic degree and DDT of SL-128's F, along with key-recovery cost, must be measured separately.

### 2.4 What happens when F is not bijective?

- A Feistel round is invertible regardless of F thanks to `x0⊕F(x3)`; decryption does not depend on F being bijective. The random-function model of [4, 5] and the EGFN model of [3] do not force F to be a permutation either. Non-bijectivity alone is not a break.
- If F is not injective, then for some nonzero `Δx` there is a nonzero probability that `F(x)⊕F(x⊕Δx)=0`; the bijectivity argument that “the output difference of an active F cannot be zero” collapses. Saturation/integral, which exploits the zero XOR sum of permutations over the full space, and tools based on bijective S-boxes such as [6, 11], as well as the SP active S-box lower bounds [7], also become invalid.
- The design document does not require F to be invertible, nor does it prove that F actually is non-bijective. Since [2] already targets non-invertible Fs, F turning out to be non-bijective is not a conservative fallback; applicability must be measured.

## 3. Applicable implications for SL-128 and proposed concrete analyses

1. **Measure F's bijectivity and differential structure.** For representative round keys, examine the image size, collisions, and difference distribution of `x→F(x,k0,k1)`; in particular, examine `Δx` values at MSB, LSB, and carry boundaries. This tests the assumption in [2] and makes concrete why [6, 7, 11] cannot be transferred.
2. **Set up ARX-specific trail search.** Exploit F's word-level DDT and linear correlation to search for differential, linear hull, truncated, and boomerang trails with SAT/SMT/MILP. Also test rotational-XOR and fixed-point symmetries; do not apply SP-based models directly.
3. **Apply [2] to reduced-round SL-128.** Try the multidimensional linear distinguisher with the real key schedule over 2–16 rounds and key recovery around 16 rounds; measure how the independent-random-F assumption deviates for SL-128. This is the strongest quantitative target in the literature.
4. **Verify the low-round claims of [1].** Apply the 3-encryption-query procedure and the 1-encryption + 2-decryption-query procedure to 2-round and 3-round SL-128, respectively, and report how far they extend, along with the effect of the two F calls and dependent subkeys.
5. **Add boomerang and integral attacks in that order.** Set up the GFS approach of [10] for ARX F instead of an S-box DDT/BCT; recompute the algebraic degree bound of [8] using F's actual degree. For non-bijective F, use subspace sums and experimental integral tests instead of classical saturation.
6. **Treat the key schedule as a structural attack surface.** The proofs above assume independent round keys, whereas SL-128 generates sequentially, in-place updated ARX transitions and whitening from the same 256-bit state. Weak-key, key-equivalence, sliding, related-key, and rotational pairs, along with possible leakage in the extraction of `blocks[i]`, may produce results sooner than structural attacks on 32 rounds. MITM is low priority.

## 4. References

[1] Y. Zhu, J. Shi, Y. Yang, Y. Yang, “Classic Full Plaintext Recovery Attacks on Low Round Generalized Feistel Networks,” IACR ePrint 2026/1519, preprint, 24–27 July 2026. https://eprint.iacr.org/2026/1519 ; IACR News item 29102: https://iacr.org/news/item/29102

[2] B. Aşkın Özdemir, V. Rijmen, “Analysis of Diffusion Properties in Generalized Feistel Ciphers under Multidimensional Linear Cryptanalysis,” IACR Transactions on Symmetric Cryptology 2026(1):376–409; ePrint 2025/2333. https://eprint.iacr.org/2025/2333

[3] Y. Chen, C. Guo, M. Li, S. Peng, H. Lei, G. Zeng, M. Wang, “Computer-Aided Proof for Extended Generalized Feistel Networks,” IACR Transactions on Symmetric Cryptology 2026(1):345–375; ePrint 2026/1057. https://eprint.iacr.org/2026/1057

[4] Y. Shen, C. Guo, L. Wang, “Improved Security Bounds for Generalized Feistel Networks,” IACR Transactions on Symmetric Cryptology 2020(1):425–457. https://eprint.iacr.org/2020/285

[5] V. T. Hoang, P. Rogaway, “On Generalized Feistel Networks,” CRYPTO 2010, LNCS 6223, pp. 613–630; ePrint 2010/301. https://eprint.iacr.org/2010/301

[6] T. Suzaki, K. Minematsu, “Improving the Generalized Feistel,” FSE 2010, LNCS 6147, pp. 19–39. https://link.springer.com/chapter/10.1007/978-3-642-13858-4_2

[7a] A. Bogdanov, K. Shibutani, “Double SP-Functions: Enhanced Generalized Feistel Networks,” ACISP 2011, LNCS 6812, pp. 106–119. https://link.springer.com/chapter/10.1007/978-3-642-22497-3_8

[7b] A. Bogdanov, K. Shibutani, “Generalized Feistel networks revisited,” Designs, Codes and Cryptography 66(1–3):75–97, 2013. https://doi.org/10.1007/s10623-012-9660-z

[8] H. Zhang, W. Wu, “Structural Evaluation for Generalized Feistel Structures and Applications to LBlock and TWINE,” INDOCRYPT 2015, LNCS 9462. https://link.springer.com/chapter/10.1007/978-3-319-26617-6_12

[9] J. Sung, “Meet-in-the-Middle Attacks on Generalized Feistel Networks,” Journal of The Korea Institute of Information Security & Cryptology 27(6):1261–1269, 2017. https://koreascience.or.kr/article/JAKO201706749670610.pdf

[10] H. Hadipour, M. Nageler, M. Eichlseder, “Throwing Boomerangs into Feistel Structures: Application to CLEFIA, WARP, LBlock, LBlock-s and TWINE,” IACR Transactions on Symmetric Cryptology 2022(3):271–302. https://eprint.iacr.org/2022/745

[11] S. Wu, M. Wang, “Automatic Search of Truncated Impossible Differentials for Word-Oriented Block Ciphers (Full Version),” ePrint 2012/214; INDOCRYPT 2012. https://eprint.iacr.org/2012/214
