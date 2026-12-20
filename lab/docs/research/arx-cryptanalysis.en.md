# Cryptanalysis and Automated Trail Search in ARX Block Ciphers: A Research Note for SL-128 v0.1

> [Türkçe](arx-cryptanalysis.md) | **English**

## 1. Summary

This survey found no published cryptanalysis specific to SL-128 v0.1. The literature advances along three lines: computing differential/linear probabilities of modular addition [1,2,16]; trail search with SAT, MILP, SMT, and constraint programming (CP); recent methods that window carry propagation find differential trails with probability greater than $2^{-256}$ for 4 rounds of the ChaCha core [3,11,15-17]; rotational/RX, differential-linear (DL), boomerang, integral, and impossible-differential attacks [4-10,12-15]. Automated search improved differential/linear trails for Speck. ChaCha/Salsa rotation results mostly hold under related-key, permutation, or independence assumptions; they are not full-cipher attacks. SL-128's 32 rounds are not a security argument; the following are proposals for finding trails in reduced rounds.

## 2. Findings from the literature

### 2.1 Addition, carries, and probability

Lipmaa–Moriai compute the XOR-differential probability of modular addition in $\Theta(\log n)$ time and find good differentials [1]; Wallén studies its linear approximations [2]. In SL-128's $F$, one addition by a constant ($u=x+k_0$) and four variable additions occur in succession; the key schedule also contains additions by constants. Azimi et al. construct the first bit-vector differential model for modular addition by a constant, using $O(\log_2 n)$ constraints and yielding a $\log_2$ probability; they improve the related-key trails of TEA, XTEA, HIGHT, and LEA [16].

When tracking an XOR difference at the word level, addition manages carries while a fixed rotation only permutes bits. Multiplying local weights under independence across rounds is a common heuristic. Mouha–Preneel show that in Salsa20 these assumptions do not always hold and that the actual differential probability can differ, and they propose a more accurate estimate [3]; ArxPy also advises checking the theoretical weight by sampling [23]. Because $F$ reuses the same intermediate values, the independent-addition assumption is a particularly unfounded heuristic for SL-128.

### 2.2 Speck's design and the SPARX lesson

Beaulieu et al.'s designer note explains that in SPECK nonlinearity comes from modular addition, while XOR and rotation provide linear mixing, and that the round function is reused in key generation. The same note states that they searched for the best differential/linear trails with Matsui's algorithm and SAT/SMT [19]. Abed et al. use traditional differential and rectangle attacks to reach 11 of 22 rounds in Speck32/64 [20]. Fu et al. apply MILP-based ARX trail search to Speck under the independent-input/round assumption; they report better differential/linear trails and the best differential attacks by round count for Speck48/64/96/128 [11].

SPARX's Long Trail approach gives provable bounds on single-trail differential/linear probabilities for any number of rounds, using large ARX “S-boxes” and sparse linear layers [18]. “Full-word dependency in four rounds” is neither such a bound nor a good avalanche measurement.

### 2.3 Rotational, RX, ChaCha/Salsa, and DL

Khovratovich–Nikolić bring rotational cryptanalysis to ARX [4]. Khovratovich et al. show in 2015 that chained additions do not form a Markov chain from a rotational perspective, so the probability cannot simply be multiplied by the number of additions [5]. Ashur–Liu introduce the RX-difference for ARX with constants and give a transition-probability formula for addition; they experimentally verify a 7-round RX distinguisher in Speck32/64 [6]. Liu et al. were the first to search for RX trails with SAT/SMT; they find 10-, 11-, and 12-round distinguishers in a particular weak-key class of Speck32/64 (better than the previous 9-round differential characteristic) and trails up to 15 rounds in Speck48 versions [7].

Barbero et al. study the nonzero RX probability after the first quarter-round in a related-key scenario on ChaCha20; with suitable inputs and independence assumptions they obtain a probability greater than $2^{-256}$, demonstrating that constants change the value [8]. Ito reports rotational distinguishers up to about 8 rounds in the ChaCha permutation ($2^{-489.6}$) and up to about 32 rounds in the Salsa permutation ($2^{-506.752}$) [9]. These are not full-cipher attacks. Beierle et al. improve the ARX-oriented DL framework and apply it to Chaskey and ChaCha [10]. Window Heuristic finds a differential trail with probability greater than $2^{-256}$ for 4 rounds of the ChaCha core, and a 6-round boomerang distinguisher, while improving key recovery in LEA [17]. Although SL-128's $[16,12,8,7]$ rotations are evocative of the ChaCha quarter-round, the round linkage, key injection, and key schedule differ; the results do not transfer directly.

