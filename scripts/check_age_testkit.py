#!/usr/bin/env python3
"""Optional age testkit conformance check for Sable's age v1 bridge.

Runs the C2SP/CCTV age test vectors that Sable claims to support: X25519,
scrypt passphrases, and general header/stream vectors. Vectors that require
features Sable's bridge intentionally does not implement are skipped:
ASCII-armored files, hybrid PQ (`age1pq1`) identities, SSH-vector files, and
zlib-compressed bodies. Not part of the blocking test suite; it needs network
access the first time to download vectors from GitHub. The C2SP/CCTV commit is
pinned so the check does not silently change when upstream adds vectors.

Usage:
    python scripts/check_age_testkit.py --binary target/debug/sable.exe
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import subprocess
import sys
import urllib.request
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIXED_IDENTITY = "AGE-SECRET-KEY-1GFPYYSJZGFPYYSJZGFPYYSJZGFPYYSJZGFPYYSJZGFPYYSJZGFPQ4EGAEX"
HEADERS = {"User-Agent": "Sable-age-testkit-conformance"}
CCTV_COMMIT = "b88c4b206254ac543df240097e0f1fcc6a664821"
LISTING = f"https://api.github.com/repos/C2SP/CCTV/contents/age/testdata?ref={CCTV_COMMIT}"
RAW = f"https://raw.githubusercontent.com/C2SP/CCTV/{CCTV_COMMIT}/age/testdata/{{name}}"


def fetch(url: str) -> bytes:
    req = urllib.request.Request(url, headers=HEADERS)
    with urllib.request.urlopen(req, timeout=60) as response:
        return response.read()


def run_vector(
    sable: Path, name: str, raw: bytes, work: Path
) -> tuple[str, str]:
    """Returns (status, detail): status is 'pass', 'fail' or 'skip'."""
    sep = raw.find(b"\n\n")
    if sep < 0:
        return "skip", "no header separator"
    head = raw[:sep].decode("utf-8", "replace")
    body = raw[sep + 2 :]
    fields: dict[str, list[str]] = {}
    for line in head.splitlines():
        if ": " in line:
            key, value = line.split(": ", 1)
            fields.setdefault(key, []).append(value)
    expect = fields.get("expect", ["?"])[0]
    if fields.get("armored", ["no"])[0] == "yes":
        return "skip", "armored"
    if name.startswith(("armor", "hybrid", "ssh")):
        return "skip", "unsupported recipient type or armor"
    if fields.get("compressed", ["no"])[0] == "zlib":
        try:
            body = zlib.decompress(body)
        except Exception as error:  # noqa: BLE001 - skip any malformed zlib vector
            return "skip", f"zlib ({error})"
    identities = fields.get("identity", [])
    passphrases = fields.get("passphrase", [])
    if any(not identity.startswith("AGE-SECRET-KEY-1") for identity in identities):
        return "skip", "PQ identity"

    age_file = work / "input.age"
    out_file = work / "output.bin"
    age_file.write_bytes(body)
    out_file.unlink(missing_ok=True)
    args = [str(sable), "age-decrypt", str(age_file), "-o", str(out_file)]
    id_file = work / "identity.txt"
    if identities:
        id_file.write_text("\n".join(identities) + "\n", encoding="utf-8")
        args += ["--age-identity", str(id_file)]
    elif not passphrases:
        id_file.write_text(FIXED_IDENTITY + "\n", encoding="utf-8")
        args += ["--age-identity", str(id_file)]
    if passphrases:
        pass_file = work / "pass.txt"
        pass_file.write_text(passphrases[0] + "\n", encoding="utf-8")
        if os.name != "nt":
            pass_file.chmod(0o600)
        args += ["--passphrase-file", str(pass_file)]

    proc = subprocess.run(args, capture_output=True, timeout=180)
    if expect == "success":
        ok = proc.returncode == 0 and out_file.exists()
        if ok:
            digest = hashlib.sha256(out_file.read_bytes()).hexdigest()
            ok = digest == fields.get("payload", [""])[0]
        if ok:
            return "pass", ""
        stderr = proc.stderr.decode("utf-8", "replace").strip()[:200]
        return "fail", f"expected success, exit={proc.returncode} stderr={stderr}"
    if proc.returncode == 0 or out_file.exists():
        return (
            "fail",
            f"expected failure ({expect}) but exit={proc.returncode}, output={out_file.exists()}",
        )
    return "pass", ""


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--binary", default=str(ROOT / "target" / "debug" / "sable.exe"), help="sable binary"
    )
    parser.add_argument(
        "--cache",
        default=str(ROOT / "target" / "age-testkit-all"),
        help="vector cache directory",
    )
    args = parser.parse_args()
    sable = Path(args.binary)
    if not sable.is_file():
        print(f"binary not found: {sable}", file=sys.stderr)
        return 2
    cache = Path(args.cache)
    cache.mkdir(parents=True, exist_ok=True)
    work = cache / "_work"
    work.mkdir(exist_ok=True)

    listing = json.loads(fetch(LISTING))
    names = sorted(item["name"] for item in listing if item["type"] == "file")
    passed = 0
    skipped: list[str] = []
    failures: list[str] = []
    for name in names:
        path = cache / name
        if not path.exists():
            path.write_bytes(fetch(RAW.format(name=name)))
        status, detail = run_vector(sable, name, path.read_bytes(), work)
        if status == "pass":
            passed += 1
        elif status == "skip":
            skipped.append(f"{name}: {detail}")
        else:
            failures.append(f"{name}: {detail}")

    print(
        f"age testkit: passed={passed} skipped={len(skipped)} failures={len(failures)}"
    )
    for item in skipped:
        print("SKIP", item)
    for item in failures:
        print("FAIL", item)
    print("Note: skipped vectors are outside the supported bridge scope, not passes.")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
