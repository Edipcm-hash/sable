#!/usr/bin/env python3
"""Build the release binary twice with path remapping and compare SHA-256.

This is a controlled reproducibility check for the current machine/toolchain,
not a cross-environment guarantee. It sets SOURCE_DATE_EPOCH=0 and remaps the
repository path to /sable in RUSTFLAGS so embedded source paths do not depend on
the checkout location.

Usage:
    python scripts/check_reproducible.py [--offline]
"""

from __future__ import annotations

import argparse
import hashlib
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET_DIRS = (ROOT / "target" / "repro-a", ROOT / "target" / "repro-b")


def build(target_dir: Path, offline: bool) -> None:
    env = os.environ.copy()
    remap = f"--remap-path-prefix={ROOT}=/sable"
    prefix = env.get("RUSTFLAGS", "").strip()
    env["RUSTFLAGS"] = f"{prefix} {remap}".strip()
    env["SOURCE_DATE_EPOCH"] = "0"
    command = [
        "cargo",
        "build",
        "--release",
        "--locked",
        "--target-dir",
        str(target_dir),
    ]
    if offline:
        command.append("--offline")
    if os.name == "nt":
        # On Windows GNU, build.ps1 prepares dlltool/NDK PATH and a writable TEMP.
        shell = shutil.which("pwsh") or shutil.which("powershell")
        if shell is None:
            raise SystemExit("PowerShell is required to prepare the Windows GNU build environment")
        command = [shell, "-NoProfile", "-File", str(ROOT / "scripts" / "build.ps1"), *command[1:]]
    subprocess.run(command, cwd=ROOT, env=env, check=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true")
    args = parser.parse_args()

    for target_dir in TARGET_DIRS:
        if target_dir.exists():
            shutil.rmtree(target_dir)
        build(target_dir, args.offline)

    binary_name = "sable.exe" if os.name == "nt" else "sable"
    candidates = [target_dir / "release" / binary_name for target_dir in TARGET_DIRS]
    digests = []
    for candidate in candidates:
        if not candidate.is_file():
            raise SystemExit(f"release binary missing: {candidate}")
        digest = hashlib.sha256(candidate.read_bytes()).hexdigest()
        digests.append(digest)
        print(f"{candidate.relative_to(ROOT)}  sha256={digest}  bytes={candidate.stat().st_size}")

    if digests[0] != digests[1]:
        print("reproducibility check FAILED: release binaries differ", file=sys.stderr)
        return 1
    print("reproducibility check OK: two release builds are byte-identical")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
