# Advanced cryptanalysis literature note for SL-128 v0.1

> [Türkçe](advanced-attacks.md) | **English**

**Scope.** This note is based on the SL-128 v0.1 definition in `lab/docs/DESIGN.md` and on the accessible literature; some ePrint PDFs could not be opened. It is not a security proof.

## 1. Summary

No ready-made attack should be expected against SL-128's 32 rounds; that does not mean it is secure. The most mature and lowest-cost initial entry points are rotational-XOR (RX) trail search and integral search based on the division property. For a generic four-branch Type-2 GFN, the integral lower bound in the literature is only 9 rounds; there is no guarantee that carries over to 32 rounds. Boomerang/rectangle, differential-linear (DL), algebraic/cube, and impossible-differential tools are meaningful in reduced rounds; at 32 rounds their costs quickly exceed the codebook limit. The numerical estimates below are engineering estimates where explicitly stated; they are not measurements or proofs.

## 2. Findings from the literature

### 2.1 Rotational and rotational-XOR

Khovratovich–Nikolić define the rotational pair for rotation \(R_k(x)=rol32(x,k)\) as \((x,R_k(x))\); XOR and rotation preserve this pair exactly [1]. The probability of preservation under 32-bit addition, for a fixed \(k\) and word length \(n\), is
\[
p_k=\tfrac14(1+2^{k-n}+2^{-k}+2^{-n})
\]
for \(n=32\), this is 0.375 for \(k=1\), and approximately 0.2500 for \(k=16\) [1]. Ashur–Liu generalized the fixed shift with the RX-difference and gave the addition transition probability; they demonstrated a 7-round distinguisher in Speck32/64 [2]. Liu et al. built the first SAT/SMT RX search for ARX; they found weak-key-class distinguishers up to 10–12 rounds in Speck32 and up to 15 rounds in Speck48 [3].