### 2.4 Other attacks, automation, and tools

Boomerang: Wang et al. accelerate the boomerang connectivity table of modular addition using dynamic programming; with SAT search they find 10-round ($2^{-29.15}$) trails in Speck32/64 and 12-round ($2^{-44.15}$) trails in Speck48/72, and fix a probability error in LEA [14]. Integral/algebraic: Sun et al.'s MILP division property model extends distinguishers by one round in HIGHT and LEA and gives a 15-round distinguisher for TEA/XTEA [12]. Hu–Yap improve Speck integrals with “perfect monomial prediction”; they give the exact degree (31) of the output bits of 7-round Speck-32 [13]. Impossible differential/zero-correlation: Chakraborty et al. incorporate indirect contradictions into ARX/AndRX using CP; they report new distinguishers for ChaCha, Speck, Chaskey, LEA, and SipHash [15].

Automation: SAT [3] → MILP [11] → SMT with constant addition [16] → Window Heuristic [17]. The latest work bounds carry propagation to $w_s$ consecutive positions ($w_s=0$ is full linearization, $w_s=n$ is the normal model). It applies SAT/MILP and its parallel versions to the ChaCha core, Speck, LEA, and HIGHT, clearly outperforming earlier models [17]. Failure to find a trail is not a security proof; the probability of a found trail must be verified by sampling.

CASCADA (MIT) uses bit-vector SMT to search for differential, related-key, RX, impossible differential/RX, linear, and zero-correlation distinguishers; the ArxPy 0.3 README states that ArxPy is CASCADA's predecessor [21,23]. The CryptoSMT (MIT) README says it provides optimal trails and probability estimates for Speck, Salsa20, ChaCha20, etc. [23]. CLAASP (GPLv3) generates evaluation code from DAG components on top of SageMath, along with SAT/SMT/CP/MILP models and statistical/algebraic tests [22]. All three can be downloaded from public repositories; SL-128 has to be defined in their respective interfaces. Only the landing page of the anonymous code link for Window Heuristic was visible; the current version could not be verified [17].

**Access limitation:** Most ePrint PDFs could not be downloaded directly because of bot protection; abstract pages, publisher pages, repository README/API content, and full-text excerpts indexed by search engines were used.

## 3. Concrete experiment and tool recommendations for SL-128

The following are recommendations from this note, not results for SL-128. Durations are rough CPU-based estimates for a single researcher, including development.

- **P0 — F unit, 1–3 days, low cost.** Model $F$ in CASCADA/ArxPy: a constant-addition model for $u=x+k_0$ [16], ordinary addition for the four $u\mathrel{+}=v$ operations, and bit wiring for rotations. First test the model code on an 8/16-bit toy version with adapted rotations (debugging only), then move to 32-bit. Start with single-bit differences; an MSB difference is a suitable candidate because it generates no carry in the first addition (an arithmetic observation). For chosen $\alpha\to\beta$ pairs, measure the empirical probability with several keys and $2^{16}$–$2^{24}$ samples, and record the difference from the theoretical weight [3,23].
- **P0/P1 — reduced-round Monte Carlo, 2–5 days, low–medium cost.** Over 1–12 rounds, measure the output-difference distribution with random input pairs; use single-word/several-bit masks and truncated outputs. For a bias of probability $p$, the crude sample requirement is $O(p^{-2})$; you cannot verify the region $p<2^{-20}$ this way on a CPU. Compare the same mask against the random-permutation baseline, use several fixed keys, and report results by key.
- **P1 — full model, RX, and linear, 1–2 weeks, medium–high cost.** First model the encryption rounds with fixed/independent round keys and search for optimal differential trails over 1–8 rounds; if needed, scan $w_s=0,2,4,8,16,32$ with Window Heuristic [17]. Add the key schedule and run related-key differential and RX modes separately; the 256-bit state and sequential updates increase the cost. A related-key weakness does not prove single-key security; do not multiply RX probability by the number of additions [5].
- **P2 — advanced attacks, weeks–months, high cost.** Once differential trails mature, one can try linear trails [11,16], empirical estimation of correlation for DL [10], boomerang/rectangle from short high-probability trails (SAT-ABCT [14]), impossible differential/zero-correlation with CP [15], and integral/algebraic degree methods (division property/monomial prediction [12,13]). The internal midpoint of $F$ can be studied as a standalone component model; do not promise results without finding a distinguisher for the whole cipher.

Every experiment should report the number of rounds, key model, assumptions, sample count, solver version, and theoretical/empirical weight difference; negative results should also be recorded. The security of 32 rounds can only be discussed with a full-cipher attack or a sound bound argument.

## 4. References

