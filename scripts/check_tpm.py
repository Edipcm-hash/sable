#!/usr/bin/env python3
"""Optional hardware test for Sable's TPM 2.0-sealed passphrase feature.

The test creates throwaway Sable identities in a temporary directory under
`--work-dir`, seals an identity passphrase with `sable tpm-seal`, and checks
that the sealed file works anywhere `--passphrase-file` is accepted:

- `sable decrypt` with the TPM-sealed passphrase opens a container
- a tampered TPM file is rejected and leaves no output
- the TPM file does not open another identity's container
- after `sable passwd`, the old TPM file stops working and a re-sealed file works

TPM 2.0 hardware is required. If no usable TPM is available the script prints
SKIP and exits 0 (pass `--require-tpm` to make that a failure). It is not part
of the blocking CI matrix because GitHub-hosted runners generally have no TPM.
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def run(args: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        args, capture_output=True, encoding="utf-8", errors="replace", timeout=600
    )


def text_file(path: Path, value: str) -> None:
    path.write_text(value, encoding="utf-8")
    if os.name != "nt":
        path.chmod(0o600)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    default_sable = ROOT / "target" / "debug" / ("sable.exe" if os.name == "nt" else "sable")
    parser.add_argument("--sable", default=str(default_sable), help="sable binary")
    parser.add_argument(
        "--work-dir", default=str(ROOT / "target" / "tpm-interop"), help="working directory"
    )
    parser.add_argument("--keep", action="store_true", help="keep artifacts")
    parser.add_argument("--require-tpm", action="store_true", help="fail if no TPM is available")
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
        print(("PASS " if cond else "FAIL ") + name + (f" :: {str(detail)[:240]}" if not cond else ""))
        if not cond:
            failures.append(name)

    try:
        pass_file = temp / "pass.txt"
        text_file(pass_file, "tpm-test-passphrase-123\n")
        plain = temp / "plain.txt"
        plain.write_text("TPM sealed passphrase roundtrip\n", encoding="utf-8")
        alice = temp / "alice.sdrk"
        result = run([sable, "keygen", "--out", str(alice), "--passphrase-file", str(pass_file)])
        if result.returncode != 0:
            print("FAIL keygen:", result.stderr.strip()[:400])
            return 1
        tpm_file = temp / "alice.sdrk.tpm"
        result = run(
            [
                sable, "tpm-seal", "--key", str(alice),
                "--passphrase-file", str(pass_file), "-o", str(tpm_file),
            ]
        )
        if result.returncode != 0:
            detail = result.stderr.strip()
            unavailable = "TPM 2.0 kullanılamıyor" in detail or "TPM 2.0 bu platformda desteklenmiyor" in detail
            if unavailable:
                print("SKIP: no usable TPM 2.0 on this machine.")
                print("detail:", detail[:300])
                return 2 if args.require_tpm else 0
            print("FAIL tpm-seal:", detail[:600])
            return 1
        raw = tpm_file.read_bytes()
        check("tpm-seal writes sealed passphrase file", raw.startswith(b"-----BEGIN SABLE TPM SEALED PASSPHRASE-----"))
        if os.name != "nt":
            check("tpm file mode is 0600", (tpm_file.stat().st_mode & 0o777) == 0o600)

        # Encrypt to Alice and decrypt using the TPM-sealed passphrase.
        container = temp / "msg.sdr"
        result = run([sable, "encrypt", str(plain), "--to", str(temp / "alice.sdrpub"), "-o", str(container)])
        check("encrypt to Alice", result.returncode == 0, result.stderr)
        out = temp / "out-tpm.txt"
        result = run(
            [
                sable, "decrypt", str(container), "--key", str(alice),
                "--passphrase-file", str(tpm_file), "-o", str(out),
            ]
        )
        check(
            "decrypt with TPM-sealed passphrase",
            result.returncode == 0 and out.exists() and out.read_text(encoding="utf-8") == plain.read_text(encoding="utf-8"),
            result.stderr,
        )

        # Plain passphrase still works (sanity check).
        out_plain = temp / "out-plain.txt"
        result = run(
            [
                sable, "decrypt", str(container), "--key", str(alice),
                "--passphrase-file", str(pass_file), "-o", str(out_plain),
            ]
        )
        check("decrypt with plain passphrase", result.returncode == 0, result.stderr)

        # Tamper one base64 character in the payload: TPM unseal must fail.
        lines = raw.decode("utf-8").splitlines()
        payload_index = next(i for i, line in enumerate(lines) if line.startswith("payload: "))
        payload = lines[payload_index][len("payload: ") :]
        replacement = "B" if payload[0] != "B" else "C"
        lines[payload_index] = "payload: " + replacement + payload[1:]
        tampered = temp / "tampered.tpm"
        text_file(tampered, "\n".join(lines) + "\n")
        bad_out = temp / "tampered.out"
        result = run(
            [
                sable, "decrypt", str(container), "--key", str(alice),
                "--passphrase-file", str(tampered), "-o", str(bad_out),
            ]
        )
        check("tampered TPM file rejected", result.returncode != 0 and not bad_out.exists(), result.stdout + result.stderr)

        # A different identity must not open with Alice's TPM file.
        bob_pass = temp / "bob-pass.txt"
        text_file(bob_pass, "bob-test-passphrase-456\n")
        bob = temp / "bob.sdrk"
        result = run([sable, "keygen", "--out", str(bob), "--passphrase-file", str(bob_pass)])
        check("keygen Bob", result.returncode == 0, result.stderr)
        bob_container = temp / "bob.sdr"
        result = run([sable, "encrypt", str(plain), "--to", str(temp / "bob.sdrpub"), "-o", str(bob_container)])
        check("encrypt to Bob", result.returncode == 0, result.stderr)
        wrong_out = temp / "wrong.out"
        result = run(
            [
                sable, "decrypt", str(bob_container), "--key", str(bob),
                "--passphrase-file", str(tpm_file), "-o", str(wrong_out),
            ]
        )
        check("Alice TPM file does not open Bob's container", result.returncode != 0 and not wrong_out.exists(), result.stdout + result.stderr)

        # Rotation: use the TPM-sealed passphrase as the old passphrase, then re-seal.
        new_pass = temp / "new-pass.txt"
        text_file(new_pass, "tpm-test-new-passphrase-789\n")
        result = run(
            [
                sable, "passwd", "--key", str(alice),
                "--old-passphrase-file", str(tpm_file),
                "--new-passphrase-file", str(new_pass),
            ]
        )
        check("passwd accepts TPM-sealed old passphrase", result.returncode == 0, result.stderr)
        old_out = temp / "old-after-rotation.out"
        result = run(
            [
                sable, "decrypt", str(container), "--key", str(alice),
                "--passphrase-file", str(tpm_file), "-o", str(old_out),
            ]
        )
        check("old TPM file rejected after passwd", result.returncode != 0 and not old_out.exists(), result.stdout + result.stderr)
        resealed = temp / "alice.sdrk.tpm.new"
        result = run(
            [
                sable, "tpm-seal", "--key", str(alice),
                "--passphrase-file", str(new_pass), "-o", str(resealed),
            ]
        )
        check("re-seal after passwd", result.returncode == 0, result.stderr)
        new_out = temp / "new-after-rotation.out"
        result = run(
            [
                sable, "decrypt", str(container), "--key", str(alice),
                "--passphrase-file", str(resealed), "-o", str(new_out),
            ]
        )
        check(
            "decrypt with re-sealed TPM file",
            result.returncode == 0 and new_out.exists() and new_out.read_text(encoding="utf-8") == plain.read_text(encoding="utf-8"),
            result.stderr,
        )
    finally:
        if not args.keep:
            shutil.rmtree(temp, ignore_errors=True)

    print(f"tpm interop: failures={len(failures)}")
    for name in failures:
        print("FAILED", name)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
