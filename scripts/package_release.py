#!/usr/bin/env python3
"""Build a deterministic release bundle and SHA-256 manifest for one Sable binary.

Usage (Windows GNU example after a clean release commit/tag):
    cargo build --release --locked --offline
    python scripts/package_release.py --tag vB-0.9-beta \
        --binary target/release/sable.exe --target-label windows-x86_64-gnu

Outputs under --output-dir:
    sable-<tag>-<target>.zip     binary + SBOM + manifest + README/SECURITY (+ release notes)
    RELEASE_MANIFEST.json         tag, commit, versions, hashes, artifact metadata
    SHA256SUMS                   sha256sum-compatible hashes of the archive, SBOM and manifest

The ZIP uses fixed timestamps and sorted entries. This is a packaging/checksum aid,
not a code signature or a reproducibility guarantee across environments.
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import os
import re
import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def run(*args: str) -> str:
    result = subprocess.run(args, cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    if result.returncode != 0:
        raise SystemExit(f"command failed: {' '.join(args)}\n{result.stderr}")
    return result.stdout.strip()


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def cargo_version() -> str:
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'(?m)^version\s*=\s*"([^"]+)"', text)
    if not match:
        raise SystemExit("Cargo.toml does not contain a package version")
    return match.group(1)


def add_bytes(archive: zipfile.ZipFile, name: str, data: bytes, mode: int = 0o644) -> None:
    info = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
    info.compress_type = zipfile.ZIP_DEFLATED
    info.create_system = 3
    info.external_attr = (mode & 0xFFFF) << 16
    archive.writestr(info, data, compresslevel=9)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag", required=True)
    parser.add_argument("--binary", type=Path, default=ROOT / "target" / "release" / ("sable.exe" if os.name == "nt" else "sable"))
    parser.add_argument("--target-label", default="windows-x86_64-gnu" if os.name == "nt" else "linux-x86_64-gnu")
    parser.add_argument("--output-dir", type=Path, default=ROOT / "target" / "release-artifacts")
    parser.add_argument("--allow-dirty", action="store_true")
    parser.add_argument("--allow-untagged", action="store_true", help="smoke/test runs only; final releases must be tagged")
    args = parser.parse_args()

    binary = args.binary if args.binary.is_absolute() else ROOT / args.binary
    if not binary.is_file():
        raise SystemExit(f"binary not found: {binary} (build with cargo build --release --locked --offline)")
    dirty = bool(run("git", "status", "--porcelain"))
    if dirty and not args.allow_dirty:
        raise SystemExit("working tree has uncommitted changes; commit first or pass --allow-dirty")

    commit = run("git", "rev-parse", "HEAD")
    tag_exists = bool(run("git", "tag", "--list", args.tag))
    if not tag_exists and not args.allow_untagged:
        raise SystemExit(f"tag {args.tag} does not exist; create the annotated tag or pass --allow-untagged for a smoke run")
    tag_commit = run("git", "rev-parse", "-q", "--verify", f"refs/tags/{args.tag}^{{commit}}") if tag_exists else ""
    if tag_commit and tag_commit != commit:
        raise SystemExit(f"tag {args.tag} points to {tag_commit}, not HEAD {commit}")
    version = cargo_version()
    beta_match = re.fullmatch(r"vB-0\.(\d+)-beta", args.tag)
    final_match = re.fullmatch(r"v(\d+\.\d+\.\d+)", args.tag)
    if beta_match:
        expected_version = f"0.{beta_match.group(1)}.0-beta.1"
    elif final_match:
        expected_version = final_match.group(1)
    elif not args.allow_untagged:
        raise SystemExit(f"unsupported release tag format: {args.tag} (expected vB-0.N-beta or vM.m.p)")
    else:
        expected_version = None
    if expected_version is not None and version != expected_version:
        raise SystemExit(f"tag/version mismatch: {args.tag} expects {expected_version}, Cargo.toml has {version}")

    sbom = ROOT / "sbom.cdx.json"
    if not sbom.is_file():
        raise SystemExit("sbom.cdx.json missing")
    sbom_data = sbom.read_bytes()
    sbom_json = json.loads(sbom_data)
    if sbom_json.get("metadata", {}).get("component", {}).get("version") != version:
        raise SystemExit("SBOM root version does not match Cargo.toml")
    binary_data = binary.read_bytes()
    if not binary_data:
        raise SystemExit("binary is empty")
    if version.startswith("0."):
        warning = "BETA - unaudited; not for production use"
    else:
        warning = "Format-Frozen, Unaudited - not independently audited; not for production use"

    args.output_dir.mkdir(parents=True, exist_ok=True)
    archive_name = f"sable-{args.tag}-{args.target_label}.zip"
    archive_path = args.output_dir / archive_name
    manifest_path = args.output_dir / "RELEASE_MANIFEST.json"
    sbom_out_path = args.output_dir / "sbom.cdx.json"
    sums_path = args.output_dir / "SHA256SUMS"
    sbom_out_path.write_bytes(sbom_data)

    manifest = {
        "product": "sable",
        "tag": args.tag,
        "cargo_version": version,
        "target": args.target_label,
        "git_commit": commit,
        "tag_commit_verified": bool(tag_commit),
        "working_tree_dirty": dirty,
        "binary_name": binary.name,
        "binary_sha256": hashlib.sha256(binary_data).hexdigest(),
        "binary_bytes": len(binary_data),
        "sbom_sha256": hashlib.sha256(sbom_data).hexdigest(),
        "rustc": run("rustc", "--version"),
        "warning": warning,
        "reproducibility": "Controlled same-environment check only; not a cross-environment guarantee.",
        "notes": "Checksums cover the archive, SBOM and this manifest; verify with SHA256SUMS.",
    }
    manifest_data = (json.dumps(manifest, indent=2, ensure_ascii=False) + "\n").encode("utf-8")
    manifest_path.write_bytes(manifest_data)

    note_entries = []
    note_bases = [args.tag]
    if final_match and expected_version:
        # Final release notes are named by major.minor (v1.1.0 -> RELEASE_NOTES_v1.1.md).
        note_bases.insert(0, "v" + expected_version.rsplit(".", 1)[0])
    for note_base in note_bases:
        for suffix, archived in (("", "RELEASE_NOTES.tr.md"), (".en", "RELEASE_NOTES.en.md")):
            candidate = ROOT / "release-notes" / f"RELEASE_NOTES_{note_base}{suffix}.md"
            if candidate.is_file() and all(name != archived for name, _ in note_entries):
                note_entries.append((archived, candidate.read_bytes()))
    if not note_entries and not args.allow_untagged:
        raise SystemExit(f"release notes not found for tag {args.tag}")

    entries: list[tuple[str, bytes, int]] = [
        (binary.name, binary_data, 0o755),
        ("sbom.cdx.json", sbom_data, 0o644),
        ("RELEASE_MANIFEST.json", manifest_data, 0o644),
        ("README.md", (ROOT / "README.md").read_bytes(), 0o644),
        ("README.tr.md", (ROOT / "README.tr.md").read_bytes(), 0o644),
        ("SECURITY.md", (ROOT / "SECURITY.md").read_bytes(), 0o644),
        ("SECURITY.en.md", (ROOT / "SECURITY.en.md").read_bytes(), 0o644),
        ("CREDITS.md", (ROOT / "CREDITS.md").read_bytes(), 0o644),
        ("CREDITS.en.md", (ROOT / "CREDITS.en.md").read_bytes(), 0o644),
        ("LICENSE-MIT", (ROOT / "LICENSE-MIT").read_bytes(), 0o644),
        ("LICENSE-APACHE", (ROOT / "LICENSE-APACHE").read_bytes(), 0o644),
    ]
    entries.extend((name, data, 0o644) for name, data in note_entries)
    archive_buffer = io.BytesIO()
    with zipfile.ZipFile(archive_buffer, "w", zipfile.ZIP_DEFLATED) as archive:
        for name, data, mode in sorted(entries, key=lambda item: item[0]):
            add_bytes(archive, name, data, mode)
    archive_data = archive_buffer.getvalue()
    archive_path.write_bytes(archive_data)

    lines = [
        f"{hashlib.sha256(archive_data).hexdigest()}  {archive_path.name}",
        f"{hashlib.sha256(sbom_data).hexdigest()}  sbom.cdx.json",
        f"{hashlib.sha256(manifest_data).hexdigest()}  RELEASE_MANIFEST.json",
    ]
    # Fixed LF bytes: sha256sum -c on Unix must not see a Windows CR before the name.
    sums_path.write_bytes(("\n".join(lines) + "\n").encode("ascii"))

    print(f"wrote {archive_path}")
    print(f"wrote {manifest_path}")
    print(f"wrote {sums_path}")
    for line in lines:
        print(line)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
