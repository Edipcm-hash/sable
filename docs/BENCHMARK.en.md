# Performance measurements — v1.5–v1.6

> [Türkçe](BENCHMARK.md) | **English**

**Date:** 27 December 2026 · **Release:** v1.5 baseline, v1.6 update

The measurements below were taken with Sable 1.6.0. v1.7 changes no wire format or
payload code; its binary reports 1.7.0 but is not a new payload benchmark run.

Measurements from one development machine. They are not a guarantee and not a
same-feature comparison between tools. Environment for the CLI runs below:
Windows 11 Pro (build 26200), x86_64 GNU, Intel Core Ultra 7 265F (20 logical
CPUs), Rust 1.100.0. The machine was otherwise idle.

## 1. In-memory transform probe (v1.5 baseline)

`examples/transform_bench.rs` is an in-memory AES-256-GCM transform probe. It
excludes file I/O, KEM, signatures and CLI overhead.

```powershell
cargo run --release --offline --example transform_bench
```

| Input | Encrypt | Decrypt | Ciphertext |
|---:|---:|---:|---:|
| 4 MiB | 876.9 MiB/s | 873.2 MiB/s | 4,196,883 B |
| 32 MiB | 895.0 MiB/s | 886.4 MiB/s | 33,566,419 B |

One run. CPU frequency, background load and build environment affect the result.

## 2. End-to-end CLI comparison

Sable 1.6.0 (`01d2f1709fd86a25640de791e8fd0b812d29397d05ae484877b45ef0a09142c3`)
was compared with age 1.4.0, fcrypt 0.3.8 and pqcrypt 0.2.0. Random files of
64 MiB and 128 MiB were processed in 3 runs each; the table shows medians. Sable
used default `keygen` Argon2id settings (19 MiB, t=2) and its `decrypt` time
includes identity unlock. age used a default `age1pq1` recipient with an
unprotected identity file. fcrypt used its default recipient mode and automatic
threads; its secret-key passphrase was supplied on stdin. pqcrypt used its
hybrid recipient with the passphrase read from a file. Times include file I/O
and process startup. The tools differ in KEM profile, AEAD choice, threading
and key-at-rest protection, so this is an end-to-end timing comparison, not a
like-for-like primitive benchmark.

| Input | Tool | Encrypt | Decrypt |
|---:|---|---:|---:|
| 64 MiB | Sable 1.6.0 | 0.124 s — 515.9 MiB/s | 0.137 s — 468.6 MiB/s |
| 64 MiB | age 1.4.0 | 0.058 s — 1,094.9 MiB/s | 0.053 s — 1,205.8 MiB/s |
| 64 MiB | fcrypt 0.3.8 | 0.124 s — 517.7 MiB/s | 0.159 s — 402.3 MiB/s |
| 64 MiB | pqcrypt 0.2.0 | 0.055 s — 1,170.9 MiB/s | 0.105 s — 610.4 MiB/s |
| 128 MiB | Sable 1.6.0 | 0.240 s — 533.3 MiB/s | 0.248 s — 517.1 MiB/s |
| 128 MiB | age 1.4.0 | 0.100 s — 1,277.4 MiB/s | 0.097 s — 1,324.5 MiB/s |
| 128 MiB | fcrypt 0.3.8 | 0.195 s — 656.5 MiB/s | 0.239 s — 536.2 MiB/s |
| 1 GiB | Sable 1.6.0 | 1.877 s — 545.6 MiB/s | 1.850 s — 553.6 MiB/s |
| 1 GiB | age 1.4.0 | 0.765 s — 1,338.1 MiB/s | 0.740 s — 1,383.5 MiB/s |
| 1 GiB | fcrypt 0.3.8 | 1.067 s — 959.6 MiB/s | 1.232 s — 831.3 MiB/s |
| 1 GiB | pqcrypt 0.2.0 | 0.716 s — 1,431.0 MiB/s | 0.847 s — 1,208.8 MiB/s |

Sable reached roughly **42–47% of age's encrypt speed** at 64–128 MiB and
**40.8%** at 1 GiB; its decrypt speed was **39%** of age's at 64–128 MiB and
**40.0%** at 1 GiB. The ROADMAP target of "at least 80% of age 1.4 throughput
for 1 GiB" was **not met**. At 64 MiB Sable matched fcrypt's encrypt throughput
and was faster on decrypt; it was slower than age and pqcrypt on encrypt. At
1 GiB Sable was the slowest of the four on both operations; pqcrypt reached
1,431.0 MiB/s encrypt and fcrypt 959.6 MiB/s.

