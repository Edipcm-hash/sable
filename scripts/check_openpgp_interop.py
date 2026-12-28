#!/usr/bin/env python3
"""Optional OpenPGP interoperability check against a local GnuPG installation.

Sable's OpenPGP bridge (`sable openpgp-encrypt` / `openpgp-decrypt`) is tested
against real GnuPG in both directions: boundary sizes, multiple recipients,
passphrase-protected secret keys, armored messages, ZIP/ZLIB/BZIP2/none
compression, signed+encrypted messages (optional embedded verification via
`--verify-key`, correct/wrong certificate, unsigned message), standalone verification
of detached/signed-only/clearsigned messages via `openpgp-verify`, password-based
(symmetric) messages in both directions, and tamper/wrong-key rejection.
Sable-generated detached, clearsigned and signed-only messages are also
verified by GnuPG, including a passphrase-protected key and an RSA key.
Signed+encrypted messages produced by Sable (`openpgp-encrypt --sign-key`) are
decrypted and signature-verified by GnuPG, including a protected signing key.
Password-based messages (`openpgp-encrypt --symmetric`) are tested unsigned and
signed, including Sable -> GnuPG signature verification and GnuPG -> Sable embedded
signature verification.

The test creates throwaway keys in an isolated GnuPG home under `--work-dir`
and removes them afterwards. It needs `gpg` (and `gpgconf`, normally shipped
together) on PATH or via `--gpg`. If GnuPG is not available the script prints a
SKIP message and exits 0, so it can be a non-blocking environment probe; pass
`--require-gpg` to make a missing GnuPG a failure instead.

Usage:
    python scripts/check_openpgp_interop.py --sable target/debug/sable.exe
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def find_gpg(explicit: str | None) -> str | None:
    if explicit:
        return explicit if Path(explicit).exists() or shutil.which(explicit) else None
    return shutil.which("gpg") or shutil.which("gpg2")


def gpg_home_arg(path: Path, gpg_path: str) -> str:
    """MSYS/Git gpg on Windows needs a POSIX path for --homedir."""
    if os.name == "nt":
        lower = gpg_path.lower()
        if "msys" in lower or "git" in lower:
            posix = path.as_posix()
            if len(posix) >= 3 and posix[1] == ":":
                return f"/{posix[0].lower()}{posix[2:]}"
    return str(path)


def run(args: list[str], **kwargs):
    return subprocess.run(
        args, capture_output=True, encoding="utf-8", errors="replace", timeout=300, **kwargs
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    default_sable = (
        ROOT / "target" / "debug" / ("sable.exe" if os.name == "nt" else "sable")
    )
    parser.add_argument("--sable", default=str(default_sable), help="sable binary")
    parser.add_argument("--gpg", default=None, help="gpg binary (default: from PATH)")
    parser.add_argument(
        "--work-dir", default=str(ROOT / "target" / "openpgp-interop"), help="working directory"
    )
    parser.add_argument("--keep", action="store_true", help="keep keys and artifacts")
    parser.add_argument(
        "--require-gpg", action="store_true", help="fail if GnuPG is not available"
    )
    args = parser.parse_args()

    gpg = find_gpg(args.gpg)
    if not gpg:
        message = "SKIP: gpg not found; OpenPGP interoperability was not exercised."
        print(message)
        return 2 if args.require_gpg else 0
    sable = str(Path(args.sable).resolve())
    if not Path(sable).is_file():
        print(f"binary not found: {sable}", file=sys.stderr)
        return 2

    work_root = Path(args.work_dir).resolve()
    work_root.mkdir(parents=True, exist_ok=True)
    temp = Path(tempfile.mkdtemp(prefix="run-", dir=work_root))
    gpg_home = temp / "gnupg"
    gpg_home.mkdir()
    gpg_home_value = gpg_home_arg(gpg_home, gpg)
    clean_env = os.environ.copy()
    clean_env.pop("GNUPGHOME", None)

    failures: list[str] = []

    def check(name: str, cond: bool, detail: str = "") -> None:
        print(("PASS " if cond else "FAIL ") + name + (f" :: {str(detail)[:240]}" if not cond else ""))
        if not cond:
            failures.append(name)

    def gpg_run(extra: list[str]):
        return run([gpg, "--homedir", gpg_home_value, "--batch", "--yes", "--no-tty", *extra], env=clean_env)

    key_batches = {
        "alice": """Key-Type: eddsa
Key-Curve: ed25519
Key-Usage: sign,cert
Subkey-Type: ecdh
Subkey-Curve: cv25519
Subkey-Usage: encrypt
Name-Real: Sable GPG Test
Name-Email: sable-gpg@example.invalid
Expire-Date: 1y
%no-protection
%commit
""",
        "bob": """Key-Type: eddsa
Key-Curve: ed25519
Key-Usage: sign,cert
Subkey-Type: ecdh
Subkey-Curve: cv25519
Subkey-Usage: encrypt
Name-Real: Bob PGP
Name-Email: bob@example.invalid
Expire-Date: 1y
%no-protection
%commit
""",
        "charlie": """Key-Type: eddsa
Key-Curve: ed25519
Key-Usage: sign,cert
Subkey-Type: ecdh
Subkey-Curve: cv25519
Subkey-Usage: encrypt
Name-Real: Charlie PGP
Name-Email: charlie@example.invalid
Expire-Date: 1y
Passphrase: test-pass-123
%commit
""",
        "rsa": """Key-Type: RSA
