# SL-128 key schedule, related-key attacks, and security margin

> [Türkçe](key-schedule-design.md) | **English**

**Scope.** This note compares the key schedule and 32-round choice of SL-128 v0.1 in the [design document](../DESIGN.en.md) with the literature; it does not claim a new attack. [D] refers to the local document, and numbers refer to the references.

## 1. Summary

SL-128 v0.1 uses a 128-bit block, a 256-bit key, a 32-round four-branch Type-2 GFN, two ARX F calls, and pre/post XOR whitening. The key schedule updates the 8×u32 state with two consecutive in-place `key_mix_pass` calls before each block extraction, rotates the words left by one, and produces 34 128-bit blocks (`pre`, 32 round keys, `post`) [D]. The literature I surveyed shows that good avalanche is not a security proof; in ARX, structural key weaknesses can extend to the full round count, although most require a strong model or large data volumes. For now, SL-128's 32 rounds and “256-bit key security” are goals, not verified results.

## 2. Findings from the literature

### 2.1 Principles, diffusion, symmetry, and whitening

NISTIR 8319 defines the security margin as the “extra” rounds beyond those broken by the best known attacks; it emphasizes that the margin cannot be reduced to a single number and is usually measured in the single-key model [1]. Turan says security also depends on key generation in the application: in protocols using a proper KDF, related-key resistance may not be the primary concern; on the other hand, overly simplified key schedules have produced large weak-key classes [2]. Huang and Lai note that many attacks rely on the key schedule distributing key bits poorly along the round function's diffusion path, that the two diffusions must be studied together, and that overlapping paths can lead to key leakage (abstract accessed) [4].

SPARX's rationale is a concrete example: reuse components, mix key bits quickly, tie round keys to the round index, and limit high-probability differential patterns in the key update [3]. Slide attacks can work independently of the round count in self-similar iterative structures such as periodic round keys; adding a constant or round counter disrupts the obvious form, while more advanced variants require investigation [5]. Whitening is not an automatic safeguard either: Grassi et al. show that weak whitening keys in AES can carry distinguishers over more rounds and that chosen-key distinguishers requiring no related key can be constructed [9]. SL-128's `pre` and `post` values are not independent; they are derived from the same 256-bit state [D]; the three must be evaluated together.

### 2.2 Lessons from ARX ciphers

**HIGHT.** For HIGHT, a 32-round, 64-bit-block, 128-bit-key, eight-branch Type-2 GFN, Koo et al. exploit the “overly simplified” key schedule in which additive key differences propagate to the subkeys with probability 1. The full-round related-key rectangle attack requires 2^123.169 encryptions, 2^57.84 data, and four related keys for 2^126 weak keys; the same attack is extended to the entire key space with four related keys in 2^125.833 time, slightly below 2^128 brute force [7]. It is not practical because of the data cost and the related-key oracle; nevertheless, it shows that 32 rounds and the initial analyses do not guarantee ideal-cipher behavior.

**LEA.** In LEA-128 (24 rounds), the related-key characteristics up to 11 rounds found by the designers held only for a small portion of the key space. Using SMT-based search, Azimi et al. found weak related-key characteristics valid for all key pairs up to seven rounds; strong characteristics with weight below 128 reached only four rounds, and no equivalent keys were found [6]. This is not a full-cipher attack, but it shows that good avalanche does not erase structural ARX trails.

**Speck and SPARX.** The 2013 study on Speck reports reduced-round differential/rectangle results such as 11/22, 12/23, 15/27, 15/29, and 18/34, along with related-key/rotational attacks reaching full or nearly full rounds for large weak-key classes (abstracts accessed) [8]. SPARX, meanwhile, shows that Wide Trail is intended for S-box-based SPNs and does not apply directly to ARX; it establishes single-trail differential/linear probability bounds through the Long Trail strategy. For SPARX-64/128, five steps were deemed sufficient while eight steps were used, with the margin reported as approximately 37% [3]. ChaCha is an ARX stream cipher, not a block cipher [3]; being an inspiration for F does not provide a key-schedule security argument.

