#!/usr/bin/env python3
"""Checked export/import helper for the local Sable signer trust store.

The store is a small TSV file of SHA-256 fingerprints and optional labels. Sable
itself reads and writes it; this script adds validation and safe transfer between
machines without changing the format.

Commands:
    python scripts/trust_store.py check [--store PATH]
    python scripts/trust_store.py export OUTPUT [--store PATH] [--force]
    python scripts/trust_store.py import INPUT [--store PATH] [--replace]
    python scripts/trust_store.py --self-test

Default store path follows Sable: SABLE_TRUST_STORE, otherwise
%APPDATA%\\sable\\trusted_signers.tsv on Windows or
$XDG_CONFIG_HOME/sable/trusted_signers.tsv / ~/.config/sable/trusted_signers.tsv
on Unix. Import merges by fingerprint (imported labels win); --replace replaces
the whole store. Both import and export validate every entry and write a
temporary file before replacing the destination. This tool only handles
fingerprints and labels; it never touches private keys.
"""

from __future__ import annotations

import argparse
import getpass
import os
import pathlib
import string
import subprocess
import sys
import tempfile

HEADER = "# Sable local trusted signer fingerprints (tab-separated)\n"


class StoreError(RuntimeError):
    pass


def default_store_path() -> pathlib.Path:
    env = os.environ.get("SABLE_TRUST_STORE")
    if env:
        return pathlib.Path(env)
    if os.name == "nt":
        appdata = os.environ.get("APPDATA")
        if appdata:
            return pathlib.Path(appdata) / "sable" / "trusted_signers.tsv"
    else:
        xdg = os.environ.get("XDG_CONFIG_HOME")
        if xdg:
            return pathlib.Path(xdg) / "sable" / "trusted_signers.tsv"
        home = pathlib.Path.home()
        if home:
            return home / ".config" / "sable" / "trusted_signers.tsv"
    raise StoreError("SABLE_TRUST_STORE is not set and the store path cannot be resolved")


