#!/usr/bin/env python3
"""Generate a CycloneDX 1.5 SBOM for Sable from `cargo metadata`.

Usage:
    python scripts/generate_sbom.py --output sbom.cdx.json

The dependency graph comes from Cargo's resolved metadata for the root package
(including dev-dependencies). The output is intentionally small and standard-library only.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import sys
import uuid
from pathlib import Path
from urllib.parse import quote

ROOT = Path(__file__).resolve().parents[1]


def cargo_metadata() -> dict:
    command = ["cargo", "metadata", "--format-version", "1", "--locked"]
    result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    if result.returncode != 0:
        sys.stderr.write(result.stderr)
        raise SystemExit("cargo metadata failed")
    return json.loads(result.stdout)


def purl(package: dict) -> str:
    name = quote(package["name"], safe="")
    version = quote(package["version"], safe="")
    return f"pkg:cargo/{name}@{version}"


def lock_checksums() -> dict[tuple[str, str], str]:
    """Parse Cargo.lock and map (name, version) -> SHA-256 checksum.

    `cargo metadata` does not expose lock checksums on package entries, so the
    SBOM component hashes are sourced from the lockfile directly.
    """
    text = (ROOT / "Cargo.lock").read_text(encoding="utf-8")
    result: dict[tuple[str, str], str] = {}
    current: dict[str, str] | None = None
    # Cargo.lock v4 package blocks are unindented; dependency-list lines are
    # indented and start with a quote, so they never match the prefixes below.
    for line in text.splitlines():
        stripped = line.strip()
        if stripped == "[[package]]":
            current = {}
            continue
        if current is None:
            continue
        if stripped.startswith("name = "):
            current["name"] = stripped.split('"')[1]
        elif stripped.startswith("version = "):
            current["version"] = stripped.split('"')[1]
        elif stripped.startswith("checksum = "):
            result[(current.get("name", ""), current.get("version", ""))] = stripped.split('"')[1]
    return result


CHECKSUMS = lock_checksums()


def component(package: dict, root: bool) -> dict:
    value = {
        "type": "application" if root else "library",
        "bom-ref": purl(package),
        "name": package["name"],
        "version": package["version"],
        "purl": purl(package),
    }
    checksum = package.get("checksum") or CHECKSUMS.get(
        (package["name"], package["version"])
    )
    if checksum:
        # Cargo.lock checksums are SHA-256 over the published crate file.
        value["hashes"] = [{"alg": "SHA-256", "content": checksum}]
    license_expression = package.get("license")
    # Old crates sometimes publish a slash-joined dual-license shorthand, which is
    # not valid SPDX. Normalize the known form for CycloneDX expression consumers.
    if license_expression == "MIT/Apache-2.0":
        license_expression = "MIT OR Apache-2.0"
    if license_expression:
        value["licenses"] = [{"expression": license_expression}]
    return value


def serial_number(packages: list[dict], root_package: dict) -> str:
    """Deterministic UUID derived from the resolved package/source set."""
    identity = "\n".join(
        sorted(
            f"{p['name']}@{p['version']}:{p.get('checksum', '')}"
            for p in packages
        )
    )
    identity += f"\nroot={root_package['name']}@{root_package['version']}"
    digest = hashlib.sha256(identity.encode("utf-8")).hexdigest()
    return f"urn:uuid:{uuid.uuid5(uuid.NAMESPACE_URL, 'sable-sbom:' + digest)}"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "sbom.cdx.json")
    args = parser.parse_args()

    metadata = cargo_metadata()
    packages = metadata["packages"]
    root_names = set(metadata["workspace_members"])
    root_ids = [p["id"] for p in packages if p["id"] in root_names]
    root_id = root_ids[0]
    root_package = next(p for p in packages if p["id"] == root_id)
    root_ref = purl(root_package)
    by_id = {p["id"]: purl(p) for p in packages}

    nodes = metadata.get("resolve", {}).get("nodes", [])
    dependencies = []
    for node in sorted(nodes, key=lambda n: by_id.get(n["id"], n["id"])):
        ref = by_id.get(node["id"])
        if not ref:
            continue
        dependencies.append(
            {
                "ref": ref,
                "dependsOn": sorted(by_id.get(dep, dep) for dep in node.get("dependencies", [])),
            }
        )

    components = [
        component(p, root=(p["id"] == root_id))
        for p in sorted(packages, key=lambda p: (p["name"], p["version"]))
        if p["id"] not in root_names
    ]

    bom = {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "serialNumber": serial_number(packages, root_package),
        "version": 1,
        "metadata": {
            "tools": {
                "components": [
                    {
                        "type": "application",
                        "name": "sable-sbom",
                        "version": "1.0.0",
                    }
                ]
            },
            "component": component(root_package, root=True),
            "properties": [
                {"name": "sable:input", "value": "Cargo.lock"},
                {"name": "sable:generator", "value": "scripts/generate_sbom.py"},
            ],
        },
        "components": components,
        "dependencies": dependencies,
    }
    args.output.write_text(json.dumps(bom, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(
        f"wrote {args.output} ({len(components)} components, "
        f"{len(dependencies)} dependency nodes, root {root_ref})"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
