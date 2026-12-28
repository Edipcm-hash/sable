#!/usr/bin/env python3
"""Check repository documentation consistency.

This is a small, dependency-free check run by CI. It verifies that:

- every local Markdown link resolves to a file;
- Cargo.toml, the SBOM and Test Me agree on the version;
- current docs agree on the Test Me version and check count;
- the SECURITY support tables have no duplicate versions and one latest row;
- the README reproducible hash and size match the release notes for the current version.

Historical files (CHANGELOG, release notes, dated audits, ROADMAP) are intentionally
not forced to match current counts.
"""

from __future__ import annotations

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Current user-facing docs. Historical records keep their dated numbers.
CURRENT_DOCS = [
    "README.md",
    "README.tr.md",
    "SUPPORT.md",
    "SUPPORT.tr.md",
    "SECURITY.md",
    "SECURITY.en.md",
    "CONTRIBUTING.md",
    "CONTRIBUTING.tr.md",
    "CREDITS.md",
    "CREDITS.en.md",
    "docs/ARCHITECTURE.md",
    "docs/ARCHITECTURE.en.md",
    "docs/BENCHMARK.md",
    "docs/BENCHMARK.en.md",
    "docs/COMPATIBILITY.md",
    "docs/COMPATIBILITY.en.md",
    "docs/FORMAT.md",
    "docs/FORMAT.en.md",
    "docs/INTEROP.md",
    "docs/INTEROP.en.md",
    "docs/JSON_CONTRACT.md",
    "docs/JSON_CONTRACT.en.md",
    "docs/KEY_MANAGEMENT.md",
    "docs/KEY_MANAGEMENT.en.md",
    "docs/RELEASE_PROCESS.md",
    "docs/RELEASE_PROCESS.en.md",
    "docs/STATUS.md",
    "docs/STATUS.en.md",
    "docs/WHY_SABLE.md",
    "docs/WHY_SABLE.en.md",
    "docs/STORY.md",
    "docs/STORY.en.md",
    "docs/INSTALL.md",
    "docs/INSTALL.en.md",
    "docs/SSH_KEYS.md",
    "docs/SSH_KEYS.en.md",
    "docs/GUI_PROTOTYPE.md",
    "docs/GUI_PROTOTYPE.en.md",
    "docs/SIDE_CHANNEL.md",
    "docs/SIDE_CHANNEL.en.md",
    "docs/TEST_ME.md",
    "docs/TEST_ME.en.md",
    "docs/THREAT_MODEL.md",
    "docs/THREAT_MODEL.en.md",
    "docs/V3_DECISION.md",
    "docs/V3_DECISION.en.md",
    "formal/README.md",
    "formal/README.tr.md",
    "fuzz/README.md",
    "fuzz/README.tr.md",
    "scripts/README.md",
    "scripts/README.tr.md",
]

SKIP_DIRS = {"target", ".git", "node_modules", "dist", "vendor"}


def markdown_files() -> list[pathlib.Path]:
    files = []
    for path in ROOT.rglob("*.md"):
        if any(part in SKIP_DIRS for part in path.parts):
            continue
        files.append(path)
    return sorted(files)


def check_links(files: list[pathlib.Path]) -> tuple[int, int, list[str]]:
    errors = []
    total = 0
    for path in files:
        text = path.read_text(encoding="utf-8")
        for match in re.finditer(r"\]\(([^)]+)\)", text):
            target = match.group(1).strip().split()[0].strip("<>")
            if not target or target.startswith("#"):
                continue
            if re.match(r"^(https?|mailto|tel):", target):
                continue
            target = target.split("#", 1)[0]
            if not target:
                continue
            total += 1
            resolved = (path.parent / target).resolve()
            if not resolved.exists():
                errors.append(f"{path.relative_to(ROOT)}: missing link target {target}")
    return len(files), total, errors


