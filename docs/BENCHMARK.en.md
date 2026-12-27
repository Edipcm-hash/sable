# Performance measurement — v1.5

> [Türkçe](BENCHMARK.md) | **English**

**Date:** 27 December 2026 · **Release:** v1.5 (Cyborg)

One measurement on one development machine. Not a guarantee, and not a competitor
comparison.

## What was measured

`examples/transform_bench.rs` is an in-memory transform probe. It excludes file I/O,
KEM, signatures and CLI overhead.

```powershell
cargo run --release --offline --example transform_bench
```

Output on this machine:

| Input | Encrypt | Decrypt | Ciphertext |
|---:|---:|---:|---:|
| 4 MiB | 876.9 MiB/s | 873.2 MiB/s | 4,196,883 B |
| 32 MiB | 895.0 MiB/s | 886.4 MiB/s | 33,566,419 B |

Platform: Windows x86_64 GNU, Rust release profile. Single run. CPU frequency,
background load and build environment affect the result.

## What it leaves out

- Argon2id identity unlock, X25519 + ML-KEM-768 KEM, Ed25519 + ML-DSA-65 sign/verify,
  file I/O and Windows DACL checks are not included.
- age 1.4, jfcrypt, fcrypt, pqfe and pqcrypt were not run. A claim like "faster than
  age" needs a same-machine, same-input comparison with documented versions and
  commands.
- One run only. Median/spread, 1 GiB and 10 GiB, and low-memory scenarios are not
  measured.
- Not a side-channel or constant-time proof.

The ROADMAP target of "at least 80% of age 1.4 throughput for 1 GiB" is not verified
by this measurement. The numbers above are only a v1.5 baseline.

## Acceptance criteria for the next measurement

1. At least 3 repetitions; median, min/max; CPU, compiler and commands recorded.
2. Same-machine 64 MiB and 1 GiB measurements with the other tools; versions and
   parameters recorded.
3. End-to-end CLI: keygen, encrypt, decrypt, verify; peak RSS and time.
4. 10 GiB streaming and low-memory scenario; no errors.
5. Results archived under `docs/BENCHMARK` per release; a regression threshold added
   to CI.

Sources: [`examples/transform_bench.rs`](../examples/transform_bench.rs),
[ROADMAP_NEXT](ROADMAP_NEXT.en.md), [v1.5 release notes](../release-notes/RELEASE_NOTES_v1.5.en.md).
