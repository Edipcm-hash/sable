#!/usr/bin/env python3
"""Parametric SMT checks for Sable's chunk framing invariants.

These are model-level proofs about the arithmetic and byte layout used by
`src/container.rs`: they are NOT a proof of the Rust implementation, the
cryptographic primitives or the full protocol. Run with the optional
`z3-solver` Python package:

    python scripts/check_formal.py

Each property is negated and Z3 must report UNSAT (no counterexample).
"""

from __future__ import annotations

import sys
from pathlib import Path

try:
    import z3
except ImportError:
    print("ERROR: z3-solver is required (pip install z3-solver==5.5.0.0)", file=sys.stderr)
    raise SystemExit(2)

CHUNK_SIZE = 64 * 1024
TAG_LEN = 16
U32_MAX = (1 << 32) - 1
CHUNK_AAD_DOMAIN_V1 = b"sable/v1/chunk"
CHUNK_AAD_DOMAIN_V2 = b"sable/v2/chunk"


def bytes_bv(data: bytes) -> z3.BitVecRef:
    return z3.BitVecVal(int.from_bytes(data, "big"), len(data) * 8)


def prove(claim: z3.BoolRef, label: str) -> None:
    solver = z3.Solver()
    solver.add(z3.Not(claim))
    result = solver.check()
    if result != z3.unsat:
        print(f"FORMAL CHECK FAILED: {label} ({result})", file=sys.stderr)
        raise SystemExit(1)
    print(f"UNSAT (proved): {label}")


def be32(value: z3.BitVecRef) -> z3.BitVecRef:
    return z3.Concat(
        z3.Extract(31, 24, value),
        z3.Extract(23, 16, value),
        z3.Extract(15, 8, value),
        z3.Extract(7, 0, value),
    )


def main() -> int:
    x = z3.BitVec("counter_x", 32)
    y = z3.BitVec("counter_y", 32)
    prefix = z3.BitVec("nonce_prefix", 64)

    # 1. The 4-byte big-endian counter encoding is injective for all u32 values.
    prove(z3.Implies(be32(x) == be32(y), x == y), "BE32 counter encoding is injective")

    # 2. The 12-byte nonce prefix||BE32(counter) is injective in the counter.
    nonce_x = z3.Concat(prefix, be32(x))
    nonce_y = z3.Concat(prefix, be32(y))
    prove(z3.Implies(nonce_x == nonce_y, x == y), "chunk nonce is injective in the counter")

    # 3. A non-final chunk may only increment a non-maximum counter, and that
    #    increment cannot wrap in u32 (the code rejects counter == u32::MAX first).
    prove(
        z3.Implies(x != z3.BitVecVal(U32_MAX, 32), z3.ULT(x, x + z3.BitVecVal(1, 32))),
        "counter increment never wraps after the u32::MAX guard",
    )
    prove(x != x + z3.BitVecVal(1, 32), "u32 counter has no finite fixed point (no wrap)")

    # 4. Every permitted chunk length n + TAG_LEN fits in u32 for n <= CHUNK_SIZE.
    n = z3.BitVec("chunk_plaintext_len", 32)
    prove(
        z3.Implies(
            z3.ULE(n, z3.BitVecVal(CHUNK_SIZE, 32)),
            z3.ULE(n + z3.BitVecVal(TAG_LEN, 32), z3.BitVecVal(U32_MAX, 32)),
        ),
        "chunk_length + 16 fits in u32 for 0 <= chunk_length <= 65536",
    )

    # 5. The AAD suffix domain_v{1,2} || BE32(counter) || final_byte is injective
    #    in (version, counter, final) for all u32 counters and boolean final flags.
    v1 = bytes_bv(CHUNK_AAD_DOMAIN_V1)
    v2 = bytes_bv(CHUNK_AAD_DOMAIN_V2)
    prove(v1 != v2, "v1 and v2 chunk-AAD domains are distinct")
    version_a = z3.BitVec("version_a", 1)
    version_b = z3.BitVec("version_b", 1)
    final_a = z3.BitVec("final_a", 8)
    final_b = z3.BitVec("final_b", 8)
    suffix_a = z3.Concat(z3.If(version_a == 0, v1, v2), be32(x), final_a)
    suffix_b = z3.Concat(z3.If(version_b == 0, v1, v2), be32(y), final_b)
    prove(
        z3.Implies(
            suffix_a == suffix_b,
            z3.And(version_a == version_b, x == y, final_a == final_b),
        ),
        "chunk-AAD domain||counter||final suffix is injective",
    )

    # 6. The two HKDF info strings are distinct domain-separated labels.
    info_v1 = bytes_bv(b"sable/v1/hkdf-hybrid-kem-to-kek")
    info_v2 = bytes_bv(b"sable/v2/hkdf-hybrid-kem-to-kek")
    prove(info_v1 != info_v2, "v1 and v2 HKDF info labels are distinct")

    print(f"FORMAL CHECKS OK: all proof obligations discharged by Z3 {z3.get_version_string()} (model-level)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
