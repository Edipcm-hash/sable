# Integral, Division Property, and Algebraic Degree Note for SL-128 v0.1

> [Türkçe](integral-algebraic.md) | **English**

**Date:** December 20, 2026 · **Status:** Sourced research note; SL-128 v0.1 is not production-ready and this note is not a security proof.

**Access note:** HTML abstract pages, ToSC/IACR full-text search excerpts, and the open-source code of some of them were read. Most PDFs could not be opened directly because of bot protection; there is no detail I have not seen.

## 1. Summary

No published integral or algebraic degree result specific to SL-128 v0.1 was found; the findings come from methods and other ciphers. Todo's division property [1], Hu–Yap's exact monomial prediction for modular addition [6], and bit-based automatic search [3,4,13] can be applied to ARX structures whose F is non-injective, without a bijective S-box assumption. The value \(2m+1=9\) that Zhang–Wu give for four-branch Type-2 GFNs [7] **is a lower bound on the structural length of the distinguisher; it does not show that nine rounds are closed to attack.** It cannot be carried over to 32 rounds.

In SL-128, under a fixed key, there are five additions per F: x+k0, the first u+k1, and the last three u+v. Although the first two are additions by constants, they are not linear in general over GF(2). Thus there are 10 additions per round and 320 over 32 rounds (192 of them variable–variable); if the key schedule is added to the symbolic model, the load increases. There is no published runtime for an exact bit-based search for 32 rounds; it must be measured. \(2^{32}\) blocks can be held in a stream; yet \(2^{32}\) encryptions and 64 GiB of raw input are processed. \(2^{16}\) and \(2^{24}\) cube sums are low-cost tests; they are not a general integral or degree proof.

## 2. Sourced findings

### 2.1 Integral, division property, and monomial prediction

By generalizing ALL/BALANCE integral properties, Todo proposed the division property, which covers non-bijective functions, bit-oriented structures, and low-degree ciphers [1]. Boura–Canteaut, in turn, developed an algebraic perspective through parity sets and gave low-data distinguishers for PRESENT [2]. These tools are not ruled out because F is non-injective.

Sun et al. modeled bit-based search in ARX with SAT and word-based search with SMT; they found, respectively, a 17-round distinguisher for SHACAL-2 and an 8-round one for LEA [3]. An earlier MILP study reported a one-round gain each for HIGHT and LEA [4]. The word-based model is smaller, but reduces the internal correlations of a 32-bit word to a single state; it does not give the exactness of MP. The bit-based search, in turn, grows with carry variables and trail explosion.

Hu et al. introduced monomial prediction (MP): a monomial is present in the ANF if and only if the number of monomial trails carrying it is odd. The authors showed that MP is equivalent to the three-set (unknown-set) bit-based division property [5]. Hu–Yap applied the exact model to ARX, using the condition \(u+v=w\) for the monomial \(\pi_u(x)\pi_v(y)\) to appear in \(\pi_w(x\boxplus y)\) under modular addition [6]. They showed that earlier two-set models could miss balanced bits. **Being “exact” does not mean the search is cheap:** it accounts for finer trails; the authors improved integral results for all sizes of Speck and pinned down, for Alzette, the degree of all output bits at 2 rounds, of 16 output bits at 3 rounds, and of 2 output bits at 4 rounds.

Applications exhibit rapid saturation. In the 64-bit ARX-box Alzette, the bit-based division property search is limited to 16 balanced output bits at 6 rounds [8]; the design experimentally shows that at 4 rounds a degree-32 monomial is present in every output bit. For HIGHT, Funabiki et al. found a 19-round integral characteristic with the division property and extended it with 9-round key recovery: \(2^{63}\) chosen plaintexts, \(2^{127.02}\) time, and \(2^{117}\) memory for 28 rounds; 29 rounds with the full codebook [9]. The gap between the distinguisher and the attack is large. For TinyJAMBU, Khalesi–Ahmadian reported, without the known-key assumption, integral distinguishers for the TinyJAMBU-128 and -192 **permutations** that go beyond the full round count, up to 1273 rounds [10]. This is not an AEAD key-recovery attack; I did not verify the data cost.

### 2.2 Structural bound in four-branch GFNs and current results

