#!/usr/bin/env python3
"""Reproducible passphrase-based pqfe 1.7.x CLI benchmark.

pqfe is PostQuantum.FileEncryption's CLI. This helper measures its passphrase-based
container path with Argon2id and the same 64/128/1024 MiB sizes used for Sable.
It is an end-to-end timing helper, not a like-for-like benchmark: pqfe here is
passphrase-based and does not create a public-key recipient envelope.

Example:
    python scripts/bench_pqfe.py --pqfe target/dotnet-tools/pqfe.exe --sizes 64,128,1024 --runs 3
"""

from __future__ import annotations

import argparse
import hashlib
import os
import pathlib
import statistics
import subprocess
import sys
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]


class BenchError(RuntimeError):
    pass


def file_sha256(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def run(cmd: list[str], env: dict[str, str], label: str) -> None:
    result = subprocess.run(cmd, env=env, capture_output=True)
    if result.returncode != 0:
        text = result.stderr.decode("utf-8", "replace").strip()
        raise BenchError(f"{label} failed (exit {result.returncode}): {text}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pqfe", required=True, help="path to pqfe.exe or pqfe")
    parser.add_argument("--sizes", default="64,128,1024", help="comma-separated MiB sizes")
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--work-dir", default=str(ROOT / "target" / "bench-pqfe"))
    parser.add_argument("--keep", action="store_true")
    args = parser.parse_args()

    pqfe = pathlib.Path(args.pqfe).resolve()
    if not pqfe.is_file():
        raise BenchError(f"pqfe not found: {pqfe}")
    try:
        sizes = [int(part) for part in args.sizes.split(",") if part.strip()]
    except ValueError as error:
        raise BenchError("--sizes must be comma-separated integers") from error
    if not sizes or any(size <= 0 for size in sizes) or args.runs < 1:
        raise BenchError("sizes and runs must be positive")

    work = pathlib.Path(args.work_dir).resolve()
    work.mkdir(parents=True, exist_ok=True)
    temporary = None
    if not args.keep:
        temporary = tempfile.TemporaryDirectory(prefix="run-", dir=work)
        run_dir = pathlib.Path(temporary.name)
    else:
        run_dir = pathlib.Path(tempfile.mkdtemp(prefix="run-", dir=work))

    env = os.environ.copy()
    env["TEMP"] = env["TMP"] = env["TMPDIR"] = str(run_dir)
    env["PQFE_PASS"] = "pqfe-benchmark-only-passphrase"
    try:
        version = subprocess.run([str(pqfe), "--version"], env=env, capture_output=True, text=True, check=True).stdout.strip()
        print(f"tool: {version}")
        print(f"runs: {args.runs}; median; input and keys under {run_dir}")
        print()
        print("| Input | pqfe encrypt | pqfe decrypt |")
        print("|---:|---:|---:|")
        for mib in sizes:
            plain = run_dir / f"plain-{mib}.bin"
            remaining = mib * (1 << 20)
            rng = __import__("random").Random(0x5AB1E)
            with plain.open("wb") as handle:
                while remaining:
                    n = min(remaining, 1 << 20)
                    handle.write(rng.randbytes(n))
                    remaining -= n
            plain_hash = file_sha256(plain)
            enc_times: list[float] = []
            dec_times: list[float] = []
            for _ in range(args.runs):
                enc = run_dir / "pqfe.out"
                dec = run_dir / "pqfe.dec"
                for path in (enc, dec):
                    path.unlink(missing_ok=True)
                start = time.perf_counter()
                run([str(pqfe), "encrypt", str(plain), str(enc), "--argon2id", "--passphrase-env", "PQFE_PASS"], env, "pqfe encrypt")
                enc_times.append(time.perf_counter() - start)
                start = time.perf_counter()
                run([str(pqfe), "decrypt", str(enc), str(dec), "--passphrase-env", "PQFE_PASS"], env, "pqfe decrypt")
                dec_times.append(time.perf_counter() - start)
                if file_sha256(dec) != plain_hash:
                    raise BenchError("pqfe round-trip plaintext mismatch")
            enc_med = statistics.median(enc_times)
            dec_med = statistics.median(dec_times)
            print(f"| {mib} MiB | {enc_med:.3f} s — {mib / enc_med:.1f} MiB/s | {dec_med:.3f} s — {mib / dec_med:.1f} MiB/s |")
        print()
        print("pqfe here uses a passphrase container with Argon2id; it is not a public-key envelope.")
        return 0
    finally:
        if temporary is not None:
            temporary.cleanup()


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except BenchError as error:
        print(f"bench_pqfe: {error}", file=sys.stderr)
        raise SystemExit(1)
