#!/usr/bin/env python3
"""Bounded-memory and optional cold-cache CLI check for Sable.

This script:
  1. creates a throwaway identity and a deterministic pseudo-random file;
  2. runs `sable encrypt` and `sable decrypt` under an OS memory limit;
  3. polls OS-reported peak working set and records the job/process peak commit;
  4. verifies the decrypted file hash;
  5. optionally asks the OS to drop the input/output files from the file cache
     before each measured operation.

Windows uses a Job Object (`ProcessMemoryLimit` = N bytes). Linux/macOS use
`RLIMIT_AS` and `/proc` polling. This is a small operational check, not a
security audit or a physical-memory guarantee. It needs a release binary.

Examples:
    python scripts/bench_memory.py --sable target/repro-a/release/sable.exe --size-mib 256 --limit-mib 64
    python scripts/bench_memory.py --sable target/release/sable --size-mib 256 --limit-mib 64 --cold-cache
"""

from __future__ import annotations

import argparse
import hashlib
import os
import pathlib
import random
import shutil
import subprocess
import sys
import tempfile
import time

try:
    import resource
except ImportError:  # Windows
    resource = None  # type: ignore[assignment]

ROOT = pathlib.Path(__file__).resolve().parents[1]


class BenchError(RuntimeError):
    pass