The (16,12,8,7) rotations in F and `KEY_ROT` commute with the global \(R_k\); on their own they do not break the symmetry. Symmetry breaking comes from addition of constants and constant key words. Under the same key, a constant \(c\) carries the RX-mask \(c\oplus R_k(c)\) relative to \(R_k(c)\). The calculation is as follows: (i) choose \(x^*=R_k(x)\oplus\alpha_x\); for \(u=x\boxplus k_0\), the input masks are \(\alpha_x,\beta_0=k_0\oplus R_k(k_0)\) and the output mask is \(\alpha_u\); (ii) for \(v\), the initial mask is \(\alpha_v=k_1\oplus R_k(k_1)\); (iii) at each \(u\boxplus=v,\ v\oplus=u,\ v\leftarrow rol(v,c_i)\) step, apply RXDP\((\alpha_u,\alpha_v\to\alpha_u')\), \(\alpha_v\leftarrow\alpha_v\oplus\alpha_u'\), \(\alpha_v\leftarrow rol(\alpha_v,c_i)\), respectively; (iv) the F output mask is \(\alpha_u\oplus\alpha_v\). The weights of the five additions are summed; the masks are optimized with DP/SAT/MILP, and all `rk`, `RC` masks produced by the key schedule are included. Otherwise, a found trail is a trail of a model with independent round keys, not a distinguisher for the cipher.

Biryukov–Lambin–Udovenko gave an exact RXDP formula for every rotation; the earlier \(k=1\) formula was, for some transitions, lower by a factor of 2 or higher by a factor of 1.5 [4]. The formula should be used directly and not multiplied as “\(3/8\) for every addition.” The weight sum is a score based on an independence assumption and requires experimental verification.

### 2.2 Integral, square, and division property

Todo's division property generalizes ALL/BALANCE integral properties; it covers non-bijective F, bit-oriented structures, and low algebraic degree [5]. Boura–Canteaut reformulated it in terms of parity sets [6]. Sun–Wang–Wang model the bit-based division property for ARX with SAT and the word-based property with SMT; they report distinguishers of 17 rounds for SHACAL-2, 8 for LEA, and 10 for CLEFIA [7]. The word-based model tracks 32-bit activity; to reflect carries correctly, F must be modeled at the bit level.

Zhang–Wu prove a lower bound on the integral length in a general \(m\)-branch GFS: \(m^2+m-1\) for Type-1 and **\(2m+1\)** for Type-2 [8]. For \(m=4\), this is 9 rounds; a particular F and input pattern may yield a longer property; this is not an upper bound. Blondeau–Minier relate impossible-differential, integral, and zero-correlation distinguishers in Type-II GFNs via the matrix method [10]. The bit-based division property analysis of Alzette found 16 balanced output bits with 63 active input bits at 6 rounds, but found no distinguisher at 7 rounds or for two chained Alzette instances [9]. This is an example of rapid saturation for a 32-bit-word ARX F; SL-128's F is different, so the number cannot be transferred directly.

### 2.3 Boomerang, rectangle, and sandwich

Hadipour–Nageler–Eichlseder developed an automated tool for searching boomerangs in GFSs; they reported a 23-round distinguisher for WARP and a 9-round distinguisher with 11-round key recovery for CLEFIA [11]. The tool models the GFS switch probability with MILP; transitions for an ARX F must be modeled separately. Cid et al. showed that the naive \(p^2q^2\) product cannot be trusted and that dependencies in the middle layer must be measured with the sandwich method and the Boomerang Connectivity Table (BCT) [12]. Rectangle/amplified boomerang is a quartet-combining framework [13]. In the sources I could access, I found no standard definition of “amortized boomerang”; it should not be treated as guaranteed.

### 2.4 Differential-linear

Gong et al. improved DL distinguishers in ARX with the “hourglass” structure; they provided theoretically and experimentally verified distinguishers up to 11–14 rounds for Alzette, 11 for Speck32, 12 for Speck48, and 16 for Speck96 [14]. These cover reduced rounds. A DL distinguisher with probability difference \(c\) needs roughly \(c^{-2}\) data; if \(c<2^{-64}\) at 32 rounds, it cannot be used via a codebook. \(c\) has not been measured for SL-128.

### 2.5 Algebraic attacks, degree, interpolation, and cube

In Alzette, the only nonlinear operation, 32-bit addition, has algebraic degree 31; in every output bit of 4-round Alzette there is a monomial of degree at least 32 [9]. Boura–Canteaut showed that the composition degree of an iterated permutation also depends on the degree of its inverse function [15]. Therefore, the “low degree” assumption can quickly become invalid in ARX. Interpolation relies on low-degree/sparse polynomial representations [16]; a cube attack looks for an output bit of low degree in selected plaintext variables, with complexity growing exponentially in the degree [17]. SL-128's 128-bit composition degree and cube dimensions must be measured; low degree should not be expected at 32 rounds.

### 2.6 Impossible differentials and zero-correlation

The FSE 2025 work of Chakraborty–Hadipour–Nguyen–Eichlseder provides a CP model that encodes modular addition with full-adder constraints and searches for probability-1 truncated differential trails and indirect contradictions [18]. Results include impossible differentials for 5-round ChaCha, 4-round SipHash/Chaskey, and 10-round LEA. Earlier, Cui et al. generalized MILP search to modular addition and applied it to HIGHT, SHACAL-2, LEA, and LBlock [19]. These are not 32-round results.

The concepts are distinct: an impossible differential is a differential with probability zero for a particular \((\Delta_{in},\Delta_{out})\); zero-correlation is exactly zero correlation for a particular pair of linear masks; an integral is a zero XOR sum over a chosen set. Sun et al. proved that a zero-correlation linear hull leads to an integral distinguisher, and that impossible differentials correspond to zero-correlation hulls of dual structures [20]. Thus the transformations can be tried; the concepts are not synonymous.

## 3. Prioritized and feasible experiments for SL-128

1. **RX trail search — high priority, low cost.** Using the exact RXDP in [4], model F's 5 additions and the key-schedule masks; for \(k\in\{1,2,3,7,8,12,16,17,24,31\}\), search for the best trail over 1–8 rounds. Under the same key, \(2^{20}\)–\(2^{24}\) pairs will reveal signals above roughly \(2^{-24}\). A crude optimistic scenario: with 3/4 per addition, 32 rounds give \((3/4)^{320}\approx2^{-133}\), which is worse than even the full codebook. First perform experimental verification at 4–8 rounds.

2. **Integral / division property — high priority, moderate data.** Verify the word-level 9-round pattern; build the carry-constrained SAT/SMT model for F from [7]. All \(2^{32}\) values of a 32-bit word amount to 64 GiB of raw data; their XOR can be computed in a streaming fashion. Validate on 4/8-bit toys, then search at the bit level. Alzette stopping at 6 rounds [9] lowers expectations for 32 rounds; no long SL-specific trail is known.

3. **Boomerang / rectangle — medium priority.** Search for high-probability XOR differentials of F; adapt the GFS switch model of [11]. \(2^{24}\) quartets in 4–7 rounds is a reasonable starting point. At 32 rounds, the naive data requirement becomes \(1/(p^2q^2)\), which quickly exceeds \(2^{64}\). The BCT/sandwich gain must be measured.

4. **Differential-linear — medium priority.** Combine F's differential and linear approximations over 4–6 rounds, and measure the correlation with \(2^{20}\)–\(2^{24}\) samples. At 32 rounds, the \(c^{-2}\) rule and rapid degree growth lower expectations; the hourglass method of [14] can be tried.

5. **Algebraic/cube/interpolation — low priority.** Extract the ANF degree and Möbius coefficients on 4/8-bit toys; perform saturation tests with small cubes. Full degree is expected at 32 rounds; there is no low-degree representation for interpolation. Prioritize it only if an unexpected drop is observed in reduced rounds.

6. **Impossible differential / ZC — low-to-medium priority.** Build the CP model of [18] for 4–10 rounds and cross-check it with a [19]-style MILP model. Key recovery comes after the distinguisher; known ARX results are well short of 32 rounds. The transformations of [20] are cheap consistency tests.

## 4. References

[1] D. Khovratovich, I. Nikolić. “Rotational Cryptanalysis of ARX.” FSE 2010. https://iacr.org/workshops/fse2010/content/slide/Rotational%20Cryptanalysis%20of%20ARX.pdf ; doi:10.1007/978-3-642-13858-4_19.

[2] T. Ashur, Y. Liu. “Rotational Cryptanalysis in the Presence of Constants.” IACR ToSC 2016(1):57–70. https://tosc.iacr.org/index.php/ToSC/article/view/535 ; doi:10.13154/tosc.v2016.i1.57-70.

[3] Y. Liu et al. “Rotational-XOR Cryptanalysis of Reduced-round SPECK.” IACR ToSC 2017(3):24–36. https://eprint.iacr.org/2017/1036 ; doi:10.13154/tosc.v2017.i3.24-36.

[4] A. Biryukov, B. Lambin, A. Udovenko. “Exact Formula for RX-Differential Probability Through Modular Addition for All Rotations.” FSE 2025 slides. https://iacr.org/submit/files/slides/2025/fse/fse2025/1_6/1_6_slides.pdf.

[5] Y. Todo. “Structural Evaluation by Generalized Integral Property.” EUROCRYPT 2015. https://eprint.iacr.org/2015/090.

[6] C. Boura, A. Canteaut. “Another view of the division property.” CRYPTO 2016. https://eprint.iacr.org/2016/554.

[7] L. Sun et al. “Automatic Search of Bit-Based Division Property for ARX Ciphers and Word-Based Division Property.” ASIACRYPT 2017. https://eprint.iacr.org/2017/860.

[8] H. Zhang, W. Wu. “Structural Evaluation for Generalized Feistel Structures and Applications to LBlock and TWINE.” INDOCRYPT 2015. https://link.springer.com/chapter/10.1007/978-3-319-26617-6_12.

[9] C. Beierle et al. “Alzette: a 64-bit ARX-box (feat. CRAX and TRAX).” CRYPTO 2020. https://eprint.iacr.org/2019/1378 ; doi:10.1007/978-3-030-56877-1_15.

[10] C. Blondeau, M. Minier. “Analysis of Impossible, Integral and Zero-Correlation Attacks on Type-II Generalized Feistel Networks Using the Matrix Method.” FSE 2015, 92–113. https://hal.science/hal-01199223.

[11] H. Hadipour et al. “Throwing Boomerangs into Feistel Structures: Application to CLEFIA, WARP, LBlock, LBlock-s and TWINE.” IACR ToSC 2022(3):271–302. https://tosc.iacr.org/index.php/ToSC/article/view/9858 ; doi:10.46586/tosc.v2022.i3.271-302.

[12] C. Cid et al. “Boomerang Connectivity Table: A New Cryptanalysis Tool.” EUROCRYPT 2018. https://eprint.iacr.org/2018/161.

[13] E. Biham et al. “The Rectangle Attack – Rectangling the Serpent.” EUROCRYPT 2001. https://eprint.iacr.org/2001/021.

[14] X. Gong et al. “Persistence of Hourglass(-like) Structure: Improved Differential-Linear Distinguishers for Several ARX Ciphers.” ASIACRYPT 2025 (major revision). https://eprint.iacr.org/2025/1667.

[15] C. Boura, A. Canteaut. “On the influence of the algebraic degree of \(F^{-1}\) on the algebraic degree of \(G \circ F\).” IEEE Trans. Information Theory 59(1), 2013. https://eprint.iacr.org/2011/503.

[16] T. Jakobsen, L. R. Knudsen. “The Interpolation Attack on Block Ciphers.” FSE 1997, 28–40. https://reo.nii.ac.jp/oja/ART0008586343/ ; doi:10.1007/BFb0052332.

[17] I. Dinur, A. Shamir. “Cube Attacks on Tweakable Black Box Polynomials.” EUROCRYPT 2009. https://eprint.iacr.org/2008/385.

[18] D. Chakraborty et al. “Finding Complete Impossible Differential Attacks on AndRX Ciphers and Efficient Distinguishers for ARX Designs.” FSE 2025. https://iacr.org/submit/files/slides/2025/fse/fse2025/3_29/3_29_slides.pdf ; doi:10.46586/tosc.v2024.i3.84-176.

[19] T. Cui et al. “New Automatic Search Tool for Impossible Differentials and Zero-Correlation Linear Approximations.” ePrint 2016/689. https://eprint.iacr.org/2016/689.

[20] B. Sun et al. “Links among Impossible Differential, Integral and Zero Correlation Linear Cryptanalysis.” CRYPTO 2015. https://eprint.iacr.org/2015/181.