Part of the gap is Sable's Argon2id identity-unlock cost, part may be AES-GCM
versus age's ChaCha20-Poly1305, and fcrypt had automatic threading. These shares
have not been isolated. The gap is a performance debt, not a closed item.

The Sable/age rows can be rerun with `python scripts/bench_age.py --sable <path>
--age <path> --sizes 64,128,1024 --runs 3`; the script creates disposable keys,
random files and verifies the round-trip. The fcrypt and pqcrypt rows were measured
manually with their own CLIs and are not covered by that script.

### 10 GiB streaming scale test (all four tools)

One run per tool on the same 10 GiB sparse zero-filled file:

| Tool | Encrypt | Decrypt |
|---|---:|---:|
| Sable 1.6.0 | 15.445 s — 663.0 MiB/s | 14.968 s — 684.1 MiB/s |
| age 1.4.0 | 7.961 s — 1,286.3 MiB/s | 7.412 s — 1,381.6 MiB/s |
| fcrypt 0.3.8 | 7.126 s — 1,437.0 MiB/s | 9.310 s — 1,099.9 MiB/s |
| pqcrypt 0.2.0 | 7.621 s — 1,343.7 MiB/s | 7.862 s — 1,302.5 MiB/s |

Size and first/last 4 KiB matched for each round-trip. Sable's output was
10,740,860,115 bytes. This is one run each on cached/sparse input, not a
representative random-file or low-memory measurement.

### Peak working set at 1 GiB and 10 GiB

Windows `GetProcessMemoryInfo` / `PeakWorkingSetSize` was read while each process
ran (polled every 2 ms; the peak is maintained by the OS). The table is the
OS-reported peak working set, not a memory-limit test.

| Operation | 1 GiB | 10 GiB |
|---|---:|---:|
| Sable encrypt | 7.1 MiB | 7.1 MiB |
| Sable decrypt (includes Argon2id identity unlock) | 24.8 MiB | 24.8 MiB |
| age encrypt | 8.7 MiB | 8.7 MiB |
| age decrypt | 8.7 MiB | 8.7 MiB |

The Sable decrypt peak is consistent with the Argon2id identity cost. No enforced
memory limit, low-memory run or 10 GiB cold-cache run was made; these are not
physical-memory or RSS guarantees.

## 3. What is still not measured

- jfcrypt and pqfe were not timed. jfcrypt's current source uses Unix fd APIs and
  did not compile for Windows in this environment; pqfe was not evaluated.
- Low-memory behaviour, CPU profile, contention, thermal effects and cold-cache
  behaviour were not measured. The 10 GiB result is a single run.
- Signature, KEM and Argon2id costs were not isolated. Sable's `--sign` path,
  Ed25519/ML-DSA-65 verification and Windows DACL checks were not timed here.
- The 10 GiB test used a sparse zero file; random-data throughput and cold-cache
  behaviour may differ.
- None of this is a side-channel or constant-time proof.

## 4. Acceptance criteria for the next measurement

1. At least 3 repetitions; median, min/max; CPU, compiler and commands recorded.
   (Done for the 64/128 MiB and 1 GiB runs above; not for 10 GiB.)
2. Same-machine 1 GiB and 10 GiB measurements with all tools; versions and
   parameters recorded. (1 GiB: all four, 3 runs; 10 GiB: all four, one run.)
3. End-to-end CLI: keygen, encrypt, decrypt, verify; peak working set and time.
   (OS-reported peak working set measured at 1 and 10 GiB; no enforced memory limit.)
4. Logged low-memory scenario and cold-cache run; no errors.
5. Results archived under `docs/BENCHMARK` per release; a regression threshold
   added to CI.

Sources: [`examples/transform_bench.rs`](../examples/transform_bench.rs),
[ROADMAP_NEXT](ROADMAP_NEXT.en.md),
[age 1.4.0](https://github.com/FiloSottile/age/releases/tag/v1.4.0),
[fcrypt 0.3.8](https://github.com/ThoisoiThree/fcrypt/releases/tag/v0.3.8),
[pqcrypt 0.2.0](https://github.com/ewright3/pqcrypt/releases/tag/v0.2.0),
[v1.5 release notes](../release-notes/RELEASE_NOTES_v1.5.en.md),
[v1.6 release notes](../release-notes/RELEASE_NOTES_v1.6.en.md),
[v1.7 release notes](../release-notes/RELEASE_NOTES_v1.7.en.md).