def file_sha256(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def write_random_file(path: pathlib.Path, size_mib: int, seed: int = 0x5AB1E) -> None:
    rng = random.Random(seed)
    remaining = size_mib * (1 << 20)
    with path.open("wb") as handle:
        while remaining:
            n = min(remaining, 1 << 20)
            handle.write(rng.randbytes(n))
            remaining -= n


def private(path: pathlib.Path) -> None:
    try:
        path.chmod(0o600)
    except OSError:
        pass


def drop_file_cache(path: pathlib.Path) -> None:
    """Best-effort cache drop for one file on POSIX; no-op on Windows."""
    if os.name == "nt":
        return
    if hasattr(os, "posix_fadvise") and hasattr(os, "POSIX_FADV_DONTNEED"):
        try:
            fd = os.open(path, os.O_RDONLY)
            try:
                os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
            finally:
                os.close(fd)
        except OSError:
            pass
    try:
        os.sync()
    except (AttributeError, OSError):
        pass


if os.name == "nt":
    import ctypes
    import ctypes.wintypes as wt

    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    psapi = ctypes.WinDLL("psapi", use_last_error=True)

    class JOBOBJECT_BASIC_LIMIT_INFORMATION(ctypes.Structure):
        _fields_ = [
            ("PerProcessUserTimeLimit", ctypes.c_longlong),
            ("PerJobUserTimeLimit", ctypes.c_longlong),
            ("LimitFlags", wt.DWORD),
            ("MinimumWorkingSetSize", ctypes.c_size_t),
            ("MaximumWorkingSetSize", ctypes.c_size_t),
            ("ActiveProcessLimit", wt.DWORD),
            ("Affinity", ctypes.c_size_t),
            ("PriorityClass", wt.DWORD),
            ("SchedulingClass", wt.DWORD),
        ]

    class IO_COUNTERS(ctypes.Structure):
        _fields_ = [
            ("ReadOperationCount", ctypes.c_ulonglong),
            ("WriteOperationCount", ctypes.c_ulonglong),
            ("OtherOperationCount", ctypes.c_ulonglong),
            ("ReadTransferCount", ctypes.c_ulonglong),
            ("WriteTransferCount", ctypes.c_ulonglong),
            ("OtherTransferCount", ctypes.c_ulonglong),
        ]

    class JOBOBJECT_EXTENDED_LIMIT_INFORMATION(ctypes.Structure):
        _fields_ = [
            ("BasicLimitInformation", JOBOBJECT_BASIC_LIMIT_INFORMATION),
            ("IoInfo", IO_COUNTERS),
            ("ProcessMemoryLimit", ctypes.c_size_t),
            ("JobMemoryLimit", ctypes.c_size_t),
            ("PeakProcessMemoryUsed", ctypes.c_size_t),
            ("PeakJobMemoryUsed", ctypes.c_size_t),
        ]

    class PROCESS_MEMORY_COUNTERS(ctypes.Structure):
        _fields_ = [
            ("cb", wt.DWORD),
            ("PageFaultCount", wt.DWORD),
            ("PeakWorkingSetSize", ctypes.c_size_t),
            ("WorkingSetSize", ctypes.c_size_t),
            ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
            ("QuotaPagedPoolUsage", ctypes.c_size_t),
            ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
            ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
            ("PagefileUsage", ctypes.c_size_t),
            ("PeakPagefileUsage", ctypes.c_size_t),
        ]

    kernel32.CreateJobObjectW.restype = wt.HANDLE
    kernel32.CreateJobObjectW.argtypes = [ctypes.c_void_p, wt.LPCWSTR]
    kernel32.SetInformationJobObject.restype = wt.BOOL
    kernel32.SetInformationJobObject.argtypes = [wt.HANDLE, ctypes.c_int, ctypes.c_void_p, wt.DWORD]
    kernel32.AssignProcessToJobObject.restype = wt.BOOL
    kernel32.AssignProcessToJobObject.argtypes = [wt.HANDLE, wt.HANDLE]
    kernel32.QueryInformationJobObject.restype = wt.BOOL
    kernel32.QueryInformationJobObject.argtypes = [wt.HANDLE, ctypes.c_int, ctypes.c_void_p, wt.DWORD, ctypes.POINTER(wt.DWORD)]
    kernel32.CloseHandle.argtypes = [wt.HANDLE]
    psapi.GetProcessMemoryInfo.restype = wt.BOOL
    psapi.GetProcessMemoryInfo.argtypes = [wt.HANDLE, ctypes.POINTER(PROCESS_MEMORY_COUNTERS), wt.DWORD]

    JOB_OBJECT_LIMIT_PROCESS_MEMORY = 0x00000100
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE = 0x00002000
    JobObjectExtendedLimitInformation = 9


def run_limited(
    cmd: list[str],
    limit_mib: int,
    env: dict[str, str],
    cwd: pathlib.Path,
    label: str,
) -> dict[str, object]:
    """Run one command under a memory limit; return timings and peak figures."""
    limit_bytes = limit_mib * (1 << 20)
    start = time.perf_counter()

    if os.name == "nt":
        job = kernel32.CreateJobObjectW(None, None)
        if not job:
            raise BenchError(f"CreateJobObject failed: {ctypes.get_last_error()}")
        info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION()
        info.BasicLimitInformation.LimitFlags = (
            JOB_OBJECT_LIMIT_PROCESS_MEMORY | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        )
        info.ProcessMemoryLimit = limit_bytes
        if not kernel32.SetInformationJobObject(
            job, JobObjectExtendedLimitInformation, ctypes.byref(info), ctypes.sizeof(info)
        ):
            raise BenchError(f"SetInformationJobObject failed: {ctypes.get_last_error()}")

        proc = subprocess.Popen(
            cmd, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE
        )
        # Assign immediately. The process may already have executed a few instructions;
        # the peak output still reflects what the job enforced from then on.
        if not kernel32.AssignProcessToJobObject(job, int(proc._handle)):  # type: ignore[attr-defined]
            error = ctypes.get_last_error()
            proc.kill()
            raise BenchError(f"AssignProcessToJobObject failed: {error}")

        peak_working = 0
        while proc.poll() is None:
            counters = PROCESS_MEMORY_COUNTERS()
            counters.cb = ctypes.sizeof(counters)
            if psapi.GetProcessMemoryInfo(int(proc._handle), ctypes.byref(counters), counters.cb):  # type: ignore[attr-defined]
                peak_working = max(peak_working, counters.PeakWorkingSetSize)
            time.sleep(0.005)
        stdout, stderr = proc.communicate()
        elapsed = time.perf_counter() - start

        job_info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION()
        kernel32.QueryInformationJobObject(
            job, JobObjectExtendedLimitInformation, ctypes.byref(job_info), ctypes.sizeof(job_info), None
        )
        kernel32.CloseHandle(job)
        result = {
            "elapsed": elapsed,
            "peak_working_bytes": peak_working,
            "peak_commit_bytes": job_info.PeakJobMemoryUsed,
            "peak_process_commit_bytes": job_info.PeakProcessMemoryUsed,
            "returncode": proc.returncode,
            "stdout": stdout,
            "stderr": stderr,
        }
    else:
        memory_limit = limit_bytes

        def limited() -> None:
            resource.setrlimit(resource.RLIMIT_AS, (memory_limit, memory_limit))

        proc = subprocess.Popen(
            cmd, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, preexec_fn=limited
        )
        peak_rss = 0
        while proc.poll() is None:
            try:
                status = pathlib.Path(f"/proc/{proc.pid}/status").read_text(encoding="utf-8")
                for line in status.splitlines():
                    if line.startswith("VmHWM:"):
                        peak_rss = max(peak_rss, int(line.split()[1]) * 1024)
            except (OSError, ValueError):
                pass
            time.sleep(0.005)
        stdout, stderr = proc.communicate()
        elapsed = time.perf_counter() - start
        result = {
            "elapsed": elapsed,
            "peak_working_bytes": peak_rss,
            "peak_commit_bytes": peak_rss,
            "peak_process_commit_bytes": peak_rss,
            "returncode": proc.returncode,
            "stdout": stdout,
            "stderr": stderr,
        }

    if result["returncode"] != 0:
        text = (result["stderr"] or b"").decode("utf-8", "replace").strip()
        raise BenchError(f"{label} failed under {limit_mib} MiB limit (exit {result['returncode']}): {text}")
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sable", required=True, help="path to a release sable/sable.exe")
    parser.add_argument("--size-mib", type=int, default=256)
    parser.add_argument("--limit-mib", type=int, default=64)
    parser.add_argument("--cold-cache", action="store_true", help="drop files from cache before each measured operation (POSIX)")
    parser.add_argument("--drop-cache-command", help="external cache-drop command; appended with the file path")
    parser.add_argument("--work-dir", default=str(ROOT / "target" / "bench-memory"))
    parser.add_argument("--keep", action="store_true")
    args = parser.parse_args()

    sable = pathlib.Path(args.sable).resolve()
    if not sable.is_file():
        raise BenchError(f"Sable binary not found: {sable}")
    if args.size_mib <= 0 or args.limit_mib <= 0:
        raise BenchError("--size-mib and --limit-mib must be positive")
    if os.name == "nt" and args.cold_cache and not args.drop_cache_command:
        raise BenchError(
            "Windows cannot reliably drop the system file cache from this script; "
            "pass --drop-cache-command <EmptyStandbyList.exe-like tool> or use POSIX, "
            "or run without --cold-cache"
        )

    work = pathlib.Path(args.work_dir).resolve()
    work.mkdir(parents=True, exist_ok=True)
    temporary = None
    if not args.keep:
        temporary = tempfile.TemporaryDirectory(prefix="run-", dir=work)
        run_dir = pathlib.Path(temporary.name)
    else:
        run_dir = pathlib.Path(tempfile.mkdtemp(prefix="run-", dir=work))

    try:
        env = os.environ.copy()
        env["TEMP"] = env["TMP"] = env["TMPDIR"] = str(run_dir)
        passphrase = run_dir / "pass.txt"
        passphrase.write_text("benchmark-only-passphrase\n", encoding="utf-8")
        private(passphrase)
        key = run_dir / "sable.sdrk"
        keygen = subprocess.run(
            [str(sable), "keygen", "--out", str(key), "--passphrase-file", str(passphrase)],
            cwd=run_dir, env=env, capture_output=True,
        )
        if keygen.returncode != 0:
            raise BenchError("sable keygen failed: " + keygen.stderr.decode("utf-8", "replace"))
        public = run_dir / "sable.sdrpub"
        if not public.is_file():
            raise BenchError(f"expected public key not found: {public}")
        version = subprocess.run([str(sable), "--version"], env=env, capture_output=True, text=True, check=True).stdout.strip()

        plain = run_dir / "plain.bin"
        encrypted = run_dir / "plain.sable"
        decrypted = run_dir / "plain.dec"
        write_random_file(plain, args.size_mib)
        plain_hash = file_sha256(plain)

        def maybe_drop(path: pathlib.Path) -> None:
            if args.drop_cache_command:
                subprocess.run([*args.drop_cache_command.split(), str(path)], check=False, capture_output=True)
            elif args.cold_cache:
                drop_file_cache(path)

        print(f"Sable: {version}")
        print(f"input: {args.size_mib} MiB; memory limit: {args.limit_mib} MiB; cache mode: {'cold-request' if args.cold_cache else 'warm'}")
        print("| Operation | Time | Speed | Peak working set |")
        print("|---|---:|---:|---:|")

        maybe_drop(plain)
        enc = run_limited(
            [str(sable), "encrypt", str(plain), "--to", str(public), "--output", str(encrypted)],
            args.limit_mib, env, run_dir, "encrypt",
        )
        print(
            f"| encrypt | {enc['elapsed']:.3f} s | {args.size_mib / enc['elapsed']:.1f} MiB/s | "
            f"{enc['peak_working_bytes'] / (1 << 20):.1f} MiB |"
        )

        maybe_drop(encrypted)
        dec = run_limited(
            [str(sable), "decrypt", str(encrypted), "--key", str(key), "--passphrase-file", str(passphrase), "--output", str(decrypted)],
            args.limit_mib, env, run_dir, "decrypt",
        )
        if not decrypted.is_file() or file_sha256(decrypted) != plain_hash:
            raise BenchError("round-trip plaintext SHA-256 mismatch")
        print(
            f"| decrypt | {dec['elapsed']:.3f} s | {args.size_mib / dec['elapsed']:.1f} MiB/s | "
            f"{dec['peak_working_bytes'] / (1 << 20):.1f} MiB |"
        )
        print()
        print(f"round-trip SHA-256: {plain_hash} (match)")
        print("Bounded-memory check passed; this is not a security proof or a physical-memory guarantee.")
        return 0
    finally:
        if temporary is not None:
            temporary.cleanup()


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except BenchError as error:
        print(f"bench_memory: {error}", file=sys.stderr)
        raise SystemExit(1)
