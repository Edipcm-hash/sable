# SL-128 Analysis Tools (Research)

> [Türkçe](README.md) | **English**

This directory contains the Python experiments carried out in addition to the
`lab/sl128` Rust reference. All of them are **for research purposes**; none is a
security proof. SL-128 is not for production. The scripts use the current SL-128
**v0.2** reference (`lab/reference/sl128_ref.py`). v0.1 figures are historical and do
not carry over to v0.2; v0.2 measurements are in `lab/docs/ANALYSIS_v0.2.md`.

## Standard-library-only scripts

From the repository root, with Python 3.12+ (system Python 3.14 on this machine):

```powershell
python lab\analysis\f_probe.py --samples 6000     # F differential + collisions + rotation
python lab\analysis\verify_trail.py                # verification of the 2-round candidate with estimated weight 7
python lab\analysis\rx_empirical.py                # empirical RX scan (α=0, 1–3 rounds)
python lab\analysis\key_schedule_probe.py          # RC repetition, invertibility, related-key
python lab\analysis\linear_probe.py                # requires numpy; linear correlation
```

In the `verify_trail.py` output, 705 matches in 100,000 samples were measured for the
v0.2 sample key (p≈0.00705); four random keys gave 0.00700–0.00765. `rx_empirical.py`
finds no signal in this sample; it is a negative result. `key_schedule_probe.py`
confirms in v0.2 that 68/68 constants are unique and nonzero; `RC(4)≠RC(39)` (in v0.1
`RC(4)=RC(39)=0x0747f649`). `key_mix_pass` comes out invertible 2000/2000.
`linear_probe.py` shows that single-bit correlations for F (N=200k) and for SL-128's
2–8 rounds (N=100k) are at noise level; in 1 round there are 64 deterministic
structural correlations (not an attack). If `numpy` is not installed:
`python -m pip install numpy`.

The integral experiment is a Rust example (release recommended):

```powershell
cd lab\sl128
cargo run --release --offline --example integral_probe
```

With 16-bit lower/upper halves and 20-bit lower parts, rounds `1..=10` are tried;
non-constant balanced output words are found only up to 4 rounds, and none in 5+ rounds
(details: lab/docs/ANALYSIS.md §8.2).

## Automated SMT searches with CASCADA

CASCADA (MIT) is an external tool; it is not copied into the repository. `lab/tools/`
is not tracked by git. Installation on this machine:

```powershell
# 1) Clone CASCADA (a drop-in replacement for ArxPy)
git clone --depth 1 https://github.com/ranea/CASCADA.git lab\tools\CASCADA

# 2) Python 3.12 venv (CASCADA's class-property usage is incompatible with Python 3.14)
python -m pip install uv
python -m uv python install 3.12
python -m uv venv --python 3.12 lab\tools\.venv
python -m uv pip install --python lab\tools\.venv\Scripts\python.exe `
    cython sympy bidict cffi wurlitzer pysmt z3-solver numpy

# 3) Before each invocation
$env:PYTHONPATH = "C:\Users\Administrator\Desktop\DigEngine\lab\tools\CASCADA"
$env:PYTHONWARNINGS = "ignore"
$env:PYTHONIOENCODING = "utf-8"
```

Notes:

- CASCADA uses `btor` (Boolector) examples in the docs; on this machine `pyboolector`
  could not be built via pip (no CMake). We used the `z3` solver.
- CASCADA must be run on Python 3.12; in 3.14, `classmethod @property` usage is no
  longer supported, so the error `isinstance() arg 2 must be a type` is raised.

### Model and searches

```powershell
# Verify that the model matches the Python reference + 1-round optimal search (fast)
lab\tools\.venv\Scripts\python.exe lab\analysis\cascada_sl128.py --initial-rounds 1 --final-rounds 1

# 2-round weight search for a fixed input difference (~1–5 s)
lab\tools\.venv\Scripts\python.exe lab\analysis\cascada_targeted.py `
    --rounds 2 --input-diff "80000000,00000000,00000000,00000000" --max-weight 40

# MSB difference in x1 (took ~246 s on this machine)
lab\tools\.venv\Scripts\python.exe lab\analysis\cascada_targeted.py `
    --rounds 2 --input-diff "00000000,80000000,00000000,00000000" --max-weight 40

# RX probe (1-round weight search did not complete within 300 s)
lab\tools\.venv\Scripts\python.exe lab\analysis\cascada_rx_probe.py --initial-rounds 1 --final-rounds 1
```

`cascada_sl128.py` uses a fixed-key model (single-key differential): the round keys of
the fixed `KEY_HEX` key are embedded in the CASCADA function as constants.
`cascada_targeted.py` fixes **all** of the four input words with `var_prop2ct_prop`.
(In the first attempt only the nonzero words were fixed; the solver could add
differences to the words we "thought were zero"; this bug was fixed.)

### Known limitations / results

- **The CASCADA weight model is approximate for this circuit** (`ch_model.error()≈8.3985`
  in v0.2; it was ≈7.94 in v0.1).
  The script takes the first element of the generator and stops; therefore the output is
  "a characteristic found and an estimated weight"; **it is not shown to be optimal**.
  The verification agent found this; the title/output were corrected accordingly. More
  time, consuming the generator, or a better solver/setting is needed.
- In v0.1 the optimal-weight search over all input differences for 1–2 rounds did not
  complete within 300 s; this search was not repeated in v0.2.
  `validity` mode returns only valid (not optimized) characteristics.
- `(80000000,0,0,0)` → 2 rounds, estimated weight 7: `(0,0,80000000,80c488c0)`. In v0.2,
  `verify_trail.py` gives p≈0.00705 (705/100000; theoretical 2^-7≈0.00781). This is the
  first trail found.
- `(0,80000000,0,0)` → 2-round estimated weight ~27.23 in v0.1 (246.5 s); not searched
  again in v0.2.
- The candidate with estimated weight **26.313** found in v0.1 for 3 rounds with
  `(80000000,0,0,0)` (output `(00000000,80000000,004007c0,02040204)`) gave **0 matches**
  in 2^32 random pairs with `trail_verify` (model expectation ≈51.5): it could not be
  verified. This is a v0.1 candidate; the 3-round search was not repeated in v0.2.
- In v0.1 the 1-round RX SMT search did not complete within 300 s; it was not repeated
  in v0.2. For linear SMT, CASCADA lacks the constant-addition partial model
  `BvAdd_{·,c}` of `LinearMask`; the empirical `linear_probe.py` was used instead
  (details: `lab/docs/research/linear-cryptanalysis.md`).
- CASCADA/ArxPy/venv are under `lab/tools/` and excluded by `.gitignore`; these tools
  are not needed for repository work. Only the `sl128` Rust crate runs standalone.