Key-Length: 2048
Key-Usage: sign,cert
Subkey-Type: RSA
Subkey-Length: 2048
Subkey-Usage: encrypt
Name-Real: RSA PGP
Name-Email: rsa@example.invalid
Expire-Date: 1y
%no-protection
%commit
""",
    }
    try:
        version = run([gpg, "--version"], env=clean_env)
        print("GnuPG:", (version.stdout or "").splitlines()[0] if version.stdout else "unknown")

        for label, batch in key_batches.items():
            batch_path = temp / f"{label}.batch"
            batch_path.write_text(batch, encoding="ascii")
            extra = ["--gen-key", str(batch_path)]
            if label == "charlie":
                extra = ["--pinentry-mode", "loopback", "--passphrase", "test-pass-123", *extra]
            result = gpg_run(extra)
            check(f"gpg key generation {label}", result.returncode == 0, result.stderr)

        def export_key(kind: str, uid: str, target: Path, passphrase: str = "") -> None:
            extra = ["--armor", f"--export{kind}", uid]
            if passphrase:
                extra = ["--pinentry-mode", "loopback", "--passphrase", passphrase, *extra]
            block = "PRIVATE KEY BLOCK" if kind == "-secret-keys" else "PUBLIC KEY BLOCK"
            begin = f"-----BEGIN PGP {block}-----"
            end = f"-----END PGP {block}-----"
            # GnuPG 2.4.8 on a fresh agent occasionally returned a public or
            # truncated export immediately after key generation. Retry until the
            # file is a complete single armor block of the requested kind.
            for attempt in range(3):
                result = gpg_run(extra)
                data = result.stdout.encode("utf-8")
                target.write_bytes(data)
                text = result.stdout
                complete = (
                    result.returncode == 0
                    and len(data) > 100
                    and text.count("-----BEGIN PGP ") == 1
                    and begin in text
                    and end in text
                )
                if complete:
                    break
                if attempt < 2:
                    time.sleep(1.0)
            check(
                f"gpg export {target.name}",
                complete,
                result.stderr,
            )

        export_key("-secret-keys", "sable-gpg@example.invalid", temp / "alice.sec.asc")
        export_key("", "sable-gpg@example.invalid", temp / "alice.pub.asc")
        export_key("-secret-keys", "bob@example.invalid", temp / "bob.sec.asc")
        export_key("", "bob@example.invalid", temp / "bob.pub.asc")
        export_key("-secret-keys", "charlie@example.invalid", temp / "charlie.sec.asc", "test-pass-123")
        export_key("", "charlie@example.invalid", temp / "charlie.pub.asc", "test-pass-123")
        export_key("-secret-keys", "rsa@example.invalid", temp / "rsa.sec.asc")
        export_key("", "rsa@example.invalid", temp / "rsa.pub.asc")

        alice_pub, alice_sec = str(temp / "alice.pub.asc"), str(temp / "alice.sec.asc")
        bob_pub, bob_sec = str(temp / "bob.pub.asc"), str(temp / "bob.sec.asc")
        charlie_pub, charlie_sec = str(temp / "charlie.pub.asc"), str(temp / "charlie.sec.asc")
        rsa_pub, rsa_sec = str(temp / "rsa.pub.asc"), str(temp / "rsa.sec.asc")

        def gpg_encrypt(plain: Path, target: Path, recipients=("sable-gpg@example.invalid",), extra=None, armor=False):
            cmd = [gpg, "--homedir", gpg_home_value, "--batch", "--yes", "--no-tty", "--trust-model", "always", "--encrypt"]
            if armor:
                cmd.append("--armor")
            for recipient in recipients:
                cmd += ["--recipient", recipient]
            if extra:
                cmd += extra
            cmd += ["--output", str(target), str(plain)]
            return run(cmd, env=clean_env)

        def gpg_decrypt(path: Path, target: Path, passphrase: str = ""):
            cmd = [
                gpg, "--homedir", gpg_home_value, "--batch", "--yes", "--no-tty",
                "--pinentry-mode", "loopback", "--passphrase", passphrase,
                "--output", str(target), "--decrypt", str(path),
            ]
            return run(cmd, env=clean_env)

        # 1. Boundary sizes, both directions.
        for size in [0, 1, 65535, 65536, 65537, 131077]:
            data = bytes((i * 29 + 7) % 256 for i in range(size))
            plain = temp / f"plain-{size}.bin"
            plain.write_bytes(data)
            enc = temp / f"sable-{size}.gpg"
            result = run([sable, "openpgp-encrypt", str(plain), "--recipient", alice_pub, "-o", str(enc)])
            dec = temp / f"gpg-dec-{size}.bin"
            gresult = gpg_decrypt(enc, dec)
            check(f"sable->gpg size {size}", result.returncode == 0 and gresult.returncode == 0 and dec.exists() and dec.read_bytes() == data, result.stderr + gresult.stderr)
            genc = temp / f"gpg-{size}.gpg"
            gresult = gpg_encrypt(plain, genc)
            sdec = temp / f"sable-dec-{size}.bin"
            result = run([sable, "openpgp-decrypt", str(genc), "--key", alice_sec, "-o", str(sdec)])
            check(f"gpg->sable size {size}", gresult.returncode == 0 and result.returncode == 0 and sdec.exists() and sdec.read_bytes() == data, gresult.stderr + result.stderr)

        # 1b. RSA-2048 certificate (primary + encryption subkey), both directions.
        rsa_data = b"RSA OpenPGP interop payload" * 1000
        rsa_plain = temp / "rsa-plain.bin"
        rsa_plain.write_bytes(rsa_data)
        rsa_enc = temp / "rsa-sable.gpg"
        result = run([sable, "openpgp-encrypt", str(rsa_plain), "--recipient", rsa_pub, "-o", str(rsa_enc)])
        rsa_dec = temp / "rsa-gpg-dec.bin"
        gresult = gpg_decrypt(rsa_enc, rsa_dec)
        check("sable -> gpg RSA-2048", result.returncode == 0 and gresult.returncode == 0 and rsa_dec.exists() and rsa_dec.read_bytes() == rsa_data, result.stderr + gresult.stderr)
        rsa_genc = temp / "rsa-gpg.gpg"
        gresult = gpg_encrypt(rsa_plain, rsa_genc, recipients=("rsa@example.invalid",))
        rsa_sdec = temp / "rsa-sable-dec.bin"
        result = run([sable, "openpgp-decrypt", str(rsa_genc), "--key", rsa_sec, "-o", str(rsa_sdec)])
        check("gpg RSA-2048 -> sable", gresult.returncode == 0 and result.returncode == 0 and rsa_sdec.exists() and rsa_sdec.read_bytes() == rsa_data, gresult.stderr + result.stderr)

        # 2. Multiple recipients and multiple identity files.
        data = b"multiple recipients openpgp" * 500
        plain = temp / "multi.bin"
        plain.write_bytes(data)
        enc = temp / "multi-sable.gpg"
        result = run([sable, "openpgp-encrypt", str(plain), "--recipient", alice_pub, "--recipient", bob_pub, "-o", str(enc)])
        for label, sec in [("alice", alice_sec), ("bob", bob_sec)]:
            gdec = temp / f"multi-gpg-{label}.out"
            gresult = gpg_decrypt(enc, gdec)
            check(f"sable multi -> gpg {label}", result.returncode == 0 and gresult.returncode == 0 and gdec.exists() and gdec.read_bytes() == data, gresult.stderr)
        bob_only = temp / "bob-only.gpg"
        gresult = gpg_encrypt(plain, bob_only, recipients=("bob@example.invalid",))
        both = temp / "bob-only-both.bin"
        result = run([sable, "openpgp-decrypt", str(bob_only), "--key", alice_sec, "--key", bob_sec, "-o", str(both)])
        check("sable tries multiple keys (wrong key first)", gresult.returncode == 0 and result.returncode == 0 and both.exists() and both.read_bytes() == data, result.stderr)

        # 3. Passphrase-protected secret key.
        plain = temp / "charlie.bin"
        plain.write_bytes(data)
        enc = temp / "charlie-sable.gpg"
        result = run([sable, "openpgp-encrypt", str(plain), "--recipient", charlie_pub, "-o", str(enc)])
        gdec = temp / "charlie-gpg.out"
        gresult = gpg_decrypt(enc, gdec, "test-pass-123")
        check("sable -> gpg passphrase-protected key", result.returncode == 0 and gresult.returncode == 0 and gdec.exists() and gdec.read_bytes() == data, gresult.stderr)
        genc = temp / "charlie-gpg.gpg"
        gresult = gpg_encrypt(plain, genc, recipients=("charlie@example.invalid",))
        pass_file = temp / "charlie-pass.txt"
        pass_file.write_text("test-pass-123\n", encoding="ascii")
        wrong_file = temp / "charlie-wrong.txt"
        wrong_file.write_text("wrong-pass\n", encoding="ascii")
        if os.name != "nt":
            pass_file.chmod(0o600)
            wrong_file.chmod(0o600)
        sdec = temp / "charlie-sable.out"
        result = run([sable, "openpgp-decrypt", str(genc), "--key", charlie_sec, "--passphrase-file", str(pass_file), "-o", str(sdec)])
        check("gpg -> sable passphrase-protected key", gresult.returncode == 0 and result.returncode == 0 and sdec.exists() and sdec.read_bytes() == data, result.stderr)
        bad_out = temp / "charlie-wrong.out"
        result = run([sable, "openpgp-decrypt", str(genc), "--key", charlie_sec, "--passphrase-file", str(wrong_file), "-o", str(bad_out)])
        check("sable wrong key passphrase rejected", result.returncode != 0 and not bad_out.exists(), result.stdout + result.stderr)
        none_out = temp / "charlie-nopass.out"
        result = run([sable, "openpgp-decrypt", str(genc), "--key", charlie_sec, "-o", str(none_out)])
        check("sable missing key passphrase rejected", result.returncode != 0 and not none_out.exists(), result.stdout + result.stderr)

        # 4. Compression algorithms and ASCII armor from GnuPG.
        for algo in ["ZIP", "ZLIB", "BZIP2", "none"]:
            genc = temp / f"comp-{algo}.gpg"
            gresult = gpg_encrypt(plain, genc, extra=["--compress-algo", algo])
            sdec = temp / f"comp-{algo}.out"
            result = run([sable, "openpgp-decrypt", str(genc), "--key", alice_sec, "-o", str(sdec)])
            check(f"gpg compression {algo} -> sable", gresult.returncode == 0 and result.returncode == 0 and sdec.exists() and sdec.read_bytes() == data, gresult.stderr + result.stderr)
        armored = temp / "gpg-armored.asc"
        gresult = gpg_encrypt(plain, armored, armor=True)
        sdec = temp / "gpg-armored.out"
        result = run([sable, "openpgp-decrypt", str(armored), "--key", alice_sec, "-o", str(sdec)])
        check("gpg armored -> sable", gresult.returncode == 0 and result.returncode == 0 and sdec.exists() and sdec.read_bytes() == data, gresult.stderr + result.stderr)
        sable_armored = temp / "sable-armored.asc"
        result = run([sable, "openpgp-encrypt", str(plain), "--recipient", alice_pub, "--armor", "-o", str(sable_armored)])
        gdec = temp / "sable-armored.out"
        gresult = gpg_decrypt(sable_armored, gdec)
        check("sable armored -> gpg", result.returncode == 0 and gresult.returncode == 0 and sable_armored.read_bytes().startswith(b"-----BEGIN PGP MESSAGE-----") and gdec.exists() and gdec.read_bytes() == data, gresult.stderr)

        # 5. Signed+encrypted: without --verify-key Sable decrypts but warns; with
        # --verify-key it must verify against the supplied certificate only.
        signed = temp / "signed.gpg"
        gresult = run(
            [
                gpg, "--homedir", gpg_home_value, "--batch", "--yes", "--no-tty", "--trust-model", "always",
                "--pinentry-mode", "loopback", "--passphrase", "", "--sign", "--encrypt",
                "--recipient", "sable-gpg@example.invalid", "--output", str(signed), str(plain),
            ],
            env=clean_env,
        )
        sdec = temp / "signed.out"
        result = run([sable, "openpgp-decrypt", str(signed), "--key", alice_sec, "-o", str(sdec)])
        check("gpg signed+encrypted -> sable decrypts", gresult.returncode == 0 and result.returncode == 0 and sdec.exists() and sdec.read_bytes() == data, gresult.stderr + result.stderr)
        check("sable warns when --verify-key is absent", "DOĞRULANMADI" in result.stdout, result.stdout[:300])
        verified = temp / "signed-verified.out"
        result = run(
            [
                sable, "openpgp-decrypt", str(signed), "--key", alice_sec,
                "--verify-key", alice_pub, "-o", str(verified),
            ]
        )
        check(
            "sable verifies embedded signature with supplied certificate",
            result.returncode == 0
            and verified.exists()
            and verified.read_bytes() == data
            and "imzası doğrulandı" in result.stdout,
            result.stdout + result.stderr,
        )
        wrong_verified = temp / "signed-wrong-verify.out"
        result = run(
            [
                sable, "openpgp-decrypt", str(signed), "--key", alice_sec,
                "--verify-key", bob_pub, "-o", str(wrong_verified),
            ]
        )
        check(
            "wrong verification certificate rejected with no output",
            result.returncode != 0 and not wrong_verified.exists(),
            result.stdout + result.stderr,
        )
        unsigned = temp / "unsigned.gpg"
        gresult = gpg_encrypt(plain, unsigned)
        unsigned_out = temp / "unsigned-verified.out"
        result = run(
            [
                sable, "openpgp-decrypt", str(unsigned), "--key", alice_sec,
                "--verify-key", alice_pub, "-o", str(unsigned_out),
            ]
        )
        check(
            "unsigned message rejected when --verify-key is required",
            gresult.returncode == 0 and result.returncode != 0 and not unsigned_out.exists(),
            result.stdout + result.stderr,
        )

        # 5b. Standalone openpgp-verify: detached, signed-only and clearsigned.
        verify_text = temp / "message.txt"
        verify_text.write_text("OpenPGP standalone verification test\nSecond line.\n", encoding="utf-8")

        def gpg_sign(extra: list[str], target: Path, source: Path):
            cmd = [
                gpg, "--homedir", gpg_home_value, "--batch", "--yes", "--no-tty",
                "--pinentry-mode", "loopback", "--passphrase", "",
                "--local-user", "sable-gpg@example.invalid", "--armor", *extra,
                "--output", str(target), str(source),
            ]
            return run(cmd, env=clean_env)

        detached_sig = temp / "message.txt.sig.asc"
        gresult = gpg_sign(["--detach-sign"], detached_sig, verify_text)
        result = run(
            [
                sable, "openpgp-verify", str(verify_text), "--key", alice_pub,
                "--signature", str(detached_sig),
            ]
        )
        check(
            "detached signature verified with supplied certificate",
            gresult.returncode == 0 and result.returncode == 0 and "doğrulandı" in result.stdout,
            result.stdout + result.stderr,
        )
        result = run(
            [
                sable, "openpgp-verify", str(verify_text), "--key", bob_pub,
                "--signature", str(detached_sig),
            ]
        )
        check("detached signature with wrong certificate rejected", result.returncode != 0, result.stdout + result.stderr)
        tampered_text = temp / "message-tampered.txt"
        tampered_text.write_text("OpenPGP standalone verification test\nSecond line!\n", encoding="utf-8")
        result = run(
            [
                sable, "openpgp-verify", str(tampered_text), "--key", alice_pub,
                "--signature", str(detached_sig),
            ]
        )
        check("detached signature over tampered data rejected", result.returncode != 0, result.stdout + result.stderr)

        signed_only = temp / "signed-only.asc"
        gresult = gpg_sign(["--sign"], signed_only, verify_text)
        signed_out = temp / "signed-only.out"
        result = run([sable, "openpgp-verify", str(signed_only), "--key", alice_pub, "-o", str(signed_out)])
        check(
            "signed-only message verified and plaintext written",
            gresult.returncode == 0
            and result.returncode == 0
            and signed_out.exists()
            and signed_out.read_bytes() == verify_text.read_bytes(),
            result.stdout + result.stderr,
        )
        wrong_signed = temp / "signed-only-wrong.out"
        result = run([sable, "openpgp-verify", str(signed_only), "--key", bob_pub, "-o", str(wrong_signed)])
        check(
            "signed-only message with wrong certificate rejected with no output",
            result.returncode != 0 and not wrong_signed.exists(),
            result.stdout + result.stderr,
        )

        clearsigned = temp / "clearsigned.asc"
        gresult = gpg_sign(["--clearsign"], clearsigned, verify_text)
        result = run([sable, "openpgp-verify", str(clearsigned), "--key", alice_pub])
        check(
            "clearsigned message verified with supplied certificate",
            gresult.returncode == 0 and result.returncode == 0 and "doğrulandı" in result.stdout,
            result.stdout + result.stderr,
        )
        result = run([sable, "openpgp-verify", str(clearsigned), "--key", bob_pub])
        check("clearsigned message with wrong certificate rejected", result.returncode != 0, result.stdout + result.stderr)
        result = run(
            [
                sable, "openpgp-verify", str(clearsigned), "--key", alice_pub,
                "-o", str(temp / "clearsigned.out"),
            ]
        )
        check("clearsigned --output rejected explicitly", result.returncode != 0, result.stdout + result.stderr)
        result = run([sable, "openpgp-verify", str(unsigned), "--key", alice_pub])
        check("openpgp-verify rejects encrypted message", result.returncode != 0, result.stdout + result.stderr)

        # 5c. Sable signing -> GnuPG verification.
        sign_text = temp / "sable-sign.txt"
        sign_text.write_text(
            "Sable OpenPGP signing test\n- dash-prefixed line\nSecond line.\n",
            encoding="utf-8",
        )

        def gpg_verify(signature: Path, data: Path | None = None):
            cmd = [
                gpg, "--homedir", gpg_home_value, "--batch", "--yes", "--no-tty",
                "--status-fd", "1", "--verify", str(signature),
            ]
            if data is not None:
                cmd.append(str(data))
            return run(cmd, env=clean_env)

        sable_detached = temp / "sable-detached.sig"
        result = run(
            [
                sable, "openpgp-sign", str(sign_text), "--key", alice_sec,
                "-o", str(sable_detached),
            ]
        )
        gresult = gpg_verify(sable_detached, sign_text)
        check(
            "gpg verifies sable detached signature",
            result.returncode == 0
            and sable_detached.exists()
            and sable_detached.stat().st_size > 0
            and gresult.returncode == 0
            and "GOODSIG" in gresult.stdout,
            result.stdout + result.stderr + gresult.stdout + gresult.stderr,
        )
        result = run(
            [
                sable, "openpgp-sign", str(sign_text), "--key", alice_sec,
                "--armor", "-o", str(temp / "sable-detached.sig.asc"),
            ]
        )
        sable_armored = temp / "sable-detached.sig.asc"
        gresult = gpg_verify(sable_armored, sign_text)
        check(
            "gpg verifies armored sable detached signature",
            result.returncode == 0
            and sable_armored.read_bytes().startswith(b"-----BEGIN PGP SIGNATURE-----")
            and gresult.returncode == 0
            and "GOODSIG" in gresult.stdout,
            result.stdout + result.stderr + gresult.stdout + gresult.stderr,
        )

        sable_clearsigned = temp / "sable-clearsigned.asc"
        result = run(
            [
                sable, "openpgp-sign", str(sign_text), "--key", alice_sec,
                "--clearsign", "-o", str(sable_clearsigned),
            ]
        )
        gresult = gpg_verify(sable_clearsigned)
        clear_out = temp / "gpg-clearsigned.out"
        gdecrypt = gpg_decrypt(sable_clearsigned, clear_out)
        clear_bytes = (
            clear_out.read_bytes().replace(b"\r\n", b"\n") if clear_out.exists() else b""
        )
        expected_bytes = sign_text.read_bytes().replace(b"\r\n", b"\n")
        # GnuPG may append a trailing newline when extracting clearsigned text
        # (GnuPG T7106/T1419); compare content without trailing newlines and
        # check the dash-escaped line separately.
        clear_matches = (
            clear_out.exists()
            and clear_bytes.rstrip(b"\n") == expected_bytes.rstrip(b"\n")
            and b"\n- dash-prefixed line\n" in clear_bytes
        )
        check(
            "gpg verifies sable clearsigned message",
            result.returncode == 0
            and sable_clearsigned.read_bytes().startswith(b"-----BEGIN PGP SIGNED MESSAGE-----")
            and gresult.returncode == 0
            and "GOODSIG" in gresult.stdout,
            result.stdout + result.stderr + gresult.stdout + gresult.stderr,
        )
        check(
            "gpg extracts sable clearsigned text with dash escaping restored",
            gdecrypt.returncode == 0 and clear_matches,
            gdecrypt.stdout + gdecrypt.stderr,
        )

        for armor, suffix in [(False, ".signed"), (True, ".signed.asc")]:
            inline = temp / f"sable-inline{suffix}"
            cmd = [
                sable, "openpgp-sign", str(sign_text), "--key", alice_sec,
                "--inline", "-o", str(inline),
            ]
            if armor:
                cmd.append("--armor")
            result = run(cmd)
            gresult = gpg_verify(inline)
            inline_out = temp / f"gpg-inline{suffix}.out"
            gdecrypt = gpg_decrypt(inline, inline_out)
            check(
                f"gpg verifies sable signed-only message ({'armored' if armor else 'binary'})",
                result.returncode == 0
                and gresult.returncode == 0
                and "GOODSIG" in gresult.stdout
                and gdecrypt.returncode == 0
                and inline_out.exists()
                and inline_out.read_bytes() == sign_text.read_bytes(),
                result.stdout + result.stderr + gresult.stdout + gresult.stderr,
            )

        charlie_pass = temp / "charlie-pass.txt"
        charlie_pass.write_text("test-pass-123", encoding="utf-8")
        if os.name != "nt":
            charlie_pass.chmod(0o600)
        charlie_sig = temp / "sable-charlie.sig.asc"
        result = run(
            [
                sable, "openpgp-sign", str(sign_text), "--key", charlie_sec,
                "--passphrase-file", str(charlie_pass), "--armor",
                "-o", str(charlie_sig),
            ]
        )
        gresult = gpg_verify(charlie_sig, sign_text)
        check(
            "gpg verifies sable signature from passphrase-protected key",
            result.returncode == 0
            and gresult.returncode == 0
            and "GOODSIG" in gresult.stdout,
            result.stdout + result.stderr + gresult.stdout + gresult.stderr,
        )
        wrong_pass = temp / "wrong-pass.txt"
        wrong_pass.write_text("not-the-passphrase", encoding="utf-8")
        if os.name != "nt":
            wrong_pass.chmod(0o600)
        no_pass_out = temp / "sable-nopass.sig"
        result = run(
            [
                sable, "openpgp-sign", str(sign_text), "--key", charlie_sec,
                "-o", str(no_pass_out),
            ]
        )
        check(
            "sable signing without passphrase fails with no output",
            result.returncode != 0 and not no_pass_out.exists(),
            result.stdout + result.stderr,
        )
        wrong_pass_out = temp / "sable-wrongpass.sig"
        result = run(
            [
                sable, "openpgp-sign", str(sign_text), "--key", charlie_sec,
                "--passphrase-file", str(wrong_pass), "-o", str(wrong_pass_out),
            ]
        )
        check(
            "sable signing with wrong passphrase fails with no output",
            result.returncode != 0 and not wrong_pass_out.exists(),
            result.stdout + result.stderr,
        )

        rsa_sig = temp / "sable-rsa.sig"
        result = run(
            [
                sable, "openpgp-sign", str(sign_text), "--key", rsa_sec,
                "-o", str(rsa_sig),
            ]
        )
        gresult = gpg_verify(rsa_sig, sign_text)
        check(
            "gpg verifies sable RSA detached signature",
            result.returncode == 0
            and gresult.returncode == 0
            and "GOODSIG" in gresult.stdout,
            result.stdout + result.stderr + gresult.stdout + gresult.stderr,
        )

        tampered_sign = temp / "sable-sign-tampered.txt"
        tampered_sign.write_text(
            "Sable OpenPGP signing test\n- dash-prefixed line\nSecond line!\n",
            encoding="utf-8",
        )
        gresult = gpg_verify(sable_detached, tampered_sign)
        check(
            "gpg rejects sable detached signature over tampered data",
            gresult.returncode != 0,
            gresult.stdout + gresult.stderr,
        )

        # 5d. Sable signed+encrypted -> GnuPG.
        signed_encrypted = temp / "sable-signed-encrypted.gpg"
        result = run(
            [
                sable, "openpgp-encrypt", str(sign_text), "--recipient", bob_pub,
                "--sign-key", alice_sec, "-o", str(signed_encrypted),
            ]
        )
        signed_enc_out = temp / "gpg-signed-encrypted.out"
        gresult = run(
            [
                gpg, "--homedir", gpg_home_value, "--batch", "--yes", "--no-tty",
                "--pinentry-mode", "loopback", "--passphrase", "",
                "--status-fd", "1", "--output", str(signed_enc_out),
                "--decrypt", str(signed_encrypted),
            ],
            env=clean_env,
        )
        check(
            "gpg decrypts and verifies sable signed+encrypted message",
            result.returncode == 0
            and gresult.returncode == 0
            and "GOODSIG" in gresult.stdout
            and signed_enc_out.exists()
            and signed_enc_out.read_bytes().replace(b"\r\n", b"\n")
            == sign_text.read_bytes().replace(b"\r\n", b"\n"),
            result.stdout + result.stderr + gresult.stdout + gresult.stderr,
        )

        signed_encrypted_armored = temp / "sable-signed-encrypted.asc"
        result = run(
            [
                sable, "openpgp-encrypt", str(sign_text), "--recipient", bob_pub,
                "--sign-key", alice_sec, "--armor", "-o", str(signed_encrypted_armored),
            ]
        )
        signed_enc_armored_out = temp / "gpg-signed-encrypted-armored.out"
        gresult = run(
            [
                gpg, "--homedir", gpg_home_value, "--batch", "--yes", "--no-tty",
                "--pinentry-mode", "loopback", "--passphrase", "",
                "--status-fd", "1", "--output", str(signed_enc_armored_out),
                "--decrypt", str(signed_encrypted_armored),
            ],
            env=clean_env,
        )
        check(
            "gpg decrypts and verifies armored sable signed+encrypted message",
            result.returncode == 0
            and signed_encrypted_armored.read_bytes().startswith(b"-----BEGIN PGP MESSAGE-----")
            and gresult.returncode == 0
            and "GOODSIG" in gresult.stdout
            and signed_enc_armored_out.exists()
            and signed_enc_armored_out.read_bytes().replace(b"\r\n", b"\n")
            == sign_text.read_bytes().replace(b"\r\n", b"\n"),
            result.stdout + result.stderr + gresult.stdout + gresult.stderr,
        )

        protected_signed_encrypted = temp / "sable-charlie-signed-encrypted.gpg"
        result = run(
            [
                sable, "openpgp-encrypt", str(sign_text), "--recipient", bob_pub,
                "--sign-key", charlie_sec, "--passphrase-file", str(charlie_pass),
                "-o", str(protected_signed_encrypted),
            ]
        )
        protected_enc_out = temp / "gpg-charlie-signed-encrypted.out"
        gresult = run(
            [
                gpg, "--homedir", gpg_home_value, "--batch", "--yes", "--no-tty",
                "--pinentry-mode", "loopback", "--passphrase", "",
                "--status-fd", "1", "--output", str(protected_enc_out),
                "--decrypt", str(protected_signed_encrypted),
            ],
            env=clean_env,
        )
        check(
            "gpg decrypts and verifies sable signed+encrypted message from protected key",
            result.returncode == 0
            and gresult.returncode == 0
            and "GOODSIG" in gresult.stdout
            and protected_enc_out.exists()
            and protected_enc_out.read_bytes().replace(b"\r\n", b"\n")
            == sign_text.read_bytes().replace(b"\r\n", b"\n"),
            result.stdout + result.stderr + gresult.stdout + gresult.stderr,
        )
        no_signer_pass_out = temp / "sable-signed-encrypted-nopass.gpg"
        result = run(
            [
                sable, "openpgp-encrypt", str(sign_text), "--recipient", bob_pub,
                "--sign-key", charlie_sec, "-o", str(no_signer_pass_out),
            ]
        )
        check(
            "sable signed+encrypted without signer passphrase fails with no output",
            result.returncode != 0 and not no_signer_pass_out.exists(),
            result.stdout + result.stderr,
        )
        bad_signer_pass_out = temp / "sable-signed-encrypted-badpass.gpg"
        result = run(
            [
                sable, "openpgp-encrypt", str(sign_text), "--recipient", bob_pub,
                "--sign-key", charlie_sec, "--passphrase-file", str(wrong_pass),
                "-o", str(bad_signer_pass_out),
            ]
        )
        check(
            "sable signed+encrypted with wrong signer passphrase fails with no output",
            result.returncode != 0 and not bad_signer_pass_out.exists(),
            result.stdout + result.stderr,
        )
        pass_without_signer_out = temp / "sable-pass-without-signer.gpg"
        result = run(
            [
                sable, "openpgp-encrypt", str(sign_text), "--recipient", alice_pub,
                "--passphrase-file", str(charlie_pass), "-o", str(pass_without_signer_out),
            ]
        )
        check(
            "sable passphrase without --sign-key rejected with no output",
            result.returncode != 0 and not pass_without_signer_out.exists(),
            result.stdout + result.stderr,
        )

        # 5d. Password-based (symmetric) messages, both directions.
        sym_pass_text = "symmetric-interop-pass-123"
        sym_pass = temp / "symmetric-pass.txt"
        sym_pass.write_text(sym_pass_text, encoding="utf-8")
        sym_wrong = temp / "symmetric-wrong.txt"
        sym_wrong.write_text("not-the-symmetric-pass", encoding="utf-8")
        if os.name != "nt":
            sym_pass.chmod(0o600)
            sym_wrong.chmod(0o600)
        sym_data = b"Symmetric OpenPGP interop payload\nSecond line.\n" * 200
        sym_plain = temp / "sym-plain.bin"
        sym_plain.write_bytes(sym_data)

        sable_sym = temp / "sable-symmetric.gpg"
        result = run(
            [
                sable, "openpgp-encrypt", str(sym_plain), "--symmetric",
                "--message-passphrase-file", str(sym_pass), "-o", str(sable_sym),
            ]
        )
        sym_gdec = temp / "gpg-symmetric-dec.bin"
        gresult = gpg_decrypt(sable_sym, sym_gdec, sym_pass_text)
        check(
            "sable symmetric -> gpg",
            result.returncode == 0
            and gresult.returncode == 0
            and sym_gdec.exists()
            and sym_gdec.read_bytes() == sym_data,
            result.stdout + result.stderr + gresult.stderr,
        )

        gpg_sym = temp / "gpg-symmetric.gpg"
        gresult = run(
            [
                gpg, "--homedir", gpg_home_value, "--batch", "--yes", "--no-tty",
                "--pinentry-mode", "loopback", "--passphrase-file", str(sym_pass),
                "--symmetric", "--cipher-algo", "AES256",
                "--output", str(gpg_sym), str(sym_plain),
            ],
            env=clean_env,
        )
        sym_sdec = temp / "sable-symmetric-dec.bin"
        result = run(
            [
                sable, "openpgp-decrypt", str(gpg_sym), "--symmetric",
                "--passphrase-file", str(sym_pass), "-o", str(sym_sdec),
            ]
        )
        check(
            "gpg symmetric -> sable",
            gresult.returncode == 0
            and result.returncode == 0
            and sym_sdec.exists()
            and sym_sdec.read_bytes() == sym_data,
            gresult.stderr + result.stdout + result.stderr,
        )

        sym_armored = temp / "sable-symmetric.asc"
        result = run(
            [
                sable, "openpgp-encrypt", str(sym_plain), "--symmetric",
                "--message-passphrase-file", str(sym_pass), "--armor",
                "-o", str(sym_armored),
            ]
        )
        sym_armored_out = temp / "gpg-symmetric-armored.bin"
        gresult = gpg_decrypt(sym_armored, sym_armored_out, sym_pass_text)
        check(
            "sable symmetric armored -> gpg",
            result.returncode == 0
            and sym_armored.read_bytes().startswith(b"-----BEGIN PGP MESSAGE-----")
            and gresult.returncode == 0
            and sym_armored_out.exists()
            and sym_armored_out.read_bytes() == sym_data,
            result.stdout + result.stderr + gresult.stderr,
        )

        sym_bad_out = temp / "sable-symmetric-wrong.out"
        result = run(
            [
                sable, "openpgp-decrypt", str(gpg_sym), "--symmetric",
                "--passphrase-file", str(sym_wrong), "-o", str(sym_bad_out),
            ]
        )
        check(
            "sable symmetric wrong password rejected with no output",
            result.returncode != 0 and not sym_bad_out.exists(),
            result.stdout + result.stderr,
        )
        sym_bad_gpg = temp / "gpg-symmetric-wrong.out"
        gresult = gpg_decrypt(sable_sym, sym_bad_gpg, "not-the-symmetric-pass")
        check(
            "gpg symmetric wrong password rejected",
            gresult.returncode != 0 and not sym_bad_gpg.exists(),
            gresult.stderr,
        )

        sable_sym_signed = temp / "sable-symmetric-signed.gpg"
        result = run(
            [
                sable, "openpgp-encrypt", str(sign_text), "--symmetric",
                "--message-passphrase-file", str(sym_pass),
                "--sign-key", charlie_sec, "--passphrase-file", str(charlie_pass),
                "-o", str(sable_sym_signed),
            ]
        )
        sym_signed_gpg_out = temp / "gpg-symmetric-signed.out"
        gresult = run(
            [
                gpg, "--homedir", gpg_home_value, "--batch", "--yes", "--no-tty",
                "--pinentry-mode", "loopback", "--passphrase", sym_pass_text,
                "--status-fd", "1", "--output", str(sym_signed_gpg_out),
                "--decrypt", str(sable_sym_signed),
            ],
            env=clean_env,
        )
        check(
            "gpg decrypts and verifies sable signed symmetric message",
            result.returncode == 0
            and gresult.returncode == 0
            and "GOODSIG" in gresult.stdout
            and sym_signed_gpg_out.exists()
            and sym_signed_gpg_out.read_bytes().replace(b"\r\n", b"\n")
            == sign_text.read_bytes().replace(b"\r\n", b"\n"),
            result.stdout + result.stderr + gresult.stdout + gresult.stderr,
        )

        gpg_sym_signed = temp / "gpg-symmetric-signed.gpg"
        gresult = run(
            [
                gpg, "--homedir", gpg_home_value, "--batch", "--yes", "--no-tty",
                "--pinentry-mode", "loopback", "--passphrase-file", str(sym_pass),
                "--local-user", "sable-gpg@example.invalid",
                "--sign", "--symmetric", "--cipher-algo", "AES256",
                "--output", str(gpg_sym_signed), str(sign_text),
            ],
            env=clean_env,
        )
        sym_signed_sdec = temp / "sable-symmetric-signed.out"
        result = run(
            [
                sable, "openpgp-decrypt", str(gpg_sym_signed), "--symmetric",
                "--passphrase-file", str(sym_pass), "--verify-key", alice_pub,
                "-o", str(sym_signed_sdec),
            ]
        )
        check(
            "sable decrypts gpg signed symmetric message and verifies signature",
            gresult.returncode == 0
            and result.returncode == 0
            and "imzası doğrulandı" in result.stdout
            and sym_signed_sdec.exists()
            and sym_signed_sdec.read_bytes().replace(b"\r\n", b"\n")
            == sign_text.read_bytes().replace(b"\r\n", b"\n"),
            gresult.stderr + result.stdout + result.stderr,
        )

        sym_mixed = temp / "sable-symmetric-recipient.gpg"
        result = run(
            [
                sable, "openpgp-encrypt", str(sym_plain), "--symmetric",
                "--recipient", alice_pub, "--message-passphrase-file", str(sym_pass),
                "-o", str(sym_mixed),
            ]
        )
        check(
            "sable symmetric and recipient modes cannot be mixed",
            result.returncode != 0 and not sym_mixed.exists(),
            result.stdout + result.stderr,
        )
        sym_nopw = temp / "sable-symmetric-nopass.gpg"
        result = run([sable, "openpgp-encrypt", str(sym_plain), "--symmetric", "-o", str(sym_nopw)])
        check(
            "sable symmetric encryption without password rejected",
            result.returncode != 0 and not sym_nopw.exists(),
            result.stdout + result.stderr,
        )

        # 6. Tamper and wrong-key rejection.
        enc = temp / "tamper-base.gpg"
        run([sable, "openpgp-encrypt", str(plain), "--recipient", alice_pub, "-o", str(enc)])
        tampered = temp / "tampered.gpg"
        blob = bytearray(enc.read_bytes())
        blob[-1] ^= 1
        tampered.write_bytes(bytes(blob))
        tout = temp / "tampered.out"
        result = run([sable, "openpgp-decrypt", str(tampered), "--key", alice_sec, "-o", str(tout)])
        check("tampered OpenPGP ciphertext rejected", result.returncode != 0 and not tout.exists(), result.stdout + result.stderr)
        wout = temp / "wrongkey.out"
        result = run([sable, "openpgp-decrypt", str(enc), "--key", bob_sec, "-o", str(wout)])
        check("wrong OpenPGP key rejected", result.returncode != 0 and not wout.exists(), result.stdout + result.stderr)
    finally:
        if not args.keep:
            # Stop the throwaway agent before removing its home (best effort).
            gpgconf = shutil.which("gpgconf")
            if gpgconf:
                try:
                    run([gpgconf, "--homedir", gpg_home_value, "--kill", "gpg-agent"], env=clean_env)
                except Exception:  # noqa: BLE001 - best-effort cleanup
                    pass
            shutil.rmtree(temp, ignore_errors=True)

    print(f"openpgp interop: failures={len(failures)}")
    for name in failures:
        print("FAILED", name)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
