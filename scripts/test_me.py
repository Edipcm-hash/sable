#!/usr/bin/env python3
"""Test Me: a small black-box smoke evaluation for a Sable release binary.

The script creates disposable test keys/files, never uses real secrets, and
checks the happy path plus a few negative cases. It is a starting point for
evaluators, not a security audit or a substitute for the Rust test suite.

Example (from the repository root):
    cargo build --release --locked --offline
    python scripts/test_me.py --binary target/release/sable.exe
"""

from __future__ import annotations

import argparse
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import time


class EvalError(RuntimeError):
    pass


TEST_ME_VERSION = 10
EXPECTED_VERSION = "1.9.0"
EXPECTED_VERSION_STATUS = "Format-Frozen, Unaudited"
VERIFY_KEYS = {"format_version", "signature_verified", "signer_fingerprint_hex", "signer_pinned"}
INSPECT_KEYS = {
    "version",
    "suite",
    "chunk_size",
    "file_id_hex",
    "recipients",
    "signature_present",
    "signature_verified",
}
RECIPIENT_KEYS = {"kind", "recipient_id_hex", "fingerprint_hex", "size_bytes"}
SIGNER_KEYS = {"kind", "fingerprint_hex", "size_bytes"}


def is_hex(value: object, length: int) -> bool:
    return (
        isinstance(value, str)
        and len(value) == length
        and all(char in "0123456789abcdef" for char in value)
    )


def find_default_binary(root: pathlib.Path) -> pathlib.Path:
    names = ("sable.exe", "sable") if os.name == "nt" else ("sable", "sable.exe")
    for profile in ("release", "debug"):
        for name in names:
            candidate = root / "target" / profile / name
            if candidate.is_file():
                return candidate
    raise EvalError("Sable binary not found; run `cargo build --release --locked --offline` or pass --binary")


class Harness:
    def __init__(self, binary: pathlib.Path, work: pathlib.Path, timeout: float) -> None:
        self.binary = binary
        self.work = work
        self.timeout = timeout
        self.checks = 0

    def run(self, *args: str, expect: int = 0) -> subprocess.CompletedProcess[str]:
        command = [str(self.binary), *args]
        try:
            result = subprocess.run(
                command,
                cwd=self.work,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=self.timeout,
            )
        except subprocess.TimeoutExpired as exc:
            raise EvalError(f"timeout after {self.timeout}s: {' '.join(command)}") from exc
        if result.returncode != expect:
            raise EvalError(
                "unexpected exit code for: "
                + " ".join(command)
                + f"\nexpected={expect} actual={result.returncode}\nSTDOUT:\n{result.stdout}\nSTDERR:\n{result.stderr}"
            )
        if expect != 0 and result.stdout.strip():
            raise EvalError(f"failed command wrote stdout: {' '.join(command)}\n{result.stdout}")
        if expect != 0 and not result.stderr.strip():
            raise EvalError(f"failed command wrote no stderr: {' '.join(command)}")
        self.checks += 1
        return result

    def check(self, condition: bool, label: str) -> None:
        if not condition:
            raise EvalError("check failed: " + label)
        self.checks += 1