Zhang–Wu's abstract reports lower bounds for the integral distinguisher length of \(m^2+m-1\) for Type-1 and \(2m+1\) for Type-2; it also reports a security evaluation when the branch size and the algebraic degree of F are given [7]. For \(m=4\), the value is 9. This means a structural distinguisher of at least nine rounds; it does not show that 32 rounds is a security margin. SL-128's F is non-injective, contains 32-bit additions, and its subkeys are not independent. The result should be reconstructed with a detailed MP model and the actual key schedule.

In 2026, Wang–Hadipour–Gerhalter's Split-and-Cancel method improves the best deterministic integral distinguishers for SIMON, SIMECK, and SPECK by one round each, using linear/nonlinear combinations of outputs [12]. Bellini et al.'s CLAASP-MP work encodes the three-set MP as MILP and reports 6.75 rounds for ChaCha/Salsa and lower data complexity for Chaskey-Pi [13]. Both are preprints; additionally, 2026/1402 claims that the probability estimation formula used in Zhang et al.'s EUROCRYPT 2026 work is invalid [12]. Beierle–Leander–Perehuda, in turn, showed that the common wrong-key randomness assumption in integral key recovery is erroneous [15]. Zhang et al.'s peer-reviewed EUROCRYPT 2026 paper converts neural suggestions into classical distinguishers through Boolean analysis [16]; this is not AI codebreaking but an integral distinguisher search on a limited number of SKINNY rounds.

### 2.3 Algebraic degree and cost

The algebraic degree of two-variable 32-bit addition is 31; Alzette documents this degree and the fact that, at the end of 4 rounds, every output bit contains a monomial of degree at least 32 [8]. In SL-128, XOR and rotation do not increase the degree; however, addition by a constant is also not linear over GF(2) (for example, x↦x+1 produces a degree-31 term in the highest bit) and, like variable additions, can produce products up to degree 31. The crude upper bound rises to 32. F is a non-injective 32→32 function; its degree is not forced to be 31, it can be at most 32, and its true value has not been measured. A full round is a 128-bit permutation; each output coordinate is balanced and has degree at most 127. Boura–Canteaut showed that the degree of an iterated permutation also depends on that of the inverse permutation [11]; a naive multiplication such as “31 per round” is not reliable.

The ANF of an output bit is extracted from \(2^n\) truth values by the Möbius transform. All outputs of a 32-bit F require \(2^{32}\) calls and 16 GiB of raw output; a single-bit plane is 512 MiB. The full ANF of the 128-bit cipher requires \(2^{128}\) values and is infeasible. The XOR sum over a \(d\)-dimensional affine subspace is the \(d\)-th order derivative. **A nonzero sum proves that the degree is at least \(d\); a zero sum only says that the coefficient in that cube is zero.** A \(2^{24}\) cube cannot prove that the degree is 32; for that, 32-dimensional data, i.e. at least \(2^{32}\) data, is required.

## 3. Concrete Low-Cost Experiment Proposals for SL-128

1. **Validate the tool first:** Compare the MP/division-property result for the same ordered ARX F in an 8/16-bit toy version against the full-codebook XOR sum. Then start with a single F and 1–2 rounds in SL-128; do not move to the third round without measuring solver time. CLAASP-MP [13] is suitable; the current code requires a Gurobi license and SageMath. CASCADA [14] is not an integral/MP/ANF engine; it searches for differential, RX, impossible differential, linear, and zero-correlation characteristics. Zero-correlation is not a zero-sum.
2. **Low-data cube scan with a fixed key:** Choose a \(d=16\) affine subspace for a few selected output bits or for the entire 128-bit block. Traverse XOR combinations of the basis vectors in Gray-code order; add each encryption's output to a 128-bit XOR accumulator without storing blocks. \(2^{16}\) blocks are 1 MiB of raw input, and \(2^{24}\) blocks are 256 MiB of raw input. It is essential to generate the input space to be subspace-closed; the XOR sum of a random sample is not an integral.
3. **Interpretation and controls:** Select the output bits in advance from MP; picking whichever of the 128 bits sum to zero is a multiple-testing fallacy—for a random function, each bit's sum is zero with probability ~\(1/2\). All 128 bits summing to zero is an event of probability ~\(2^{-128}\) in the random model and is noteworthy; still, a single cube or a single key does not prove generality or key-independence. Repeat with several keys, random bases, and a random-permutation control; compare with reduced rounds. At 32 rounds, the full 128-bit sum is not expected to be zero.
4. **Degree experiment:** On reduced rounds, apply the Möbius transform to selected output bits in a \(d=16\) (then \(d=24\)) subspace; the highest nonzero coefficient gives only a lower bound.

