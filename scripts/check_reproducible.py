#!/usr/bin/env python3
"""Build the release binary twice with path remapping and compare SHA-256.

This is a controlled reproducibility check for the current machine/toolchain,
not a cross-environment guarantee. It sets SOURCE_DATE_EPOCH=0 and remaps the
repository path to /sable in RUSTFLAGS so embedded source paths do not depend on
the checkout location.

Usage:
    python scripts/check_reproducible.py [--offline]
    python scripts/check_reproducible.py --offline --bundle-dir target/release-artifacts

With --bundle-dir, also verify SHA256SUMS (LF lines), the manifest's binary
hash/size and that the archive's binary, SBOM and manifest are byte-identical to
the reproducible build and the files beside the archive.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET_DIRS = (ROOT / "target" / "repro-a", ROOT / "target" / "repro-b")


def verify_bundle(bundle_dir: Path, digest: str, size: int) -> None:
    sums_path = bundle_dir / "SHA256SUMS"
    manifest_path = bundle_dir / "RELEASE_MANIFEST.json"
    sbom_path = bundle_dir / "sbom.cdx.json"
    for required in (sums_path, manifest_path, sbom_path):
        if not required.is_file():
            raise SystemExit(f"bundle file missing: {required}")
    sums_bytes = sums_path.read_bytes()
    if b"\r" in sums_bytes:
        raise SystemExit("SHA256SUMS must use LF line endings")
    sums: dict[str, str] = {}
    for line in sums_bytes.decode("ascii").splitlines():
        if not line:
            continue
        if "  " not in line:
            raise SystemExit(f"malformed SHA256SUMS line: {line!r}")
        expected, name = line.split("  ", 1)
        if len(expected) != 64 or any(c not in "0123456789abcdef" for c in expected):
            raise SystemExit(f"malformed SHA256SUMS digest for {name}")
        if name not in ("sbom.cdx.json", "RELEASE_MANIFEST.json") and not name.endswith(".zip"):
            raise SystemExit(f"unexpected SHA256SUMS entry: {name}")
        candidate = bundle_dir / name
        if not candidate.is_file():
            raise SystemExit(f"SHA256SUMS references missing file: {name}")
        if hashlib.sha256(candidate.read_bytes()).hexdigest() != expected:
            raise SystemExit(f"SHA256SUMS mismatch: {name}")
        sums[name] = expected
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    for key in ("tag", "target", "cargo_version", "git_commit", "warning"):
        if not isinstance(manifest.get(key), str) or not manifest[key]:
            raise SystemExit(f"manifest field missing/invalid: {key}")
    if manifest.get("binary_sha256") != digest or manifest.get("binary_bytes") != size:
        raise SystemExit("bundle manifest binary hash/size does not match the reproducible build")
    if manifest.get("sbom_sha256") != hashlib.sha256(sbom_path.read_bytes()).hexdigest():
        raise SystemExit("bundle manifest SBOM hash does not match sbom.cdx.json")
    archive_name = f"sable-{manifest['tag']}-{manifest['target']}.zip"
    archive_path = bundle_dir / archive_name
    if not archive_path.is_file():
        raise SystemExit(f"release archive missing: {archive_name}")
    required_sums = {archive_name, "sbom.cdx.json", "RELEASE_MANIFEST.json"}
    missing_sums = required_sums - sums.keys()
    if missing_sums:
        raise SystemExit(f"SHA256SUMS is missing: {', '.join(sorted(missing_sums))}")
    with zipfile.ZipFile(archive_path) as archive:
        bad = archive.testzip()
        if bad is not None:
            raise SystemExit(f"archive CRC failure: {bad}")
        names = archive.namelist()
        if len(names) != len(set(names)):
            raise SystemExit("archive contains duplicate entry names")
        binary_name = manifest.get("binary_name")
        if not isinstance(binary_name, str) or binary_name not in names:
            raise SystemExit("archive is missing the manifest binary")
        archived_binary = archive.read(binary_name)
        if hashlib.sha256(archived_binary).hexdigest() != digest or len(archived_binary) != size:
            raise SystemExit("archive binary does not match the reproducible build")
        for name, path in (("sbom.cdx.json", sbom_path), ("RELEASE_MANIFEST.json", manifest_path)):
            if name not in names or archive.read(name) != path.read_bytes():
                raise SystemExit(f"archive {name} differs from the bundle copy")
    print(f"bundle check OK: {bundle_dir} (LF sums, manifest, archive binary/SBOM/manifest)")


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
    parser.add_argument("--bundle-dir", type=Path, help="also verify a packaged release bundle against the reproducible build")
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
    if args.bundle_dir is not None:
        verify_bundle(args.bundle_dir, digests[0], candidates[0].stat().st_size)
    print("reproducibility check OK: two release builds are byte-identical")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