def evaluate(binary: pathlib.Path, work: pathlib.Path, timeout: float) -> Harness:
    h = Harness(binary, work, timeout)
    passphrase = work / "passphrase.txt"
    passphrase.write_text("test-me-only-not-a-real-secret\n", encoding="utf-8")
    wrong_passphrase = work / "wrong-passphrase.txt"
    wrong_passphrase.write_text("wrong-test-passphrase\n", encoding="utf-8")
    if os.name != "nt":
        os.chmod(passphrase, 0o600)
        os.chmod(wrong_passphrase, 0o600)
    os.environ["SABLE_TRUST_STORE"] = str(work / "trusted-signers.tsv")

    help_result = h.run("--help")
    h.check(
        "Format-Frozen, Unaudited" in help_result.stdout,
        "help: Format-Frozen, Unaudited status warning",
    )
    version_result = h.run("--version")
    h.check(
        version_result.stdout.strip() == f"sable {EXPECTED_VERSION} ({EXPECTED_VERSION_STATUS})",
        f"version: sable {EXPECTED_VERSION} ({EXPECTED_VERSION_STATUS})",
    )
    for command_name in ("doctor", "quickstart"):
        h.check(
            command_name in help_result.stdout,
            f"help: {command_name} command is listed",
        )

    doctor_result = h.run("doctor", "--json")
    doctor = json.loads(doctor_result.stdout)
    h.check(doctor.get("ok") is True, "doctor --json reports ok")
    h.check(
        any(c.get("name") == "temp_dir" and c.get("ok") is True for c in doctor.get("checks", [])),
        "doctor checks a writable temp dir",
    )
    h.check(doctor.get("version") == EXPECTED_VERSION, "doctor reports expected version")
    h.check(
        doctor.get("status") == EXPECTED_VERSION_STATUS,
        "doctor reports expected status label",
    )
    doctor_pass = h.run("doctor", "--json", "--passphrase-file", str(passphrase))
    h.check(json.loads(doctor_pass.stdout).get("ok") is True, "doctor accepts a private passphrase file")
    doctor_human = h.run("doctor")
    h.check("Tüm kontroller geçti." in doctor_human.stdout, "doctor human output is green")
    quickstart_result = h.run("quickstart")
    h.check(
        "Quickstart tamamlandı" in quickstart_result.stdout,
        "quickstart reports successful full flow",
    )
    h.check(
        "Gönderen imzası doğrulandı" in quickstart_result.stdout,
        "quickstart verifies the sender signature",
    )
    h.check(
        not any(work.glob("quickstart*")),
        "quickstart leaves no quickstart files in the working directory",
    )
    for name in ("alice", "bob"):
        h.run(
            "keygen",
            "--out",
            f"{name}.sdrk",
            "--passphrase-file",
            str(passphrase),
            "--argon-mem-kib",
            "8192",
            "--argon-t",
            "1",
            "--argon-p",
            "1",
        )
        for suffix in (".sdrk", ".sdrpub", ".sigpub"):
            h.check((work / f"{name}{suffix}").is_file(), f"{name}{suffix} created")

    plaintext = bytes((i * 37 + 11) % 251 for i in range(70_000))
    (work / "plain.bin").write_bytes(plaintext)

    # Signed v2 container, 70,000 B crosses the 64 KiB chunk boundary.
    h.run(
        "encrypt",
        "plain.bin",
        "--to",
        "bob.sdrpub",
        "--sign",
        "alice.sdrk",
        "--passphrase-file",
        str(passphrase),
        "--output",
        "signed.sdr",
    )
    verified = h.run("verify", "signed.sdr", "--from", "alice.sigpub", "--json")
    verdict = json.loads(verified.stdout)
    h.check(
        set(verdict) == VERIFY_KEYS and verdict["signature_verified"] is True,
        "verify: exact keys and signature_verified",
    )
    h.check(verdict["signer_pinned"] is True, "verify: signer_pinned")
    h.check(verdict["format_version"] == 2, "verify: format_version 2")
    h.check(is_hex(verdict["signer_fingerprint_hex"], 64), "verify: signer fingerprint present")
    unpinned = json.loads(h.run("verify", "signed.sdr", "--json").stdout)
    h.check(
        set(unpinned) == VERIFY_KEYS
        and unpinned["signature_verified"] is True
        and unpinned["signer_pinned"] is False
        and is_hex(unpinned["signer_fingerprint_hex"], 64),
        "verify: unpinned JSON (signer_pinned false)",
    )
    fingerprint = verdict["signer_fingerprint_hex"]
    h.run("verify", "signed.sdr", "--trusted", "--json", expect=1)
    check0 = json.loads(h.run("trust", "check", "alice.sigpub", "--json").stdout)
    h.check(check0.get("trusted") is False, "trust: unknown signer is not trusted")
    h.run("trust", "add", "alice.sigpub", "--label", "Alice test")
    listed = json.loads(h.run("trust", "list", "--json").stdout)
    h.check(
        len(listed.get("trusted", [])) == 1
        and listed["trusted"][0].get("fingerprint_hex") == fingerprint
        and listed["trusted"][0].get("label") == "Alice test",
        "trust: add/list stores fingerprint and label",
    )
    check1 = json.loads(h.run("trust", "check", "alice.sigpub", "--json").stdout)
    h.check(
        check1.get("trusted") is True and check1.get("fingerprint_hex") == fingerprint,
        "trust: added signer is trusted",
    )
    trusted_verify = json.loads(
        h.run("verify", "signed.sdr", "--trusted", "--json").stdout
    )
    h.check(
        set(trusted_verify) == VERIFY_KEYS
        and trusted_verify["signature_verified"] is True
        and trusted_verify["signer_pinned"] is True
        and trusted_verify["signer_fingerprint_hex"] == fingerprint,
        "verify: --trusted checks the local trust store",
    )
    trusted_decrypt = json.loads(
        h.run(
            "decrypt",
            "signed.sdr",
            "--key",
            "bob.sdrk",
            "--passphrase-file",
            str(passphrase),
            "--trusted",
            "--json",
            "--output",
            "trusted-recovered.bin",
        ).stdout
    )
    h.check(
        trusted_decrypt.get("signature_verified") is True
        and trusted_decrypt.get("signer_pinned") is True
        and (work / "trusted-recovered.bin").read_bytes() == plaintext,
        "decrypt: --trusted verifies signer and round-trips",
    )
    h.run("trust", "remove", fingerprint)
    removed = json.loads(h.run("trust", "list", "--json").stdout)
    h.check(len(removed.get("trusted", [])) == 0, "trust: remove clears fingerprint")
    h.run("verify", "signed.sdr", "--trusted", "--json", expect=1)

    inspected = h.run("inspect", "signed.sdr", "--json")
    header = json.loads(inspected.stdout)
    h.check(set(header) == INSPECT_KEYS and header["version"] == 2, "inspect: exact keys and version 2")
    h.check(header["signature_present"] is True, "inspect: signature_present")
    h.check(
        header["signature_verified"] is None,
        "inspect: never claims verification (signature_verified is null)",
    )
    h.check(
        header["chunk_size"] == 65536 and is_hex(header["file_id_hex"], 32),
        "inspect: chunk size and file id",
    )
    h.check(
        len(header["recipients"]) == 1
        and set(header["recipients"][0]) == {"recipient_id_hex"}
        and is_hex(header["recipients"][0]["recipient_id_hex"], 32),
        "inspect: one recipient",
    )

    h.run(
        "decrypt",
        "signed.sdr",
        "--key",
        "bob.sdrk",
        "--passphrase-file",
        str(passphrase),
        "--from",
        "alice.sigpub",
        "--output",
        "recovered.bin",
    )
    h.check((work / "recovered.bin").read_bytes() == plaintext, "signed decrypt round-trip")

    # Negative cases: wrong recipient, wrong password, wrong pinned signer.
    h.run(
        "decrypt",
        "signed.sdr",
        "--key",
        "alice.sdrk",
        "--passphrase-file",
        str(passphrase),
        "--output",
        "wrong-recipient.bin",
        expect=1,
    )
    h.check(not (work / "wrong-recipient.bin").exists(), "wrong recipient leaves no output")
    h.run(
        "decrypt",
        "signed.sdr",
        "--key",
        "bob.sdrk",
        "--passphrase-file",
        str(wrong_passphrase),
        "--output",
        "wrong-password.bin",
        expect=1,
    )
    h.check(not (work / "wrong-password.bin").exists(), "wrong password leaves no output")
    h.run("verify", "signed.sdr", "--from", "bob.sigpub", expect=1)

    # Tamper with one ciphertext/body byte; both verification and decryption fail.
    tampered = bytearray((work / "signed.sdr").read_bytes())
    tampered[len(tampered) // 2] ^= 0x01
    (work / "tampered.sdr").write_bytes(tampered)
    h.run("verify", "tampered.sdr", "--from", "alice.sigpub", expect=1)
    h.run(
        "decrypt",
        "tampered.sdr",
        "--key",
        "bob.sdrk",
        "--passphrase-file",
        str(passphrase),
        "--output",
        "tampered-out.bin",
        expect=1,
    )
    h.check(not (work / "tampered-out.bin").exists(), "tampered decrypt leaves no output")

    # Unsigned v1 path: verify must reject it, decrypt must accept it.
    h.run("encrypt", "plain.bin", "--to", "bob.sdrpub", "--output", "unsigned.sdr")
    h.run("verify", "unsigned.sdr", expect=1)
    h.run("verify", "unsigned.sdr", "--json", expect=1)
    h.run(
        "decrypt",
        "unsigned.sdr",
        "--key",
        "bob.sdrk",
        "--passphrase-file",
        str(passphrase),
        "--output",
        "unsigned-recovered.bin",
    )
    h.check((work / "unsigned-recovered.bin").read_bytes() == plaintext, "unsigned decrypt round-trip")
    v1_header = json.loads(h.run("inspect", "unsigned.sdr", "--json").stdout)
    h.check(
        set(v1_header) == INSPECT_KEYS
        and v1_header["version"] == 1
        and v1_header["signature_present"] is False
        and v1_header["signature_verified"] is None
        and is_hex(v1_header["file_id_hex"], 32),
        "inspect v1: version 1 and no signature",
    )

    # Overwrite protection: an existing output needs --force.
    existing = work / "existing.bin"
    existing.write_bytes(b"do not overwrite")
    h.run(
        "decrypt",
        "unsigned.sdr",
        "--key",
        "bob.sdrk",
        "--passphrase-file",
        str(passphrase),
        "--output",
        "existing.bin",
        expect=1,
    )
    h.check(existing.read_bytes() == b"do not overwrite", "existing output preserved")
    existing_dir = work / "existing-dir"
    existing_dir.mkdir()
    sentinel = existing_dir / "keep.txt"
    sentinel.write_bytes(b"keep directory")
    h.run(
        "decrypt",
        "signed.sdr",
        "--key",
        "bob.sdrk",
        "--passphrase-file",
        str(passphrase),
        "--output",
        "existing-dir",
        "--force",
        expect=1,
    )
    backups = [p.name for p in work.iterdir() if ".sable-backup-" in p.name]
    h.check(
        existing_dir.is_dir() and sentinel.read_bytes() == b"keep directory" and not backups,
        "existing directory preserved even with --force",
    )

    # Missing input paths and JSON failures keep empty stdout / non-empty stderr.
    h.run("inspect", "missing.sdr", "--json", expect=1)
    h.run("identity", "missing.sdrpub", "--json", expect=1)

    # Public identity metadata.
    recipient = json.loads(h.run("identity", "alice.sdrpub", "--json").stdout)
    h.check(
        set(recipient) == RECIPIENT_KEYS
        and recipient["kind"] == "recipient"
        and is_hex(recipient["recipient_id_hex"], 32)
        and is_hex(recipient["fingerprint_hex"], 64),
        "identity: recipient keys, kind and hex fields",
    )
    h.check(recipient["size_bytes"] == 1216, "identity: recipient size")
    signer = json.loads(h.run("identity", "alice.sigpub", "--json").stdout)
    h.check(
        set(signer) == SIGNER_KEYS
        and signer["kind"] == "signer"
        and is_hex(signer["fingerprint_hex"], 64)
        and "recipient_id_hex" not in signer,
        "identity: signer keys, kind and hex fields",
    )
    h.check(signer["size_bytes"] == 1984, "identity: signer size")
    return h


def main() -> int:
    root = pathlib.Path(__file__).resolve().parents[1]
    parser = argparse.ArgumentParser(description="Sable Test Me black-box smoke evaluation")
    parser.add_argument("--binary", type=pathlib.Path, help="path to a built sable executable")
    parser.add_argument("--timeout", type=float, default=90.0, help="seconds per CLI command")
    parser.add_argument("--work-dir", type=pathlib.Path, help="parent directory for the disposable test files")
    parser.add_argument("--keep", action="store_true", help="keep the temporary test directory")
    args = parser.parse_args()

    binary = (args.binary or find_default_binary(root)).resolve()
    if not binary.is_file():
        print(f"ERROR: binary not found: {binary}", file=sys.stderr)
        return 2
    started = time.monotonic()
    if args.work_dir:
        parent_dir = args.work_dir.resolve()
        parent_dir.mkdir(parents=True, exist_ok=True)
    else:
        target_dir = root / "target"
        parent_dir = target_dir if target_dir.is_dir() else pathlib.Path(tempfile.gettempdir())
    work = pathlib.Path(tempfile.mkdtemp(prefix="sable-test-me-", dir=parent_dir))
    cleanup = not args.keep
    print(f"Sable Test Me v{TEST_ME_VERSION} smoke | binary: {binary}")
    print(f"Temporary synthetic-data directory: {work}")
    print("This is a functional smoke test, not an audit; never use real secrets here.")
    result = 1
    try:
        try:
            harness = evaluate(binary, work, args.timeout)
        except EvalError as exc:
            print(f"FAIL: {exc}", file=sys.stderr)
        except Exception as exc:
            print(f"ERROR: {type(exc).__name__}: {exc}", file=sys.stderr)
        else:
            elapsed = time.monotonic() - started
            print(f"PASS: {harness.checks} checks in {elapsed:.1f}s")
            result = 0
    finally:
        if cleanup:
            shutil.rmtree(work, ignore_errors=True)
        else:
            print(f"Kept for inspection: {work}")
    return result


if __name__ == "__main__":
    raise SystemExit(main())
