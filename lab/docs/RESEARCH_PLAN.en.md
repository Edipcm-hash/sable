# Sable Lab — Research Plan

> [Türkçe](RESEARCH_PLAN.md) | **English**

> This track is **not for production**. The goal is to design a new cipher, try to
> break it, and learn cryptanalysis. Any result is for educational/research purposes
> only. Production Sable continues to use standard primitives.

## 0. Method principles

- Design + reference implementation + test vectors first; cryptanalysis second.
- Every claim is verified by at least two independent implementations (Rust + Python reference).
- Statements such as "the avalanche is good", "it looks random", "it passed SP 800-22"
  are not security arguments; they are only tools for finding design flaws.
- Successful attacks (reduced-round distinguishers, weak-key classes) are published as
  openly as failures. A design change gets a new version number.
- No code or cryptographic material is shared with production Sable.
- No security claim is made before independent cryptographers review.

## 1. Status — v0.1 (completed)

- [x] SL-128 v0.1 design document: 128-bit block, 256-bit key, 32 rounds, 4-branch
  Type-2 GFN, two-lane ARX F, 8-word key schedule, pre/post whitening.
- [x] Dependency-free Rust reference; encryption/decryption; unit tests.
- [x] Independent Python reference; exact comparison on 9 KAT vectors.
- [x] Invertibility: 500 random samples + reduced rounds 0..=32.
- [x] Avalanche for a fixed sample: plaintext 64.430/128, key 64.512/128, key
  schedule 2174.660/4352, F 15.219/32; round-by-round table.
- [x] An analysis note documenting the limitations of these results and what they do not prove.

## 2. Next research questions

### A. Statistical and structural scanning (easy → medium)

- [ ] **A1. Multi-sample avalanche:** full-round and per-round averages with 100+ random
  keys/blocks; report the mean and confidence interval. Eliminate the single-sample fallacy.
- [ ] **A2. Input-output dependency matrix:** frequency with which each input bit affects
  each output bit; per-round 128×128 matrices and scanning for low-interaction cells.
- [ ] **A3. Weak-key / fixed-point scan:** with an acceptable sample, encryption fixed
  points, short cycles, symmetric keys (e.g. all-zero/all-one), rotational key relations.
- [ ] **A4. `F` function analysis:** XOR differential probabilities of addition mod 2³²
  (carry table), linear approximation correlations of a single-round F; if full search
  is expensive for 32-bit, start with an 8/16-bit reduced version.
- [ ] **A5. Algebraic degree:** ANF degree of F and of the rounds (e.g. 16-bit reductions
  or SAT-based evaluation); estimates and bounds for 32-bit.

### B. Differential and linear cryptanalysis (medium → hard)

- [ ] **B1. Reduced-round distinguishers:** high-probability input/output XOR differences
  for 1–8 rounds; random search + structural trail derivation.
- [ ] **B2. Good trail search:** probability upper bounds on the best differential/linear
  trails via MILP/SAT for ARX or a custom search.
- [ ] **B3. Linear cryptanalysis:** masks, correlations; best linear approximation and
  data-complexity estimate.
- [ ] **B4. Structural comparison:** the number of rounds needed to extend the found
  trails to 32 rounds; re-evaluate the design's round margin accordingly.

### C. Advanced / dedicated attacks (hard)

- [ ] **C1. Boomerang / rectangle and integral (square) attacks.**
- [ ] **C2. Rotational-XOR / rotational cryptanalysis:** whether constants and addition
  carries break the symmetry; the effect of constant choice on these attacks.
- [ ] **C3. Related-key attacks:** difference propagation in the key schedule; distinguisher
  search with a single-round key difference; weak-key classes.
- [ ] **C4. Slide and fixed-point attacks.**
- [ ] **C5. First timing/side-channel measurement:** measure that ARX operations contain
  no input-dependent branching; compiler output and a `dudect`-style test (measurement,
  not a claim).

### D. Design improvements (dependent on findings)

- [ ] Bring the number of rounds closer to evidence (margin based on reduced-round attacks).
- [ ] Simplify or strengthen the key schedule; related-key analysis.
- [ ] Constant choice (rotation amounts, round constants) and its effect on rotational attacks.
- [ ] Every change: new v0.x version, new KAT file, ANALYSIS update.

### E. Publication and independent review (much later)

- [ ] Design + analysis report; open-source and reproducible tools.
- [ ] Feedback from independent cryptographers / educational publication (IACR ePrint is a
  preprint; actual peer review is the journal/conference process).
- [ ] Retraction or a new design if there is a negative result.

## 3. Priority initial task list

1. A1 — increase the avalanche sample count (100 keys × 128 bit flips; statistical report).
2. A2 — per-round 128×128 dependency matrix (input-bit influence) and low-cell scan.
3. A4 — differential/linear table analysis on an 8/16-bit reduced F.
4. B1 — random differential distinguisher search for 2–6 rounds.
5. C3 — propagation of a single-bit difference in the key schedule across rounds; simple
   related-key distinguisher attempt.

Output for each task: code/tool + a short analysis note; whether the result is positive
or negative, `ANALYSIS.md` and, if needed, the new version document are updated.

## 4. Red lines

- SL-128 is never labeled "secure"; the best statement is "the attacks attempted so far
  failed, there is no known attack", and even that is not claimed without review.
- Production Sable continues with standard primitives (X25519, ML-KEM-768, HKDF-SHA-256,
  AES-256-GCM, Argon2id); no primitive from here enters the production format.
- Real secrets, money, and identity data are not protected with this cipher.

## 5. Status update — 20 December 2026 (literature round)

Literature synthesis and sourced attack/defense table: [LITERATURE.en.md](LITERATURE.en.md);
detailed notes [research/](research/). Completed:

