#!/usr/bin/env python3
"""Validate the committed Sable CycloneDX SBOM for structural consistency.

Usage:
    python scripts/validate_sbom.py --sbom sbom.cdx.json
    python scripts/validate_sbom.py --sbom sbom.cdx.json --schema /path/to/bom-1.5.schema.json

The built-in checks are dependency-free and enforce the invariants Sable relies on:
CycloneDX 1.5, the Cargo root name/version, unique bom-refs, complete dependency-node
coverage and valid dependency references. With --schema (and the optional `jsonschema`
package installed) the full official CycloneDX JSON Schema is validated as well.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def cargo_version() -> str:
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'(?m)^version\s*=\s*"([^"]+)"', text)
    if not match:
        raise SystemExit("Cargo.toml does not contain a package version")
    return match.group(1)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sbom", type=Path, default=ROOT / "sbom.cdx.json")
    parser.add_argument("--schema", type=Path, help="optional CycloneDX JSON Schema to validate against")
    args = parser.parse_args()

    data = json.loads(args.sbom.read_text(encoding="utf-8"))
    errors: list[str] = []

    def check(condition: bool, message: str) -> None:
        if not condition:
            errors.append(message)

    check(data.get("bomFormat") == "CycloneDX", "bomFormat must be CycloneDX")
    check(data.get("specVersion") == "1.5", "specVersion must be 1.5")
    metadata = data.get("metadata", {})
    root_component = metadata.get("component", {})
    check(root_component.get("type") == "application", "root component type must be application")
    check(root_component.get("name") == "sable", "root component name must be sable")
    version = cargo_version()
    check(root_component.get("version") == version, f"root version must match Cargo.toml ({version})")
    root_ref = root_component.get("bom-ref", "")
    check(bool(root_ref), "root component needs a bom-ref")
    check(root_component.get("purl") == root_ref, "root purl and bom-ref should match")

    components = data.get("components", [])
    refs: set[str] = set()
    for index, component in enumerate(components):
        ref = component.get("bom-ref", "")
        check(bool(ref), f"component[{index}] missing bom-ref")
        check(ref not in refs, f"duplicate bom-ref: {ref}")
        refs.add(ref)
        check(component.get("type") in ("library", "application"), f"{ref}: unexpected component type")
        check(bool(component.get("name")), f"{ref}: missing name")
        check(bool(component.get("version")), f"{ref}: missing version")
        check(component.get("purl") == ref, f"{ref}: purl should equal bom-ref")
    check(root_ref not in refs, "root bom-ref must not also appear in components")

    dependency_nodes = data.get("dependencies", [])
    node_refs: set[str] = set()
    for index, node in enumerate(dependency_nodes):
        ref = node.get("ref", "")
        check(bool(ref), f"dependency[{index}] missing ref")
        check(ref not in node_refs, f"duplicate dependency node: {ref}")
        node_refs.add(ref)
        for target in node.get("dependsOn", []):
            check(target in refs or target == root_ref, f"dependency {ref} points to unknown target {target}")

    expected_nodes = refs | ({root_ref} if root_ref else set())
    check(node_refs == expected_nodes, "dependency nodes must cover the root component and every component")
    check(len(refs) == len(components), "component count does not match unique refs")

    if args.schema:
        try:
            import jsonschema  # type: ignore
        except ImportError:
            print("ERROR: --schema requires the optional jsonschema Python package", file=sys.stderr)
            return 2
        schema = json.loads(args.schema.read_text(encoding="utf-8"))
        validator = jsonschema.Draft7Validator(schema)
        for error in sorted(validator.iter_errors(data), key=lambda item: list(item.path)):
            errors.append("schema: " + error.message)

    if errors:
        for error in errors:
            print(f"ERROR: {error}", file=sys.stderr)
        print(f"SBOM validation FAILED: {len(errors)} error(s)", file=sys.stderr)
        return 1
    print(
        f"SBOM validation OK: {root_component.get('name')}@{version}, "
        f"{len(components)} components, {len(dependency_nodes)} dependency nodes"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