1. H. Lipmaa, S. Moriai. "Efficient Algorithms for Computing Differential Properties of Addition." FSE 2001. https://eprint.iacr.org/2001/001
2. J. Wallén. "Linear Approximations of Addition Modulo $2^n$." FSE 2003. https://doi.org/10.1007/978-3-540-39887-5_20
3. N. Mouha, B. Preneel. "Towards Finding Optimal Differential Characteristics for ARX: Application to Salsa20." IACR ePrint 2013/328. https://eprint.iacr.org/2013/328
4. D. Khovratovich, I. Nikolić. "Rotational Cryptanalysis of ARX." FSE 2010, pp. 333–346. https://doi.org/10.1007/978-3-642-13858-4_19
5. D. Khovratovich et al. "Rotational Cryptanalysis of ARX Revisited." FSE 2015. https://eprint.iacr.org/2015/095
6. T. Ashur, Y. Liu. "Rotational Cryptanalysis in the Presence of Constants." IACR ePrint 2016/826. https://eprint.iacr.org/2016/826
7. Y. Liu et al. "Rotational-XOR Cryptanalysis of Reduced-round SPECK." IACR ToSC 2017(3):24–36. https://eprint.iacr.org/2017/1036
8. S. Barbero, D. Bazzanella, E. Bellini. "Rotational Cryptanalysis on ChaCha Stream Cipher." Symmetry 14(6):1087, 2022. https://doi.org/10.3390/sym14061087
9. R. Ito. "Rotational Cryptanalysis of Salsa Core Function." ISC 2020. https://doi.org/10.1007/978-3-030-62974-8_8
10. C. Beierle, G. Leander, Y. Todo. "Improved Differential-Linear Attacks with Applications to ARX Ciphers." CRYPTO 2020. https://eprint.iacr.org/2020/775
11. K. Fu et al. "MILP-Based Automatic Search Algorithms for Differential and Linear Trails for Speck." FSE 2016. https://eprint.iacr.org/2016/407
12. L. Sun et al. "MILP-Aided Bit-Based Division Property for ARX-Based Block Cipher." IACR ePrint 2016/1101. https://eprint.iacr.org/2016/1101
13. K. Hu, T. Yap. "Perfect Monomial Prediction for Modular Addition." IACR ToSC 2024(3):177–199. https://doi.org/10.46586/tosc.v2024.i3.177-199
14. D. Wang, B. Wang, S. Sun. "SAT-aided Automatic Search of Boomerang Distinguishers for ARX Ciphers (Long Paper)." IACR ToSC 2023. https://eprint.iacr.org/2023/202
15. D. Chakraborty et al. "Finding Complete Impossible Differential Attacks on AndRX Ciphers and Efficient Distinguishers for ARX Designs." IACR ToSC 2024(3):84–176. https://doi.org/10.46586/tosc.v2024.i3.84-176
16. S. A. Azimi et al. "A Bit-Vector Differential Model for the Modular Addition by a Constant." ASIACRYPT 2020. https://eprint.iacr.org/2020/1025
17. E. Bellini, D. Gérault, J. Grados, T. Peyrin. "The Window Heuristic: Automating Differential Trail Search in ARX Ciphers with Partial Linearization Trade-offs." CT-RSA 2025, pp. 3–26. https://eprint.iacr.org/2024/1743
18. D. Dinu et al. "Design Strategies for ARX with Provable Bounds: SPARX and LAX (Full Version)." ASIACRYPT 2016. https://eprint.iacr.org/2016/984
19. R. Beaulieu et al. "Notes on the design and analysis of SIMON and SPECK." IACR ePrint 2017/560. https://eprint.iacr.org/2017/560
20. F. Abed, E. List, S. Lucks, J. Wenzel. "Cryptanalysis of the Speck Family of Block Ciphers." IACR ePrint 2013/568. https://eprint.iacr.org/2013/568
21. A. Ranea, V. Rijmen. "Characteristic Automated Search of Cryptographic Algorithms for Distinguishing Attacks (CASCADA)." IET Information Security 16(6):470–481, 2022. https://eprint.iacr.org/2022/513
22. E. Bellini et al. "CLAASP: a Cryptographic Library for the Automated Analysis of Symmetric Primitives." SAC 2023; IACR ePrint 2023/622. https://eprint.iacr.org/2023/622
23. Software documentation: ArxPy 0.3 (MIT), https://github.com/ranea/ArxPy; CASCADA (MIT), https://github.com/ranea/CASCADA; CryptoSMT (MIT), https://github.com/kste/cryptosmt; CLAASP (GPL-3.0), https://github.com/Crypto-TII/claasp. Accessed: 19.12.2026.
