# Performance measurement — v1.5–v1.6

> [Türkçe](BENCHMARK.md) | **English**

**Date:** 27 December 2026 · **Release:** v1.5 baseline, v1.6 update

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

## Comparison with age 1.4 (27 December 2026)

The first comparative run used the same Windows x86_64 machine, Sable 1.6.0
(`01d2f170…`) and age 1.4.0. Random 64 MiB and 128 MiB files were encrypted and
decrypted 3 times; the table shows medians. Sable used default `keygen` Argon2id
settings (19 MiB, t=2), and its `decrypt` time includes identity unlock. age used a
default `age1pq1` recipient with an unprotected identity file. Both tools' times
include file I/O and process startup.

| Input | Tool | Encrypt | Decrypt |
|---:|---|---:|---:|
| 64 MiB | Sable | 0.124 s — 515.9 MiB/s | 0.137 s — 468.6 MiB/s |
| 64 MiB | age 1.4.0 | 0.058 s — 1,094.9 MiB/s | 0.053 s — 1,205.8 MiB/s |
| 128 MiB | Sable | 0.240 s — 533.3 MiB/s | 0.248 s — 517.1 MiB/s |
| 128 MiB | age 1.4.0 | 0.100 s — 1,277.4 MiB/s | 0.097 s — 1,324.5 MiB/s |

In this run Sable reached roughly **42–47% of age's encrypt speed** and **39% of its
decrypt speed**. The roadmap target of 80% was not met. Part of the gap is Sable's
Argon2id identity-unlock cost and process startup; part may be the AES-GCM path
being slower than age's ChaCha20-Poly1305. To separate those, signature, KEM and
Argon2id costs need their own measurements.

This is a performance gap, not a closed item.

## Acceptance criteria for the next measurement

1. At least 3 repetitions; median, min/max; CPU, compiler and commands recorded.
2. Same-machine 64 MiB and 1 GiB measurements with the other tools; versions and
   parameters recorded.
3. End-to-end CLI: keygen, encrypt, decrypt, verify; peak RSS and time.
4. 10 GiB streaming and low-memory scenario; no errors.
5. Results archived under `docs/BENCHMARK` per release; a regression threshold added
   to CI.

Sources: [`examples/transform_bench.rs`](../examples/transform_bench.rs),
[ROADMAP_NEXT](ROADMAP_NEXT.en.md), [v1.5 release notes](../release-notes/RELEASE_NOTES_v1.5.en.md),
[v1.6 release notes](../release-notes/RELEASE_NOTES_v1.6.en.md).
