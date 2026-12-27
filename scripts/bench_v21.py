#!/usr/bin/env python3
"""Sable v2.1 single-machine CLI benchmark: hybrid vs classical SSH recipients.

Measures end-to-end encrypt/decrypt wall time for:
  hybrid-unsigned (X25519+ML-KEM-768 -> Sable recipient, v1)
  hybrid-signed   (same, plus Ed25519+ML-DSA-65, v2)
  ssh-unsigned    (-R ssh-ed25519 -> classical X25519 suite 2, v1)
  ssh-signed      (same, plus Ed25519+ML-DSA-65, v2)

Times include process startup and file I/O. Hybrid decrypt unlocks an Argon2id
identity; SSH decrypt uses an unencrypted test SSH key. This is not a primitive
benchmark, not a side-channel test, and not an audit. Run on an otherwise idle machine.

Example:
  python scripts/bench_v21.py --sable target/repro-a/release/sable.exe --sizes 64,128 --runs 3
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def run(cmd, env, what):
    started = time.perf_counter()
    p = subprocess.run(cmd, capture_output=True, text=True, env=env)
    elapsed = time.perf_counter() - started
    if p.returncode != 0:
        raise RuntimeError(f"{what} failed ({p.returncode}): {p.stderr.strip()[:400]}")
    return elapsed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--sable", required=True)
    ap.add_argument("--sizes", default="64,128", help="comma-separated MiB sizes")
    ap.add_argument("--runs", type=int, default=3)
    ap.add_argument("--work-dir", default=str(ROOT / "target" / "bench-v21"))
    args = ap.parse_args()
    sable = str(Path(args.sable).resolve())
    if not Path(sable).is_file():
        raise SystemExit(f"sable binary not found: {sable}")
    sizes = [int(x) for x in args.sizes.split(",") if x.strip()]
    if args.runs < 1 or any(s <= 0 for s in sizes):
        raise SystemExit("--runs and --sizes must be positive")

    work = Path(args.work_dir)
    work.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ)
    env["TEMP"] = str(work)
    env["TMP"] = str(work)

    ssh_keygen = shutil.which("ssh-keygen")
    if not ssh_keygen:
        raise SystemExit("ssh-keygen is required to generate the throwaway SSH key")

    version = subprocess.run([sable, "--version"], capture_output=True, text=True, env=env, check=True).stdout.strip()
    print(f"tool: {version}")

    passphrase = work / "pass.txt"
    passphrase.write_text("bench-v21-passphrase\n", encoding="utf-8")
    identity = work / "bench.sdrk"
    run([sable, "keygen", "--out", str(identity), "--passphrase-file", str(passphrase)], env, "keygen")
    public = work / "bench.sdrpub"
    sigpub = work / "bench.sigpub"
    ssh_priv = work / "id_ed25519"
    ssh_pub = work / "id_ed25519.pub"
    for p in (ssh_priv, ssh_pub):
        if p.exists():
            p.unlink()
    run([ssh_keygen, "-q", "-t", "ed25519", "-N", "", "-f", str(ssh_priv), "-C", "bench-v21@test"], env, "ssh-keygen")

    modes = [
        ("hybrid-unsigned", ["--to", str(public)], []),
        ("hybrid-signed", ["--to", str(public), "--sign", str(identity), "--passphrase-file", str(passphrase)], ["--from", str(sigpub)]),
        ("ssh-unsigned", ["-R", str(ssh_pub)], []),
        ("ssh-signed", ["-R", str(ssh_pub), "--sign", str(identity), "--passphrase-file", str(passphrase)], ["--from", str(sigpub)]),
    ]

    results = {"version": version, "sizes_mib": sizes, "runs": args.runs, "rows": []}
    for size in sizes:
        plain = work / f"plain-{size}.bin"
        if not plain.exists() or plain.stat().st_size != size * 1024 * 1024:
            plain.write_bytes(os.urandom(size * 1024 * 1024))
        for name, enc_flags, dec_flags in modes:
            enc_times, dec_times = [], []
            out = work / f"{name}-{size}.sdr"
            dec = work / f"{name}-{size}.out"
            for i in range(args.runs + 1):
                for p in (out, dec):
                    if p.exists():
                        p.unlink()
                enc_cmd = [sable, "encrypt", str(plain), *enc_flags, "-o", str(out), "--force"]
                e = run(enc_cmd, env, f"{name} encrypt {size}")
                if name.startswith("ssh"):
                    dec_cmd = [sable, "decrypt", str(out), "--ssh-key", str(ssh_priv), *dec_flags, "-o", str(dec), "--force"]
                else:
                    dec_cmd = [sable, "decrypt", str(out), "--key", str(identity), "--passphrase-file", str(passphrase), *dec_flags, "-o", str(dec), "--force"]
                d = run(dec_cmd, env, f"{name} decrypt {size}")
                if i == 0:
                    continue  # warm-up
                enc_times.append(e)
                dec_times.append(d)
            row = {
                "size_mib": size,
                "mode": name,
                "encrypt_median_s": round(statistics.median(enc_times), 4),
                "decrypt_median_s": round(statistics.median(dec_times), 4),
                "encrypt_mib_s": round(size / statistics.median(enc_times), 1),
                "decrypt_mib_s": round(size / statistics.median(dec_times), 1),
                "encrypt_runs_s": [round(x, 4) for x in enc_times],
                "decrypt_runs_s": [round(x, 4) for x in dec_times],
            }
            results["rows"].append(row)
            print(f"{size:>4} MiB  {name:<16} enc {row['encrypt_median_s']:.3f} s ({row['encrypt_mib_s']} MiB/s)  dec {row['decrypt_median_s']:.3f} s ({row['decrypt_mib_s']} MiB/s)")

    (work / "results.json").write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
    print(f"wrote {work / 'results.json'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
