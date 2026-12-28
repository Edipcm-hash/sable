# Performance measurements — v1.5–v2.2.0

> [Türkçe](BENCHMARK.md) | **English**

**Date:** 28 December 2026 · **Release:** v1.5 baseline, v1.6 update, v1.8 re-measurement, v2.1 SSH/hybrid probe, v2.2.0 parallel-streaming observation

Sections 2–4 record the v1.6.0 measurements for history. v1.8 migrates the crypto
dependencies and improves throughput; the v1.8 numbers are in §1a, measured with the
v1.8.0 released binary.

`§1b` adds a v2.1.0 probe of hybrid vs classical SSH recipients and signing overhead;
`§1c` adds a fresh v2.1.0 vs age 1.4.0 comparison using the cached age binary.
`§1d` records the v2.2.0 observation quoted by later release notes.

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

## 1a. v1.8 dependency-migration re-measurement

Sable 1.8.0 (`d6fe3df82961e35c77a09f84eb1e50487c9111041391948f3dae3027b26268ef`,
1,605,632 B) was re-measured against age 1.4.0 on the same Windows 11 Pro machine
(x86_64 GNU, Intel Core Ultra 7 265F, Rust 1.100.0). 64 MiB and 128 MiB were processed
in 3 runs each (medians); 1 GiB in 3 runs. Sable used default `keygen` Argon2id
settings (19 MiB, t=2) and `decrypt` includes identity unlock; age used an unprotected
identity. Times include file I/O and process startup. This is an end-to-end comparison,
not a like-for-like primitive benchmark.

| Input | Sable encrypt | Sable decrypt | age encrypt | age decrypt | Sable % of age (enc/dec) |
|---:|---:|---:|---:|---:|---:|
| 64 MiB | 0.070 s — 908.1 MiB/s | 0.085 s — 752.3 MiB/s | 0.055 s — 1169.4 MiB/s | 0.054 s — 1195.5 MiB/s | 77.7% / 62.9% |
| 128 MiB | 0.131 s — 978.0 MiB/s | 0.148 s — 867.1 MiB/s | 0.101 s — 1263.1 MiB/s | 0.097 s — 1313.1 MiB/s | 77.4% / 66.0% |
| 1024 MiB | 1.033 s — 991.3 MiB/s | 1.007 s — 1017.0 MiB/s | 0.774 s — 1323.8 MiB/s | 0.750 s — 1365.9 MiB/s | 74.9% / 74.5% |

v1.8 improves Sable encrypt throughput from roughly 42–47% of age (v1.6 rows below)
to **77.7% / 77.4% / 74.9%** at 64 / 128 / 1024 MiB, and decrypt to **62.9% / 66.0% /
74.5%** of age. The 1 GiB "at least 80% of age 1.4" target is still **not met**.

A separate one-run 10 GiB cached/sparse check with v1.8 measured Sable at
**7.365 s — 1,390.4 MiB/s encrypt** and **6.580 s — 1,556.3 MiB/s decrypt**; age 1.4.0
measured 7.236 s — 1,415.2 MiB/s and 7.635 s — 1,341.2 MiB/s. This is one run on
cached/sparse input, not a representative random-file or low-memory measurement. The
v1.6 rows below are retained for history.

## 1b. v2.1.0: hybrid vs SSH classical, unsigned vs signed

Measured with Sable 2.1.0 (`f505ad5057fc8805a4e03fa25eb27ea39a8d9ee72bb394e49c666c094f0edaf0`,
1,922,560 B) on the same Windows 11 Pro machine (x86_64 GNU, Intel Core Ultra 7 265F,
Rust 1.100.0). One warm-up per mode, then **3 measured runs**, medians shown. Random
64/128 MiB inputs; times include process startup and file I/O. Hybrid modes use a Sable
identity with default Argon2id protection (decrypt includes unlock); SSH modes decrypt
with an unencrypted throwaway Ed25519 key. Signed modes additionally unlock the signer
identity and add Ed25519 + ML-DSA-65. This is an end-to-end CLI probe, not a primitive
benchmark; the `-R` path is explicitly classical-only (no ML-KEM) and its numbers do not
represent post-quantum protection.

```powershell
python scripts/bench_v21.py --sable target/repro-a/release/sable.exe --sizes 64,128 --runs 3
```