**Not to be done in this round:** (i) Full-word integral with \(2^{32}\) blocks: 4.29 billion encryptions, a 64 GiB stream; theoretically possible with streaming, not practical in the reference implementation. (ii) Exact DP/MP with the real key schedule for 32 rounds: spending hours without measuring trail explosion; a lack of results is not a security proof. (iii) The full ANF of the 128-bit composition, a degree-127 proof via \(2^{127}\) derivatives, or a random cube hunt over 32 rounds: they give no information. (iv) Declaring 32 rounds secure because “there is no zero at 2^24.”

## 4. References

1. Y. Todo. “Structural Evaluation by Generalized Integral Property.” EUROCRYPT 2015. https://eprint.iacr.org/2015/090
2. C. Boura, A. Canteaut. “Another view of the division property.” CRYPTO 2016. https://eprint.iacr.org/2016/554
3. L. Sun, W. Wang, M. Wang. “Automatic Search of Bit-Based Division Property for ARX Ciphers and Word-Based Division Property.” ASIACRYPT 2017. https://eprint.iacr.org/2017/860
4. L. Sun, W. Wang, R. Liu, M. Wang. “MILP-Aided Bit-Based Division Property for ARX-Based Block Cipher.” ePrint 2016/1101 (preprint). https://eprint.iacr.org/2016/1101
5. K. Hu, S. Sun, M. Wang, Q. Wang. “An Algebraic Formulation of the Division Property: Revisiting Degree Evaluations, Cube Attacks, and Key-Independent Sums.” ASIACRYPT 2020. https://doi.org/10.1007/978-3-030-64837-4_15
6. K. Hu, T. Yap. “Perfect Monomial Prediction for Modular Addition.” ToSC 2024(3):177–199. https://doi.org/10.46586/tosc.v2024.i3.177-199
7. H. Zhang, W. Wu. “Structural Evaluation for Generalized Feistel Structures and Applications to LBlock and TWINE.” INDOCRYPT 2015. https://doi.org/10.1007/978-3-319-26617-6_12
8. C. Beierle et al. “Alzette: a 64-bit ARX-box (feat. CRAX and TRAX).” CRYPTO 2020. https://eprint.iacr.org/2019/1378
9. Y. Funabiki, Y. Todo, T. Isobe, M. Morii. “Improved Integral Attack on HIGHT.” IEICE Trans. Fundamentals E102.A(9):1259–1271, 2019. https://doi.org/10.1587/transfun.E102.A.1259
10. A. Khalesi, Z. Ahmadian. “Beyond-Full-Round Integral Distinguisher of NIST Lightweight Cryptography Competition Finalist TinyJAMBU.” ePrint 2023/960 (preprint). https://eprint.iacr.org/2023/960
11. C. Boura, A. Canteaut. “On the influence of the algebraic degree of \(F^{-1}\) on the algebraic degree of \(G\circ F\).” IEEE Trans. Information Theory 59(1), 2013. https://eprint.iacr.org/2011/503
12. D. Wang, H. Hadipour, S. Gerhalter. “On Extending Integral Distinguishers.” ePrint 2026/1402 (preprint). https://eprint.iacr.org/2026/1402
13. E. Bellini, M. Rachidi, S. K. Tiwari. “CLAASP-MP: An Automated MILP Framework for Monomial Prediction.” ePrint 2026/735 (preprint). Code: https://github.com/Crypto-TII/claasp
14. A. Ranea, V. Rijmen. “Characteristic Automated Search of Cryptographic Algorithms for Distinguishing Attacks (CASCADA).” IET Information Security, 2022. https://eprint.iacr.org/2022/513 ; code: https://github.com/ranea/CASCADA
15. C. Beierle, G. Leander, Y. Perehuda. “When the Wrong Key Lives On: The Key-Recovery Procedure in Integral Attacks.” EUROCRYPT 2026, LNCS 16546, pp. 33–62. https://doi.org/10.1007/978-3-032-25333-0_2
16. L. Zhang, Y. Yao, D. Shi, D. Chai, J. Guo, Z. Wang. “Neural-Inspired Advances in Integral Cryptanalysis.” EUROCRYPT 2026. https://iacr.org/cryptodb/data/paper.php?pubkey=36624