def read_versions() -> tuple[str, str, int, int, str]:
    errors = []
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    cargo_version = re.search(r'^version\s*=\s*"([^"]+)"', cargo, re.M).group(1)
    sbom = json.loads((ROOT / "sbom.cdx.json").read_text(encoding="utf-8"))
    sbom_version = sbom["metadata"]["component"]["version"]
    test_me = (ROOT / "scripts" / "test_me.py").read_text(encoding="utf-8")
    tm_version = int(re.search(r"^TEST_ME_VERSION\s*=\s*(\d+)", test_me, re.M).group(1))
    tm_expected = re.search(r'^EXPECTED_VERSION\s*=\s*"([^"]+)"', test_me, re.M).group(1)
    tm_status = re.search(r'^EXPECTED_VERSION_STATUS\s*=\s*"([^"]+)"', test_me, re.M).group(1)
    if not cargo_version == sbom_version == tm_expected:
        errors.append(
            f"version mismatch: Cargo={cargo_version}, SBOM={sbom_version}, Test Me={tm_expected}"
        )
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    count_match = re.search(
        r"Test Me v\d+ smoke adds \*\*(\d+) checks\*\*", readme
    ) or re.search(r"Test Me v\d+ smoke \|\s*(\d+) checks", readme)
    if count_match is None:
        errors.append("README.md: Test Me check count not found")
        raise SystemExit("\n".join(errors))
    readme_count = int(count_match.group(1))
    for rel in CURRENT_DOCS:
        path = ROOT / rel
        if not path.exists():
            errors.append(f"current doc missing: {rel}")
            continue
        text = path.read_text(encoding="utf-8")
        for match in re.finditer(r"Test Me v(\d+)", text):
            if int(match.group(1)) != tm_version:
                errors.append(f"{rel}: stale Test Me version v{match.group(1)}")
        if "Sable v1.0 Stable Untested" in text:
            errors.append(f"{rel}: stale 'Sable v1.0 Stable Untested' status")
        if "Status: ALPHA" in text or "Durum: ALPHA" in text:
            errors.append(f"{rel}: stale ALPHA status")
        for match in re.finditer(r"(\d+) (?:checks|kontrol)\b", text):
            if int(match.group(1)) != readme_count:
                errors.append(
                    f"{rel}: check count {match.group(1)} != README {readme_count}"
                )
        if tm_status not in text and rel in {"README.md", "docs/COMPATIBILITY.en.md"}:
            errors.append(f"{rel}: missing status label {tm_status}")
    if errors:
        raise SystemExit("\n".join(errors))
    return cargo_version, tm_status, tm_version, readme_count, ""


def check_security_versions() -> int:
    errors = []
    count = 0
    for rel, latest_word, status_header in [
        ("SECURITY.en.md", "Latest release", "Status"),
        ("SECURITY.md", "En son sürüm", "Durum"),
    ]:
        text = (ROOT / rel).read_text(encoding="utf-8")
        rows = re.findall(r"^\| (v[0-9.]+)[^|]*\| ([^|]+) \|$", text, re.M)
        versions = [version for version, _ in rows]
        if len(versions) != len(set(versions)):
            errors.append(f"{rel}: duplicate version rows")
        latest = [status for _, status in rows if latest_word in status]
        if len(latest) != 1:
            errors.append(f"{rel}: expected one {latest_word!r} row, found {len(latest)}")
        if f"| Version | {status_header} |" not in text and f"| Sürüm | {status_header} |" not in text:
            errors.append(f"{rel}: support table header not found")
        count = max(count, len(rows))
    if errors:
        raise SystemExit("\n".join(errors))
    return count


def check_reproducible_claim(cargo_version: str) -> None:
    errors = []
    minor = "v" + ".".join(cargo_version.split(".")[:2])
    versioned = "v" + cargo_version
    en_notes = (
        f"release-notes/RELEASE_NOTES_{versioned}.en.md"
        if (ROOT / f"release-notes/RELEASE_NOTES_{versioned}.en.md").is_file()
        else f"release-notes/RELEASE_NOTES_{minor}.en.md"
    )
    tr_notes = (
        f"release-notes/RELEASE_NOTES_{versioned}.md"
        if (ROOT / f"release-notes/RELEASE_NOTES_{versioned}.md").is_file()
        else f"release-notes/RELEASE_NOTES_{minor}.md"
    )
    for readme_rel, notes_rel, verb, label in [
        (
            "docs/STATUS.en.md",
            en_notes,
            "controlled check produced",
            "Reproducible binary",
        ),
        (
            "docs/STATUS.md",
            tr_notes,
            "kontrollü kontrolü",
            "Tekrarlanabilir binary",
        ),
    ]:
        readme = (ROOT / readme_rel).read_text(encoding="utf-8")
        notes = (ROOT / notes_rel).read_text(encoding="utf-8")
        match = re.search(
            re.escape(verb) + r" `([0-9a-f]+)…` \(([0-9.,]+) (?:bytes|bayt)\)", readme
        )
        if not match:
            errors.append(f"{readme_rel}: current reproducible hash claim not found")
            continue
        short_hash, size_text = match.groups()
        notes_hash = re.search(re.escape(label) + r"[^\n]*?`([0-9a-f]{64})`", notes)
        if not notes_hash:
            errors.append(f"{notes_rel}: reproducible hash not found")
            continue
        if not notes_hash.group(1).startswith(short_hash):
            errors.append(f"{readme_rel}: hash prefix does not match {notes_rel}")
        size = size_text.replace(".", "").replace(",", "")
        if size not in notes.replace(",", "").replace(".", ""):
            errors.append(f"{readme_rel}: binary size {size_text} not in {notes_rel}")
    if errors:
        raise SystemExit("\n".join(errors))


def main() -> int:
    files = markdown_files()
    file_count, link_count, errors = check_links(files)
    if errors:
        raise SystemExit("\n".join(errors))
    cargo_version, status, tm_version, check_count, _ = read_versions()
    versions = check_security_versions()
    check_reproducible_claim(cargo_version)
    row_label = "supported-version table row" if versions == 1 else "supported-version table rows"
    print(
        f"docs check OK: {file_count} Markdown files, {link_count} local links; "
        f"Sable {cargo_version} ({status}); Test Me v{tm_version}, {check_count} checks; "
        f"{versions} {row_label}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