- [x] **A1 (partial):** Multi-sample avalanche: 32 keys/blocks plaintext, 8 keys/blocks
  key; round-average table over 32 samples. `sl128 survey`.
- [x] **A2 (partial):** 128×128 bit influence matrix (1 fixed key, 64 blocks): mean
  0.5000, std 0.0626, consistent with random Binom(64, 0.5); no extreme cells.
- [x] **A3 (partial):** F is non-injective (collision examples); for rotated input under
  the same key there is no global rotational symmetry in F. Weak-key scan not done.
- [x] **A4 (partial):** single-bit XOR differential scan of F: for `Δx=0x80000000`,
  `0x80c488c0` at p≈0.006–0.009 (largely independent of the key). Full 32-bit DDT/LAT
  not derived.
- [x] **B1 (partial):** CASCADA fixed-key model; for fixed input difference
  `(80000000,0,0,0)`, a 2-round candidate with weight estimate 7 was found and verified
  empirically with p≈0.00777. At 3 rounds a candidate with weight estimate 26.313 was
  found; empirical test 0/2^32 matches (model expectation ≈51.5) → not verified/invalid.
  For the x1 MSB difference, a candidate with weight estimate ~27.23. Since the CASCADA
  weight model error is >0, these were not shown to be optimal; the all-input optimal
  2-round search was not completed either.
- [x] **C2 (partial):** Empirical RX scan (fixed key, α=0, rounds 1–3, 9 rotations, 20k
  samples) gave no signal. When input+keys are rotated together, at F level there are
  ~2^-9 matches at r=±1; not a full-cipher RX trail.
- [x] Literature review (4 focused notes) and sourced synthesis.

Next priorities (LITERATURE.md §5): 3–8 round differential trails; linear/zero-correlation;
RX and related-key trails with the key schedule; integral/division property; testing the
Özdemir–Rijmen-style generic multidimensional linear framework against the real F;
LAT/algebraic-degree analysis of F. The v0.1 design is unchanged; there is no break
obtained, only low-round trails and statistics.

## 6. Status update — 20 December 2026, second stage

New literature notes: [linear-cryptanalysis.en.md](research/linear-cryptanalysis.en.md),
[integral-algebraic.en.md](research/integral-algebraic.en.md),
[related-key-followup.en.md](research/related-key-followup.en.md). Independent verification:
[research/independent-verification.en.md](research/independent-verification.en.md).

- [x] **Linear (partial):** `linear_probe.py`; in F, N=200k, 32×32 single-bit
  correlations at random-expectation level (max |corr| 0.0074–0.0083, reference 0.00833).
  In the full cipher, N=100k, no |corr|>0.02 over 2–8 rounds; in 1 round 64 deterministic
  structural correlations. No multi-bit masks, linear hull, zero-correlation. CASCADA
  `LinearMask` could not run because it lacks the constant-addition partial
  `BvAdd_{·,c}` model → a custom `LinearModelBvAddCt` needs to be written.
- [x] **Integral (partial):** `integral_probe` (Rust example): 1–10 rounds with 16-bit
  lower/upper and 20-bit subspaces; non-constant balanced output words only up to 4
  rounds, none in rounds 5–10. No full 32-bit word (2^32 blocks) and no
  division-property/MP proof.
- [x] **Key schedule (partial):** `key_schedule_probe.py`: `key_mix_pass` invertible
  2000/2000; RC(4)=RC(39)=0x0747f649 repetition (to be fixed in v0.2); 34 blocks of 6
  special keys unique; related-key rotation scan (rounds 1–2, r∈{1,8,16,31}, 20k
  samples) gave no signal. No full SMT related-key search.
- [x] **Differential:** a 3-round candidate (weight estimate 26.313) was found; with
  `trail_verify`, 0 matches in 2^32 samples → not verified (it did not occur at the
  intended probability). All-input optimal 2-round, 1-round RX SMT, and RX search with
  the key schedule were not completed.
- [ ] **Algebraic/division property:** Only literature and cost analysis were done; no
  bit-based MP/division-property tool was set up. Future work.
- [ ] **Boomerang/DL/zero-correlation/related-key SMT:** Not done.
- [x] Independent verification agent: numerical claims verified exactly; the "optimal"
  claim was corrected (CASCADA model error >0), validation of the input-difference
  decomposition was added, and `Zeroizing` usage in production error paths was strengthened.

## 7. Status update — 20 December 2026, SL-128 v0.2

v0.2 contains a single design change: the SplitMix64-based RC generator that removes the
`RC(4)=RC(39)` round-constant repetition found in v0.1. The 32 rounds, GFN, F, key
mixing pass, and sizes are unchanged. Details: [ANALYSIS_v0.2.en.md](ANALYSIS_v0.2.en.md).

- [x] **RC fix:** 68/68 constants unique, none zero; Rust unit test +
  `key_schedule_probe.py`. RC(4)≠RC(39).
- [x] **New KAT:** `vectors/sl128_v0.2.txt` (9 vectors); Rust and independent Python 9/9.
  v0.1 KAT file in the archive.
- [x] **Re-measurement (partial):** survey (avalanche/influence matrix), F probe, 2-round
  CASCADA candidate + empirical verification, linear single-bit (2–8 rounds), integral
  (1–10 rounds), RX (1–3 rounds), key schedule/related-key rotation scans.
- [ ] **Not done:** 3+ round CASCADA searches for v0.2, all-input optimal searches,
  multi-bit linear/linear hull/zero-correlation, boomerang/DL, division property/MP, and
  CASCADA related-key SMT. The 3-round candidate from v0.1 belonged to v0.1 and could not
  be verified empirically; it is not a v0.2 result.
- These measurements are not a security proof; SL-128 v0.2 is also not for production.