| Input | Mode | Encrypt (median) | Decrypt (median) |
|---:|---|---:|---:|
| 64 MiB | hybrid unsigned | 0.080 s — 804.2 MiB/s | 0.109 s — 587.2 MiB/s |
| 64 MiB | hybrid signed | 0.157 s — 408.3 MiB/s | 0.144 s — 444.3 MiB/s |
| 64 MiB | SSH classical unsigned | 0.070 s — 917.0 MiB/s | 0.067 s — 960.8 MiB/s |
| 64 MiB | SSH classical signed | 0.145 s — 441.5 MiB/s | 0.128 s — 500.7 MiB/s |
| 128 MiB | hybrid unsigned | 0.133 s — 960.7 MiB/s | 0.144 s — 891.3 MiB/s |
| 128 MiB | hybrid signed | 0.278 s — 459.8 MiB/s | 0.266 s — 480.5 MiB/s |
| 128 MiB | SSH classical unsigned | 0.133 s — 961.6 MiB/s | 0.122 s — 1,049.6 MiB/s |
| 128 MiB | SSH classical signed | 0.263 s — 487.7 MiB/s | 0.243 s — 525.8 MiB/s |

Observations from this one machine/session: hybrid and SSH unsigned throughput is in the
same range (the SSH decrypt path used an unencrypted test key and therefore skips the
Argon2id unlock); adding a sender signature dominated cost in these runs (about
0.07–0.15 s per operation including signer unlock and Ed25519 + ML-DSA-65), roughly
halving effective throughput at these sizes. Treat these as indicative engineering
numbers, not a regression, security or side-channel claim, and not a substitute for the
independent audit that does not exist.

## 1c. v2.1.0 vs age 1.4.0 re-measurement

Same method as §1a: Sable 2.1.0 (`f505ad50…`, 1,922,560 B) with default Argon2id
identity protection (decrypt includes unlock) against age 1.4.0 with an unprotected
identity; random 64/128/1024 MiB inputs, 3 runs each, medians; process startup and file
I/O included. One machine/session, not a like-for-like primitive benchmark.

| Input | Sable encrypt | Sable decrypt | age encrypt | age decrypt | Sable % of age (enc/dec) |
|---:|---:|---:|---:|---:|---:|
| 64 MiB | 0.069 s — 933.6 MiB/s | 0.083 s — 766.8 MiB/s | 0.054 s — 1,188.7 MiB/s | 0.051 s — 1,251.4 MiB/s | 78.5% / 61.3% |
| 128 MiB | 0.130 s — 985.1 MiB/s | 0.140 s — 914.6 MiB/s | 0.095 s — 1,345.5 MiB/s | 0.093 s — 1,371.2 MiB/s | 73.2% / 66.7% |
| 1024 MiB | 0.974 s — 1,051.5 MiB/s | 0.998 s — 1,026.4 MiB/s | 0.733 s — 1,397.6 MiB/s | 0.772 s — 1,326.3 MiB/s | 75.2% / 77.4% |

Against v1.8 (§1a), v2.1 throughput is in the same range within run-to-run noise
(encrypt 78.5% / 73.2% / 75.2% of age; decrypt 61.3% / 66.7% / 77.4%). The earlier
"at least 80% of age 1.4 at 1 GiB" target is still **not met** for encryption and the
smaller sizes. SSH `-R` (classical-only) and hybrid SSH/hybrid probe numbers are in
§1b; these age rows cover the normal hybrid Sable recipient path only.

## 1d. v2.2.0 parallel streaming — one-machine observation

The [v2.2.0 release notes](../release-notes/RELEASE_NOTES_v2.2.0.en.md) record best
observed results at 64/128/1024 MiB: encrypt 900.8 / 941.9 / 1,003.4 MiB/s
(≈82 / 80.5 / 79.9% of age) and decrypt 572.7 / 705.2 / 846.0 MiB/s
(≈52 / 58 / 63% of age). These are noisy single-machine observations; no multi-run
raw table was retained, and the 80% target was not reliably met.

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

### pqfe 1.7.1 passphrase container (27 Dec 2026)

`pqfe` (PostQuantum.FileEncryption.Tool 1.7.1, .NET 10; `pqfe sample using
PostQuantum.FileEncryption 1.7.1.0`) was measured with `scripts/bench_pqfe.py` on the
same machine using its passphrase-based container path with `--argon2id`. 64/128/1024
MiB were run 3 times each (medians); 10 GiB once.

| Input | pqfe encrypt | pqfe decrypt |
|---:|---:|---:|
| 64 MiB | 0.201 s — 318.2 MiB/s | 0.209 s — 305.5 MiB/s |
| 128 MiB | 0.287 s — 446.5 MiB/s | 0.289 s — 443.6 MiB/s |
| 1024 MiB | 1.327 s — 772.0 MiB/s | 1.374 s — 745.2 MiB/s |
| 10240 MiB (one run) | 9.432 s — 1,085.7 MiB/s | 9.236 s — 1,108.7 MiB/s |

