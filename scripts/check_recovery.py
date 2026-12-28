#!/usr/bin/env python3
"""Optional independent cross-check for Sable's threshold recovery shares.

Sable's `recovery-split` / `recovery-combine` implement Shamir secret sharing
over GF(256). This script re-implements GF(256) arithmetic and Lagrange
interpolation in Python, parses the share files itself and checks that any
threshold subset reconstructs the identity passphrase. It also drives the CLI
through a real keygen -> encrypt -> split -> combine -> decrypt round trip and
rejects wrong, tampered, duplicate and mismatched shares.

This is a dual-implementation check, not an audit. It needs no network and no
GnuPG. Usage:
    python scripts/check_recovery.py --sable target/release/sable
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def run(args, **kwargs):
    return subprocess.run(
        args, capture_output=True, encoding="utf-8", errors="replace", timeout=300, **kwargs
    )


# --- Independent GF(256) / Shamir implementation (AES polynomial 0x11b) -----


def gmul(a: int, b: int) -> int:
    product = 0
    for _ in range(8):
        if b & 1:
            product ^= a
        high = a & 0x80
        a = (a << 1) & 0xFF
        if high:
            a ^= 0x1B
        b >>= 1
    return product


def gpow(base: int, exponent: int) -> int:
    result = 1
    while exponent > 0:
        if exponent & 1:
            result = gmul(result, base)
        base = gmul(base, base)
        exponent >>= 1
    return result


def ginv(a: int) -> int:
    if a == 0:
        raise ZeroDivisionError("GF(256) inverse of zero")
    return gpow(a, 254)


def lagrange_at_zero(points: list[tuple[int, bytes]]) -> bytes:
    """Interpolate the constant term of the polynomial through points."""
    if len(points) < 2:
        raise ValueError("at least two points are required")
    length = len(points[0][1])
    out = bytearray(length)
    for i, (xi, yi) in enumerate(points):
        if len(yi) != length:
            raise ValueError("share lengths differ")
        lam = 1
        for j, (xj, _) in enumerate(points):
            if i == j:
                continue
            lam = gmul(lam, gmul(xj, ginv(xi ^ xj)))
        for k in range(length):
            out[k] ^= gmul(lam, yi[k])
    return bytes(out)


def parse_share(path: Path) -> tuple[int, bytes, dict[str, str]]:
    text = path.read_text(encoding="utf-8")
    fields: dict[str, str] = {}
    for line in text.splitlines():
        if line.startswith("-----"):
            continue
        key, sep, value = line.partition(": ")
        if not sep:
            raise ValueError(f"malformed line in {path.name}: {line!r}")
        if key in fields:
            raise ValueError(f"duplicate field {key} in {path.name}")
        fields[key] = value
    index = int(fields["index"])
    data = bytes.fromhex(fields["data"])
    if data[0] != index:
        raise ValueError("share index and data prefix differ")
    if len(data) != 1 + int(fields["length"]):
        raise ValueError("share length mismatch")
    if not re.fullmatch(r"[0-9a-f]+", fields["data"]):
        raise ValueError("non-canonical hex")
    return index, data[1:], fields


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    default_sable = ROOT / "target" / "debug" / ("sable.exe" if os.name == "nt" else "sable")
    parser.add_argument("--sable", default=str(default_sable), help="sable binary")
    parser.add_argument(
        "--work-dir", default=str(ROOT / "target" / "recovery-check"), help="working directory"
    )
    parser.add_argument("--keep", action="store_true", help="keep generated files")
    args = parser.parse_args()

    sable = str(Path(args.sable).resolve())
    if not Path(sable).is_file():
        print(f"binary not found: {sable}", file=sys.stderr)
        return 2

    work_root = Path(args.work_dir).resolve()
    work_root.mkdir(parents=True, exist_ok=True)
    temp = Path(tempfile.mkdtemp(prefix="run-", dir=work_root))
    failures: list[str] = []

    def check(name: str, cond: bool, detail: str = "") -> None:
        print(("PASS " if cond else "FAIL ") + name + (f" :: {str(detail)[:300]}" if not cond else ""))
        if not cond:
            failures.append(name)

    def private_write(path: Path, data: bytes) -> None:
        path.write_bytes(data)
        if os.name != "nt":
            path.chmod(0o600)

    def split(key: Path, pass_file: Path, out_dir: Path, shares: int, threshold: int):
        return run(
            [
                sable, "recovery-split", "--key", str(key),
                "--passphrase-file", str(pass_file),
                "--shares", str(shares), "--threshold", str(threshold),
                "--out-dir", str(out_dir),
            ]
        )

    def combine(key: Path, share_paths: list[Path], output: Path):
        cmd = [sable, "recovery-combine", "--key", str(key)]
        for share in share_paths:
            cmd += ["--share", str(share)]
        cmd += ["-o", str(output)]
        return run(cmd)

    try:
        pass_text = "Türkçe güçlü parola 123!"
        pass_bytes = pass_text.encode("utf-8")
        pass_file = temp / "alice-pass.txt"
        private_write(pass_file, pass_bytes)

        key = temp / "alice.sdrk"
        result = run([sable, "keygen", "--out", str(key), "--passphrase-file", str(pass_file)])
        check("keygen creates an identity", result.returncode == 0 and key.is_file(), result.stderr)

        shares_dir = temp / "shares"
        result = split(key, pass_file, shares_dir, 5, 3)
        share_files = [shares_dir / f"share-{i}-of-5.sable-recovery" for i in range(1, 6)]
        check(
            "recovery-split writes five shares",
            result.returncode == 0 and all(p.is_file() for p in share_files),
            result.stdout + result.stderr,
        )

        parsed = []
        for i, path in enumerate(share_files, start=1):
            index, y, fields = parse_share(path)
            parsed.append((index, y, fields))
            check(
                f"share {i} metadata is consistent",
                index == i
                and fields["threshold"] == "3"
                and fields["shares"] == "5"
                and fields["length"] == str(len(pass_bytes))
                and len(y) == len(pass_bytes)
                and fields["version"] == "1",
                fields,
            )
        check(
            "all shares record one set and recipient",
            len({f["set"] for _, _, f in parsed}) == 1
            and len({f["recipient"] for _, _, f in parsed}) == 1
            and len({f["recipient"] for _, _, f in parsed if f["recipient"]}) == 1,
        )
        if os.name != "nt":
            modes = [p.stat().st_mode & 0o077 for p in share_files]
            check("share files are owner-only", all(mode == 0 for mode in modes), modes)

        # Independent interpolation over several threshold-sized subsets.
        for subset in [(1, 3, 5), (2, 4, 5), (1, 2, 3), (3, 4, 5)]:
            points = [(parsed[i - 1][0], parsed[i - 1][1]) for i in subset]
            secret = lagrange_at_zero(points)
            check(
                f"independent Shamir combines shares {subset}",
                secret == pass_bytes,
                secret[:30],
            )
        # Fewer than threshold shares do not interpolate to the secret.
        short = lagrange_at_zero([(parsed[0][0], parsed[0][1]), (parsed[1][0], parsed[1][1])])
        check("two shares do not interpolate to the passphrase", short != pass_bytes)

        recovered = temp / "recovered-pass.txt"
        result = combine(key, [share_files[0], share_files[2], share_files[4]], recovered)
        check(
            "sable recovery-combine reconstructs the passphrase",
            result.returncode == 0 and recovered.is_file() and recovered.read_bytes() == pass_bytes,
            result.stdout + result.stderr,
        )
        if os.name != "nt":
            check("recovered passphrase file is owner-only", (recovered.stat().st_mode & 0o077) == 0)

        plain = temp / "message.txt"
        plain.write_bytes(b"threshold recovery roundtrip\n")
        encrypted = temp / "message.sdr"
        result = run([sable, "encrypt", str(plain), "--to", str(temp / "alice.sdrpub"), "-o", str(encrypted)])
        decrypted = temp / "message.out"
        dec_result = run(
            [
                sable, "decrypt", str(encrypted), "--key", str(key),
                "--passphrase-file", str(recovered), "-o", str(decrypted),
            ]
        )
        check(
            "recovered passphrase decrypts a Sable container",
            result.returncode == 0
            and dec_result.returncode == 0
            and decrypted.is_file()
            and decrypted.read_bytes() == plain.read_bytes(),
            result.stderr + dec_result.stdout + dec_result.stderr,
        )

        # Fewer than threshold shares are rejected by the CLI.
        short_out = temp / "short.out"
        result = combine(key, [share_files[0], share_files[1]], short_out)
        check(
            "CLI rejects fewer than threshold shares",
            result.returncode != 0 and not short_out.exists(),
            result.stdout + result.stderr,
        )

        # Tampering with a payload nibble makes the .sdrk verification reject the result.
        tampered = temp / "tampered-share.sable-recovery"
        body = share_files[0].read_text(encoding="utf-8")
        marker = "data: "
        pos = body.index(marker) + len(marker) + 2
        replacement = "1" if body[pos] == "0" else "0"
        tampered.write_text(body[:pos] + replacement + body[pos + 1 :], encoding="utf-8")
        tampered_out = temp / "tampered.out"
        result = combine(key, [tampered, share_files[1], share_files[2]], tampered_out)
        check(
            "tampered share is rejected by the identity check",
            result.returncode != 0 and not tampered_out.exists(),
            result.stdout + result.stderr,
        )

        # A malformed share file is rejected before output.
        malformed = temp / "malformed-share.sable-recovery"
        malformed.write_text(
            share_files[1].read_text(encoding="utf-8").replace("version: 1", "version: 2"),
            encoding="utf-8",
        )
        malformed_out = temp / "malformed.out"
        result = combine(key, [share_files[0], malformed, share_files[2]], malformed_out)
        check(
            "malformed share file is rejected",
            result.returncode != 0 and not malformed_out.exists(),
            result.stdout + result.stderr,
        )

        # Shares from two split runs are not mixed.
        second_dir = temp / "shares-b"
        result = split(key, pass_file, second_dir, 5, 3)
        mixed_out = temp / "mixed.out"
        mix_result = combine(
            key,
            [share_files[0], second_dir / "share-2-of-5.sable-recovery", share_files[2]],
            mixed_out,
        )
        check(
            "shares from different sets are not mixed",
            result.returncode == 0 and mix_result.returncode != 0 and not mixed_out.exists(),
            result.stdout + result.stderr + mix_result.stdout + mix_result.stderr,
        )

        # Duplicate shares are rejected.
        duplicate_out = temp / "duplicate.out"
        result = combine(key, [share_files[0], share_files[0], share_files[1]], duplicate_out)
        check(
            "duplicate shares are rejected",
            result.returncode != 0 and not duplicate_out.exists(),
            result.stdout + result.stderr,
        )

        # Shares for Alice do not open Bob's identity.
        bob_pass = temp / "bob-pass.txt"
        private_write(bob_pass, b"another strong passphrase")
        bob_key = temp / "bob.sdrk"
        run([sable, "keygen", "--out", str(bob_key), "--passphrase-file", str(bob_pass)])
        wrong_identity_out = temp / "wrong-identity.out"
        result = combine(bob_key, [share_files[0], share_files[1], share_files[2]], wrong_identity_out)
        check(
            "shares do not open a different identity",
            result.returncode != 0 and not wrong_identity_out.exists(),
            result.stdout + result.stderr,
        )
    finally:
        if not args.keep:
            shutil.rmtree(temp, ignore_errors=True)

    print(f"recovery cross-check: failures={len(failures)}")
    for name in failures:
        print("FAILED", name)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
