#!/usr/bin/env python3
"""Reproducible end-to-end CLI benchmark: Sable vs age 1.4.

The script creates throwaway keys and random files, runs encrypt/decrypt cycles for
each size and prints median times plus MiB/s. It measures the same kind of CLI path
used in docs/BENCHMARK: Sable with default Argon2id identity settings (decrypt
includes unlock), age with an unprotected identity. Sable/age binaries are external;
this script does not run in CI.

Example:
    python scripts/bench_age.py \
        --sable target/repro-a/release/sable.exe \
        --age target/age-bench/bin/age/age.exe \
        --age-keygen target/age-bench/bin/age/age-keygen.exe \
        --sizes 64,128,1024 --runs 3
"""

from __future__ import annotations

import argparse
import getpass
import os
import pathlib
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]


class BenchError(RuntimeError):
    pass


def run(command: list[str], env: dict[str, str], label: str) -> subprocess.CompletedProcess:
    try:
        result = subprocess.run(command, capture_output=True, text=True, env=env)
    except OSError as exc:
        raise BenchError(f"could not run {label}: {exc}") from exc
    if result.returncode != 0:
        detail = (result.stderr or result.stdout).strip()
        raise BenchError(f"{label} failed (exit {result.returncode}): {detail}")
    return result


def private_file(path: pathlib.Path) -> None:
    if os.name != "nt":
        os.chmod(path, 0o600)
        return
    user = getpass.getuser()
    result = subprocess.run(
        ["icacls", str(path), "/inheritance:r", "/grant:r", f"{user}:F"],
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        raise BenchError(f"could not restrict ACL on {path}: {result.stderr.strip()}")


def random_file(path: pathlib.Path, mebibytes: int) -> None:
    with open(path, "wb") as handle:
        remaining = mebibytes * 1024 * 1024
        chunk = os.urandom(1024 * 1024)
        while remaining:
            piece = chunk[: min(len(chunk), remaining)]
            handle.write(piece)
            remaining -= len(piece)


def same_file(left: pathlib.Path, right: pathlib.Path) -> bool:
    if left.stat().st_size != right.stat().st_size:
        return False
    with open(left, "rb") as a, open(right, "rb") as b:
        while True:
            chunk_a = a.read(1024 * 1024)
            if chunk_a != b.read(1024 * 1024):
                return False
            if not chunk_a:
                return True


def median(seconds: list[float], mebibytes: int) -> tuple[float, float]:
    value = statistics.median(seconds)
    return value, mebibytes / value


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--sable", required=True)
    parser.add_argument("--age", required=True)
    parser.add_argument("--age-keygen", help="default: age-keygen next to --age")
    parser.add_argument("--sizes", default="64,128", help="comma-separated MiB sizes (default: 64,128)")
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--work-dir", default=str(ROOT / "target" / "bench-age"))
    parser.add_argument("--keep", action="store_true", help="keep generated keys/files")
    args = parser.parse_args()

    sable = pathlib.Path(args.sable).resolve()
    age = pathlib.Path(args.age).resolve()
    age_keygen = pathlib.Path(args.age_keygen).resolve() if args.age_keygen else age.with_name(
        "age-keygen.exe" if os.name == "nt" else "age-keygen"
    )
    for tool, label in [(sable, "sable"), (age, "age"), (age_keygen, "age-keygen")]:
        if not tool.is_file():
            raise BenchError(f"{label} binary not found: {tool}")
    if args.runs < 1:
        raise BenchError("--runs must be at least 1")
    sizes = [int(value) for value in args.sizes.split(",") if value.strip()]
    if not sizes or any(size <= 0 for size in sizes):
        raise BenchError("--sizes must contain positive MiB values")

    work = pathlib.Path(args.work_dir).resolve()
    work.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env["TEMP"] = env["TMP"] = env["TMPDIR"] = str(work)

    temporary = None
    if not args.keep:
        temporary = tempfile.TemporaryDirectory(prefix="run-", dir=work)
        run_dir = pathlib.Path(temporary.name)
    else:
        run_dir = pathlib.Path(tempfile.mkdtemp(prefix="run-", dir=work))

    try:
        passphrase = run_dir / "pass.txt"
        passphrase.write_text("benchmark-only-passphrase\n", encoding="utf-8")
        private_file(passphrase)
        sable_key = run_dir / "sable.sdrk"
        run([str(sable), "keygen", "--out", str(sable_key), "--passphrase-file", str(passphrase)], env, "sable keygen")
        sable_pub = run_dir / "sable.sdrpub"
        if not sable_pub.is_file():
            raise BenchError(f"expected Sable public key not found: {sable_pub}")

        age_key = run_dir / "age.key"
        run([str(age_keygen), "-o", str(age_key)], env, "age keygen")
        age_pub = run([str(age_keygen), "-y", str(age_key)], env, "age-keygen -y").stdout.strip()
        if not age_pub:
            raise BenchError("age keygen did not produce a recipient")

        sable_version = run([str(sable), "--version"], env, "sable --version").stdout.strip()
        age_version = run([str(age), "--version"], env, "age --version").stdout.strip()
        print(f"tools: {sable_version} | {age_version}")
        print(f"runs: {args.runs}; median; Windows temp and keys under {run_dir}")
        print()
        print("| Input | Sable encrypt | Sable decrypt | age encrypt | age decrypt | Sable % of age (enc/dec) |")
        print("|---:|---:|---:|---:|---:|---:|")

        for mebibytes in sizes:
            plain = run_dir / f"plain-{mebibytes}.bin"
            random_file(plain, mebibytes)
            sable_enc_times: list[float] = []
            sable_dec_times: list[float] = []
            age_enc_times: list[float] = []
            age_dec_times: list[float] = []

            for _ in range(args.runs):
                sable_out = run_dir / "sable.enc"
                sable_dec = run_dir / "sable.dec"
                for path in (sable_out, sable_dec):
                    path.unlink(missing_ok=True)
                start = time.perf_counter()
                run([str(sable), "encrypt", str(plain), "--to", str(sable_pub), "--output", str(sable_out)], env, "sable encrypt")
                sable_enc_times.append(time.perf_counter() - start)
                start = time.perf_counter()
                run(
                    [str(sable), "decrypt", str(sable_out), "--key", str(sable_key), "--passphrase-file", str(passphrase), "--output", str(sable_dec)],
                    env,
                    "sable decrypt",
                )
                sable_dec_times.append(time.perf_counter() - start)
                if not same_file(plain, sable_dec):
                    raise BenchError("Sable round-trip plaintext mismatch")

                age_out = run_dir / "age.enc"
                age_dec = run_dir / "age.dec"
                for path in (age_out, age_dec):
                    path.unlink(missing_ok=True)
                start = time.perf_counter()
                run([str(age), "-r", age_pub, "-o", str(age_out), str(plain)], env, "age encrypt")
                age_enc_times.append(time.perf_counter() - start)
                start = time.perf_counter()
                run([str(age), "-d", "-i", str(age_key), "-o", str(age_dec), str(age_out)], env, "age decrypt")
                age_dec_times.append(time.perf_counter() - start)
                if not same_file(plain, age_dec):
                    raise BenchError("age round-trip plaintext mismatch")

            sable_enc_median, sable_enc_rate = median(sable_enc_times, mebibytes)
            sable_dec_median, sable_dec_rate = median(sable_dec_times, mebibytes)
            age_enc_median, age_enc_rate = median(age_enc_times, mebibytes)
            age_dec_median, age_dec_rate = median(age_dec_times, mebibytes)
            print(
                f"| {mebibytes} MiB | {sable_enc_median:.3f} s — {sable_enc_rate:.1f} MiB/s "
                f"| {sable_dec_median:.3f} s — {sable_dec_rate:.1f} MiB/s "
                f"| {age_enc_median:.3f} s — {age_enc_rate:.1f} MiB/s "
                f"| {age_dec_median:.3f} s — {age_dec_rate:.1f} MiB/s "
                f"| {100 * sable_enc_rate / age_enc_rate:.1f}% / {100 * sable_dec_rate / age_dec_rate:.1f}% |"
            )
            plain.unlink(missing_ok=True)
        print()
        print("Not a side-channel proof. Tools differ in KEM profile and key-at-rest protection.")
        return 0
    finally:
        if temporary is not None:
            temporary.cleanup()
        elif args.keep:
            print(f"kept files under {run_dir}")
        else:
            shutil.rmtree(run_dir, ignore_errors=True)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except BenchError as exc:
        print(f"error: {exc}", file=sys.stderr)
        sys.exit(1)