This pqfe path is **passphrase-based and does not create a public-key recipient
envelope**; it is not a like-for-like comparison with Sable's recipient encryption.
It closes the tool-coverage gap only. pqfe's optional signing/hybrid APIs were not
benchmarked. The 10 GiB row is one cached/sparse-adjacent run, not a guarantee.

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

The Sable decrypt peak is consistent with the Argon2id identity cost. The peak
working-set figures are not physical-memory or RSS guarantees.

### Bounded-memory and cold-cache runs (27 Dec 2026)

These are operational checks, not physical-memory, RSS or side-channel guarantees.

Windows (local, 256 MiB random file, **32 MiB Job Object `ProcessMemoryLimit`**):
encrypt **0.263 s — 972.1 MiB/s**, peak working set **6.8 MiB**; decrypt
**0.279 s — 919.0 MiB/s**, peak **24.7 MiB**; round-trip SHA-256 matched. With an
8 MiB limit, encrypt passed but decrypt failed with
`memory allocation of 19922944 bytes failed`, confirming the limit is enforced; the
32 MiB run leaves headroom for the 19 MiB Argon2id identity cost. Run:
`python scripts/bench_memory.py --sable target/repro-a/release/sable.exe --size-mib 256 --limit-mib 32`.

Linux (GitHub Actions `ubuntu-latest`, run
[`52090367120`](https://github.com/Edipcm-hash/sable/actions/runs/52090367120);
512 MiB random file, **RLIMIT_AS 96 MiB**): warm **342.0 MiB/s encrypt**,
**352.0 MiB/s decrypt**, peaks **3.6 / 22.2 MiB**; with a cold-cache request
(`posix_fadvise(DONTNEED)` before each measured operation) **256.4 / 197.2 MiB/s**,
same peaks; round-trip match. These Linux and Windows figures are not directly
comparable. The cold-cache request is best-effort; the physical cache state is not
guaranteed. Windows cannot drop the system file cache from this script.

## 3. What is still not measured

- jfcrypt was not timed: its current source uses Unix fd APIs and did not compile
  for Windows in this environment. pqfe 1.7.1 was measured separately as a
  passphrase container (see above); its recipient/hybrid API was not benchmarked.
- CPU profile, contention, thermal effects and a Windows cold-cache run were not
  measured. The 10 GiB result is a single run, and the 10 GiB cold-cache case was not
  run.
- Signature, KEM and Argon2id costs were not isolated. Sable's `--sign` path,
  Ed25519/ML-DSA-65 verification and Windows DACL checks were not timed here.
- The 10 GiB test used a sparse zero file; random-data throughput and cold-cache
  behaviour may differ.
- None of this is a side-channel or constant-time proof.

## 4. Acceptance criteria for the next measurement

1. At least 3 repetitions; median, min/max; CPU, compiler and commands recorded.
   (Done for the 64/128 MiB and 1 GiB runs above; not for 10 GiB.)
2. Same-machine 1 GiB and 10 GiB measurements with all tools; versions and
   parameters recorded. (1 GiB: Sable/age/fcrypt/pqcrypt, 3 runs; 10 GiB: those four,
   one run; pqfe 1.7.1 passphrase container added separately.)
3. End-to-end CLI: keygen, encrypt, decrypt, verify; peak working set and time.
   (OS-reported peak working set at 1 and 10 GiB; bounded runs at 32 MiB Win32 Job
   Object and 96 MiB Linux RLIMIT_AS.)
4. Logged low-memory scenario and cold-cache run; no errors. (Done: Windows
   low-memory; Linux warm and best-effort cold-cache; Windows cold-cache not run.)
5. Results archived under `docs/BENCHMARK` per release; a regression threshold
   added to CI.

Sources: [`examples/transform_bench.rs`](../examples/transform_bench.rs),
[ROADMAP_NEXT](ROADMAP_NEXT.en.md),
[age 1.4.0](https://github.com/FiloSottile/age/releases/tag/v1.4.0),
[fcrypt 0.3.8](https://github.com/ThoisoiThree/fcrypt/releases/tag/v0.3.8),
[pqcrypt 0.2.0](https://github.com/ewright3/pqcrypt/releases/tag/v0.2.0),
[pqfe 1.7.1](https://www.nuget.org/packages/PostQuantum.FileEncryption.Tool),
[v1.5 release notes](../release-notes/RELEASE_NOTES_v1.5.en.md),
[v1.6 release notes](../release-notes/RELEASE_NOTES_v1.6.en.md),
[v1.7 release notes](../release-notes/RELEASE_NOTES_v1.7.en.md).
