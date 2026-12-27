# Indicative performance measurement — v1.5

> [Türkçe](BENCHMARK.md) | **English**

**Date:** 27 December 2026 · **Version:** v1.5 (Cyborg) · **Status:** one development
machine, one run; **not a guarantee or a competitor comparison**.

## 1. What was measured

`examples/transform_bench.rs` (in-memory transform probe; **no** file I/O, KEM,
signature or string/CLI overhead):

```powershell
cargo run --release --offline --example transform_bench
```

Output on this development machine:

| Input | Encrypt | Decrypt | Ciphertext |
|---:|---:|---:|---:|
| 4 MiB | 876.9 MiB/s | 873.2 MiB/s | 4,196,883 B |
| 32 MiB | 895.0 MiB/s | 886.4 MiB/s | 33,566,419 B |

Platform: Windows x86_64 GNU, Rust release profile; single run. The numbers come from
the `transform_bench` output; CPU frequency, background load and build environment
affect them.

## 2. What it does not prove

- **Not end-to-end performance:** Argon2id identity unlock, X25519 + ML-KEM-768 KEM,
  Ed25519 + ML-DSA-65 sign/verify, file I/O and Windows DACL checks are excluded.
- **Not a competitor comparison.** age 1.4, jfcrypt, fcrypt, pqfe and pqcrypt were not
  run in this measurement; a claim like "faster than age" needs a same-machine,
  same-input comparison with documented commands and versions.
- **Not a statistical result.** One run; median/spread, 1 GiB/10 GiB and low-memory
  scenarios have not been measured yet.
- Not a side-channel/constant-time proof.

## 3. Relation to the roadmap target

The ROADMAP_NEXT target is "at least 80% of age 1.4 throughput for 1 GiB". This
document **does not verify** that target; it only supplies a measurable baseline in
v1.5. A comparative benchmark with competitor versions/commands is a separate
measurement task and is not complete in this horizon.

## 4. Acceptance criteria for the next measurement

1. At least 3 repetitions, median and min/max; CPU/compiler/command recorded.
2. Same-machine 64 MiB and 1 GiB measurements with competitor tools (versions and
   parameters documented).
3. End-to-end CLI: keygen, encrypt, decrypt, verify; peak RSS and time.
4. 10 GiB streaming + low-memory scenario; zero errors.
5. Results archived under `docs/BENCHMARK` per release; regression threshold added to CI.

## 5. Sources

- [`examples/transform_bench.rs`](../examples/transform_bench.rs)
- [ROADMAP_NEXT.en.md](ROADMAP_NEXT.en.md) / [Türkçe](ROADMAP_NEXT.md)
- [v1.5 release notes](../release-notes/RELEASE_NOTES_v1.5.en.md)
