#!/usr/bin/env python3
"""Assisted file conversion between Sable and age 1.4.

Sable and age do not share a wire format. This helper converts one file at a time
by decrypting to a private temporary plaintext file and re-encrypting it with the
other tool. It is convenience packaging, not native age compatibility, not a
streaming bridge and not a substitute for a format specification.

Requirements:
    - Sable CLI on PATH (or --sable PATH), v2.0 or compatible.
    - age 1.4 CLI on PATH (or --age PATH).

Examples:
    python scripts/interop_age.py sable-to-age --input secret.sable \\
        --sable-key alice.sdrk --passphrase-file alice.pass \\
        --age-recipient age1pq1... --output secret.age

    python scripts/interop_age.py age-to-sable --input secret.age \\
        --age-identity age-key.txt --sable-recipient bob.sdrpub \\
        --output secret.sable

The temporary plaintext lives in the OS temporary directory for the duration of
the command and is removed on success or failure. A crash or forced kill can leave
it behind; choose a machine and temp directory appropriate for the data. The
output refuses to overwrite an existing file.

Only age 1.4 (C2SP age) is targeted. OpenPGP/RFC 9980 is not handled by this tool.
"""

from __future__ import annotations

import argparse
import os
import pathlib
import subprocess
import sys
import tempfile


class InteropError(RuntimeError):
    pass


def require_file(path: str, flag: str) -> pathlib.Path:
    candidate = pathlib.Path(path)
    if not candidate.is_file():
        raise InteropError(f"{flag}: file not found: {candidate}")
    return candidate


def require_output(path: str, input_path: pathlib.Path) -> pathlib.Path:
    output = pathlib.Path(path)
    if output.resolve() == input_path.resolve():
        raise InteropError("--output must differ from --input")
    if output.exists():
        raise InteropError(f"output already exists (not overwritten): {output}")
    output.parent.mkdir(parents=True, exist_ok=True)
    return output


def run(command: list[str], label: str, env: dict[str, str] | None = None) -> None:
    try:
        result = subprocess.run(command, capture_output=True, text=True, env=env)
    except OSError as exc:
        raise InteropError(f"could not run {label}: {exc}") from exc
    if result.returncode != 0:
        detail = (result.stderr or result.stdout).strip()
        raise InteropError(f"{label} failed (exit {result.returncode}): {detail}")


def private_temp_dir(base: str | None) -> tempfile.TemporaryDirectory[str]:
    if base:
        pathlib.Path(base).mkdir(parents=True, exist_ok=True)
    directory = tempfile.TemporaryDirectory(prefix="sable-interop-", dir=base)
    if os.name != "nt":
        try:
            os.chmod(directory.name, 0o700)
        except OSError:
            pass
    return directory


def child_env(directory: str) -> dict[str, str]:
    env = os.environ.copy()
    env["TEMP"] = directory
    env["TMP"] = directory
    env["TMPDIR"] = directory
    return env


def sable_to_age(args: argparse.Namespace) -> int:
    source = require_file(args.input, "--input")
    key = require_file(args.sable_key, "--sable-key")
    recipient = args.age_recipient.strip()
    if not recipient:
        raise InteropError("--age-recipient must not be empty")
    output = require_output(args.output, source)
    with private_temp_dir(args.temp_dir) as temporary:
        plain = pathlib.Path(temporary) / "plaintext.bin"
        env = child_env(temporary)
        decrypt = [args.sable, "decrypt", str(source), "--key", str(key), "--output", str(plain)]
        if args.passphrase_file:
            decrypt += ["--passphrase-file", str(require_file(args.passphrase_file, "--passphrase-file"))]
        run(decrypt, "sable decrypt", env)
        run([args.age, "-r", recipient, "-o", str(output), str(plain)], "age encrypt", env)
    print(f"wrote {output} (Sable -> age 1.4 conversion)")
    return 0


def age_to_sable(args: argparse.Namespace) -> int:
    source = require_file(args.input, "--input")
    identity = require_file(args.age_identity, "--age-identity")
    recipient = require_file(args.sable_recipient, "--sable-recipient")
    output = require_output(args.output, source)
    with private_temp_dir(args.temp_dir) as temporary:
        plain = pathlib.Path(temporary) / "plaintext.bin"
        env = child_env(temporary)
        run([args.age, "-d", "-i", str(identity), "-o", str(plain), str(source)], "age decrypt", env)
        run(
            [args.sable, "encrypt", str(plain), "--to", str(recipient), "--output", str(output)],
            "sable encrypt",
            env,
        )
    print(f"wrote {output} (age 1.4 -> Sable conversion)")
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--sable", default="sable", help="Sable CLI path (default: sable)")
    parser.add_argument("--age", default="age", help="age CLI path (default: age)")
    parser.add_argument("--temp-dir", help="writable directory for temporary plaintext")
    sub = parser.add_subparsers(dest="command", required=True)

    to_age = sub.add_parser("sable-to-age", help="decrypt a Sable file and encrypt it with age")
    to_age.add_argument("--input", required=True)
    to_age.add_argument("--sable-key", required=True)
    to_age.add_argument("--passphrase-file")
    to_age.add_argument("--age-recipient", required=True)
    to_age.add_argument("--output", required=True)
    to_age.set_defaults(func=sable_to_age)

    to_sable = sub.add_parser("age-to-sable", help="decrypt an age file and encrypt it with Sable")
    to_sable.add_argument("--input", required=True)
    to_sable.add_argument("--age-identity", required=True)
    to_sable.add_argument("--sable-recipient", required=True)
    to_sable.add_argument("--output", required=True)
    to_sable.set_defaults(func=age_to_sable)
    return parser


def main() -> int:
    parser = build_parser()
    args = parser.parse_args()
    try:
        return args.func(args)
    except InteropError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
