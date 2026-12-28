# SMT / formal framing checks

> **English** | [Türkçe](README.tr.md)

**Status:** applies to v2.4.0; the seven checks were added in v1.1 and are unchanged.

The checker provides model-level SMT proofs for the chunk-framing arithmetic and domain separation
used by `src/container.rs`. The checker is `scripts/check_formal.py`, using Z3
(`z3-solver==5.5.0.0`, optional Python package); CI runs it in the `formal` job.

Run:

```powershell
python -m pip install --disable-pip-version-check z3-solver==5.5.0.0
python scripts/check_formal.py
```

Every property is negated and Z3 must return `unsat` (no counterexample):

1. Big-endian 32-bit counter encoding is injective for all `u32` values.
2. `nonce_prefix || BE32(counter)` is injective in the counter for all `u32` values.
3. A non-final increment after the `counter == u32::MAX` guard cannot wrap (`ULT`).
4. `chunk_length + TAG_LEN` fits in `u32` for every `0 <= chunk_length <= 65536`.
5. The v1 and v2 chunk-AAD domains are distinct.
6. `domain_v{1,2} || BE32(counter) || final_byte` is injective in
   `(version, counter, final)`.
7. The v1 and v2 HKDF info labels are distinct.

## Scope and assumptions

- These are **model-level** proofs about arithmetic, byte layout and literal domain
  constants; they do not prove the Rust implementation, compiler lowering, cryptographic
  primitives, KEM/KDF/AEAD security or signature unforgeability.
- The models assume the constants and concatenation order in `src/container.rs` match
  the script; the deterministic KAT and roundtrip tests are the regression bridge.
- The proofs do not cover side-channel leakage, memory zeroization, implementation bugs
  inside dependencies or filesystem/OS behavior.
- No SMT proof can establish "no bug anywhere"; this is a bounded, inspectable proof
  obligation set, not an independent audit.

The `formal` CI job installs the pinned Z3 package and runs the same script. If Z3 is
not installed locally, the script prints a clear error and exits 2.