def parse_store(text: str, source: str = "store") -> dict[str, str]:
    entries: dict[str, str] = {}
    for lineno, raw in enumerate(text.splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if "\t" in line:
            fingerprint, label = line.split("\t", 1)
        else:
            fingerprint, label = line, ""
        fingerprint = fingerprint.strip().lower()
        label = label.strip()
        if len(fingerprint) != 64 or any(c not in string.hexdigits for c in fingerprint):
            raise StoreError(f"{source}:{lineno}: invalid fingerprint")
        if "\t" in label or any(ord(c) < 32 for c in label):
            raise StoreError(f"{source}:{lineno}: invalid label character")
        if fingerprint in entries:
            raise StoreError(f"{source}:{lineno}: duplicate fingerprint")
        entries[fingerprint] = label
    return entries


def read_store(path: pathlib.Path) -> dict[str, str]:
    if not path.exists():
        return {}
    try:
        return parse_store(path.read_text(encoding="utf-8"), str(path))
    except (OSError, UnicodeError) as exc:
        raise StoreError(f"cannot read {path}: {exc}") from exc


def format_store(entries: dict[str, str]) -> str:
    lines = [HEADER]
    for fingerprint in sorted(entries):
        label = entries[fingerprint].replace("\r", " ").replace("\n", " ").strip()
        lines.append(f"{fingerprint}\t{label}\n" if label else f"{fingerprint}\n")
    return "".join(lines)


def harden(path: pathlib.Path) -> None:
    if os.name != "nt":
        os.chmod(path, 0o600)
        return
    user = getpass.getuser()
    try:
        result = subprocess.run(
            ["icacls", str(path), "/inheritance:r", "/grant:r", f"{user}:F"],
            capture_output=True,
            text=True,
        )
    except OSError as exc:
        print(f"warning: could not run icacls for {path}: {exc}", file=sys.stderr)
        return
    if result.returncode != 0:
        print(f"warning: could not restrict ACL on {path}; check it manually", file=sys.stderr)


def write_store(path: pathlib.Path, entries: dict[str, str]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, temp_name = tempfile.mkstemp(prefix=".trust-store-", suffix=".tmp", dir=str(path.parent))
    temp = pathlib.Path(temp_name)
    try:
        with os.fdopen(fd, "w", encoding="utf-8", newline="\n") as handle:
            handle.write(format_store(entries))
            handle.flush()
            os.fsync(handle.fileno())
        harden(temp)
        os.replace(temp, path)
        harden(path)
    finally:
        if temp.exists():
            temp.unlink()


def cmd_check(args: argparse.Namespace) -> int:
    path = pathlib.Path(args.store) if args.store else default_store_path()
    entries = read_store(path)
    print(f"trust store OK: {len(entries)} entries ({path})")
    return 0


def cmd_export(args: argparse.Namespace) -> int:
    source = pathlib.Path(args.store) if args.store else default_store_path()
    destination = pathlib.Path(args.output)
    if destination.exists() and not args.force:
        raise StoreError(f"refusing to overwrite {destination}; pass --force")
    entries = read_store(source)
    write_store(destination, entries)
    print(f"exported {len(entries)} entries to {destination}")
    return 0


def cmd_import(args: argparse.Namespace) -> int:
    target = pathlib.Path(args.store) if args.store else default_store_path()
    incoming = read_store(pathlib.Path(args.input))
    existing = {} if args.replace else read_store(target)
    merged = dict(existing)
    merged.update(incoming)
    write_store(target, merged)
    added = len(set(incoming) - set(existing))
    updated = len(set(incoming) & set(existing))
    kept = len(set(existing) - set(incoming)) if not args.replace else 0
    print(
        f"imported {len(incoming)} entries into {target}: "
        f"{added} added, {updated} updated, {kept} kept"
    )
    return 0


def self_test() -> int:
    sample_a = "a" * 64
    sample_b = "b" * 64
    sample_c = "c" * 64
    with tempfile.TemporaryDirectory(prefix="trust-store-test-") as tmp:
        root = pathlib.Path(tmp)
        source = root / "source.tsv"
        exported = root / "exported.tsv"
        target = root / "target.tsv"
        source.write_text(
            HEADER + f"{sample_a}\tAlice\n{sample_b}\tBob\n", encoding="utf-8", newline="\n"
        )
        assert parse_store(source.read_text(encoding="utf-8")) == {
            sample_a: "Alice",
            sample_b: "Bob",
        }
        write_store(exported, read_store(source))
        assert exported.read_text(encoding="utf-8") == format_store(read_store(source))
        target.write_text(HEADER + f"{sample_b}\tOld Bob\n{sample_c}\tCarol\n", encoding="utf-8", newline="\n")
        merged = read_store(target)
        merged.update(read_store(exported))
        write_store(target, merged)
        result = read_store(target)
        assert result == {sample_a: "Alice", sample_b: "Bob", sample_c: "Carol"}
        for bad in ["xyz\n", "a" * 63 + "\n", f"{sample_a}\tA\n{sample_a}\tB\n"]:
            try:
                parse_store(bad)
            except StoreError:
                pass
            else:
                raise AssertionError(f"invalid store accepted: {bad!r}")
    print("trust_store self-test OK")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true", help="run the in-memory self-test")
    sub = parser.add_subparsers(dest="command")

    check = sub.add_parser("check", help="validate the store")
    check.add_argument("--store")
    check.set_defaults(func=cmd_check)

    export = sub.add_parser("export", help="copy the validated store to a file")
    export.add_argument("output")
    export.add_argument("--store")
    export.add_argument("--force", action="store_true")
    export.set_defaults(func=cmd_export)

    imp = sub.add_parser("import", help="merge a validated store into the local store")
    imp.add_argument("input")
    imp.add_argument("--store")
    imp.add_argument("--replace", action="store_true", help="replace instead of merging")
    imp.set_defaults(func=cmd_import)

    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not getattr(args, "func", None):
        parser.print_help()
        return 2
    try:
        return args.func(args)
    except StoreError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