### 2.3 Models, GFN bounds, and security margin

In a related-key attack, the adversary has access to encryptions under unknown keys and knows or chooses the difference between the keys [1]. Azimi et al. model this through the joint probability of the key-schedule and encryption differentials; they distinguish strong characteristics with key-difference probability 1 from weaker ones [6]. NISTIR 8319 says that generating keys uniformly at random or restricting relationships between them can prevent RKA; on the other hand, it lists related-key results even for the full 14 rounds of AES-256 [1]. So even a standard design is not an ideal cipher; however, it should not be considered a practical threat without considering complexity, data, and the oracle. Chosen-key distinguishers test deviation from an ideal cipher through the freedom to choose keys; they are not, by themselves, secret-key recovery [9].

On the GFN side, Shen et al. improve the bounds for Type-1/2/3 and other GFNs built with random round functions; they show that a TBC-based GFN provides 2n-bit security with enough rounds [10]. These results do not cover SL-128's fixed, keyed ARX F or its connection to the key schedule. SPARX's bounds assume Markov independence and averaging over keys; the authors state that they do not cover differential effects beyond a single trail, linear hulls, or weak keys [3]. Klinec et al.'s large-scale randomness tests on round-reduced functions position anomalies as an automated first step; avalanche and statistical tests are not proofs of cryptanalytic security margin [11].

## 3. Concrete recommendations and tests for SL-128

1. **Separate the claims and the threat model.** Single-key PRP, related-key, weak-key, and chosen-key claims should be stated separately. Each attack should be reported with time, data, memory, success probability, number of related keys, and oracle model [1,6]. A 256-bit key length is not a security measure by itself; the generic distinguishing bound arising from the 128-bit block must also be taken into account.
2. **Test the key schedule formally.** One positive property directly apparent from the document's definition is that, because F does not read the `s[j]` word being updated, each step can be reversed in the reverse order `j=7..0`; therefore each `key_mix_pass` and the 256-bit internal-state transition are invertible [D]. This does not cover the compression of the 128-bit block extraction. SMT/SAT should be used to check whether pairs K≠K′ produce all 34 blocks identically (in particular `pre`, `rk[0]`, `rk[31]`, `post`); smaller structural equivalences should also be searched for.
3. **Search for related-key trails.** Try XOR, additive modulo 2^32, and rotational-XOR key differences separately; search for probability-1 difference propagation from the master key to the round keys, the longest high-probability characteristics, and the weak-key fraction. As in the HIGHT lesson, do not evaluate additive differences using XOR-only models. Bit-vector SMT models can be used for ARX with addition by a constant [6]; since the state is 256 bits, start with reduced block/pass counts and then extend to all 34 blocks.
4. **Audit slide, fixed-point, cycle, and constant properties.** Search for fixed points/cycles of the key state, collisions among `rk[r]=rk[r′]` or between `pre`/`post` and round keys, and repetitions or short-period relations among the RC values for `n=0..67`. Also test whether a key difference shifts the state forward by t blocks and creates a slid pair between `E_K` and `E_K′`. Round constants and whitening make obvious sliding difficult; they are not proven to rule out advanced variants [5]. Zero, all-one, repeated-word, and symmetric keys should also be scanned.
5. **Justify 32 rounds with an actual round bound.** For F and the key schedule, bit-level differential/linear trails, boomerang/rectangle, integral/division property, rotational-XOR, and algebraic-degree analyses should be performed in both the single-key and related-key models. Do not claim “32 rounds are secure” without determining the round count `r*` reached by the best attack; word dependency in four rounds is only a word-level observation. Wide Trail does not apply directly to this structure, and SPARX's Long Trail bound is specific to its design [3]. The GFN theorems, in turn, assume random round functions [10].
6. **Report the margin and limitations.** Once `r*` is found, explicitly state how many extra rounds remain, as in NISTIR [1]; add data/time targets, success probability, and uncovered key classes. If no attack is found, do not say “32 rounds are secure”; say “no attack was found with these models and sources,” and present avalanche/randomness tests only as sanity checks [11]. If F, RC, KEY_ROT, or the round count changes, the tests must be repeated.

## 4. References

[1] N. Mouha (2021). *Review of the Advanced Encryption Standard*. NISTIR 8319. [doi:10.6028/NIST.IR.8319](https://doi.org/10.6028/NIST.IR.8319).

[2] M. Sönmez Turan (2024). *Design Trends in Lightweight Ciphers*. Symmetric Cryptography, ISTE Science Publishing. [NIST PDF](https://tsapps.nist.gov/publication/get_pdf.cfm?pub_id=932406).

[3] D. Dinu, L. Perrin, A. Udovenko, V. Velichkov, J. Großschädl, A. Biryukov (2016). *Design Strategies for ARX with Provable Bounds: Sparx and LAX*. ASIACRYPT 2016, LNCS 10031, 484–513. [doi:10.1007/978-3-662-53887-6_18](https://doi.org/10.1007/978-3-662-53887-6_18).

[4] J. Huang, X. Lai (2014). *Revisiting key schedule's diffusion in relation with round function's diffusion*. Designs, Codes and Cryptography 73(1), 85–103. [doi:10.1007/s10623-013-9804-9](https://doi.org/10.1007/s10623-013-9804-9).

[5] A. Biryukov, D. Wagner (1999). *Slide Attacks*. FSE 1999, LNCS 1636, 245–259. [doi:10.1007/3-540-48519-8_18](https://doi.org/10.1007/3-540-48519-8_18).

[6] S. A. Azimi, A. Ranea, M. Salmasizadeh, J. Mohajeri, M. R. Aref, V. Rijmen (2020). *A Bit-Vector Differential Model for the Modular Addition by a Constant*. ASIACRYPT 2020, LNCS 12491, 385–414. [doi:10.1007/978-3-030-64837-4_13](https://doi.org/10.1007/978-3-030-64837-4_13).

[7] B. Koo, D. Hong, D. Kwon (2011). *Related-Key Attack on the Full HIGHT*. ICISC 2010, LNCS 6829, 49–67. [doi:10.1007/978-3-642-24209-0_4](https://doi.org/10.1007/978-3-642-24209-0_4).

[8] F. Abed, E. List, S. Lucks, J. Wenzel (2013). *Cryptanalysis of the Speck Family of Block Ciphers*. IACR ePrint 2013/568. [ePrint](https://eprint.iacr.org/2013/568).

[9] L. Grassi, G. Leander, C. Rechberger, C. Tezcan, F. Wiemer (2020). *Weak-Key Distinguishers for AES*. SAC 2020; ePrint 2019/852. [ePrint](https://eprint.iacr.org/2019/852).

[10] Y. Shen, C. Guo, L. Wang (2020). *Improved Security Bounds for Generalized Feistel Networks*. IACR Transactions on Symmetric Cryptology 2020(1), 425–457. [doi:10.13154/tosc.v2020.i1.425-457](https://doi.org/10.13154/tosc.v2020.i1.425-457).

[11] D. Klinec, M. Sýs, K. Kubíček, P. Švenda, V. Matyáš (2022). *Large-scale Randomness Study of Security Margins for 100+ Cryptographic Functions*. SECRYPT 2022, 134–146. [doi:10.5220/0011267600003283](https://doi.org/10.5220/0011267600003283).

[D] Sable Lab. *SL-128 v0.1 — Design Document*, §§3–6, 19 December 2026. [Local document](../DESIGN.en.md).

**Access note.** [1,2,3,5,6,11] were read from full/accessible copies; [7] was read via a publisher preview. For [4,8,9,10], only abstracts and index snippets were used because of a paywall or PDF restriction.
