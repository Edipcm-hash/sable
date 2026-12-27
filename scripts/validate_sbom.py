#!/usr/bin/env python3
"""Validate the committed Sable CycloneDX SBOM for structural consistency.

Usage:
    python scripts/validate_sbom.py --sbom sbom.cdx.json
    python scripts/validate_sbom.py --sbom sbom.cdx.json --schema /path/to/bom-1.5.schema.json

The built-in checks are dependency-free and enforce the invariants Sable relies on:
CycloneDX 1.5, the Cargo root name/version, unique bom-refs, complete dependency-node
coverage, valid dependency references and reachability from the root. With --schema
(and the optional `jsonschema` package installed) the full official CycloneDX JSON
Schema is validated as well.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from collections import deque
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

    try:
        data = json.loads(args.sbom.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, json.JSONDecodeError) as exc:
        print(f"ERROR: cannot read SBOM JSON: {exc}", file=sys.stderr)
        print("SBOM validation FAILED", file=sys.stderr)
        return 1
    if not isinstance(data, dict):
        print("ERROR: SBOM root must be a JSON object", file=sys.stderr)
        print("SBOM validation FAILED: 1 error(s)", file=sys.stderr)
        return 1

    errors: list[str] = []
    warnings: list[str] = []

    def check(condition: bool, message: str) -> None:
        if not condition:
            errors.append(message)

    def object_value(value: object, label: str) -> dict:
        if not isinstance(value, dict):
            errors.append(f"{label} must be an object")
            return {}
        return value

    def list_value(value: object, label: str) -> list:
        if not isinstance(value, list):
            errors.append(f"{label} must be an array")
            return []
        return value

    check(data.get("bomFormat") == "CycloneDX", "bomFormat must be CycloneDX")
    check(data.get("specVersion") == "1.5", "specVersion must be 1.5")
    metadata = object_value(data.get("metadata", {}), "metadata")
    root_component = object_value(metadata.get("component", {}), "metadata.component")
    check(root_component.get("type") == "application", "root component type must be application")
    check(
        root_component.get("name") in {"sable", "sable-cli"},
        "root component name must be sable or sable-cli",
    )
    version = cargo_version()
    check(root_component.get("version") == version, f"root version must match Cargo.toml ({version})")
    root_ref = root_component.get("bom-ref", "")
    if not isinstance(root_ref, str):
        errors.append("root bom-ref must be a string")
        root_ref = ""
    check(bool(root_ref), "root component needs a bom-ref")
    check(root_component.get("purl") == root_ref, "root purl and bom-ref should match")

    components = list_value(data.get("components", []), "components")
    if not components:
        errors.append("components must contain at least one component")
    refs: set[str] = set()
    for index, raw_component in enumerate(components):
        component = object_value(raw_component, f"component[{index}]")
        if not component:
            continue
        ref = component.get("bom-ref", "")
        if not isinstance(ref, str):
            errors.append(f"component[{index}] bom-ref must be a string")
            ref = ""
        check(bool(ref), f"component[{index}] missing bom-ref")
        if ref:
            check(ref not in refs, f"duplicate bom-ref: {ref}")
            refs.add(ref)
        for field in ("type", "name", "version", "purl"):
            check(isinstance(component.get(field), str), f"{ref or index}: {field} must be a string")
        check(component.get("type") in ("library", "application"), f"{ref}: unexpected component type")
        check(bool(component.get("name")), f"{ref}: missing name")
        check(bool(component.get("version")), f"{ref}: missing version")
        check(component.get("purl") == ref, f"{ref}: purl should equal bom-ref")
        hashes = component.get("hashes")
        check(
            isinstance(hashes, list)
            and bool(hashes)
            and all(
                isinstance(entry, dict)
                and entry.get("alg") == "SHA-256"
                and isinstance(entry.get("content"), str)
                and len(entry["content"]) == 64
                for entry in hashes
            ),
            f"{ref}: hashes must contain a SHA-256 entry (from Cargo.lock)",
        )
    check(root_ref not in refs, "root bom-ref must not also appear in components")
    check(len(refs) == len(components), "component count does not match unique refs")

    dependency_nodes = list_value(data.get("dependencies", []), "dependencies")
    node_refs: set[str] = set()
    graph: dict[str, list[str]] = {}
    for index, raw_node in enumerate(dependency_nodes):
        node = object_value(raw_node, f"dependency[{index}]")
        if not node:
            continue
        ref = node.get("ref", "")
        if not isinstance(ref, str):
            errors.append(f"dependency[{index}] ref must be a string")
            ref = ""
        check(bool(ref), f"dependency[{index}] missing ref")
        if ref:
            check(ref not in node_refs, f"duplicate dependency node: {ref}")
            node_refs.add(ref)
        depends_on = list_value(node.get("dependsOn", []), f"dependency {ref or index} dependsOn")
        targets: list[str] = []
        for target in depends_on:
            if not isinstance(target, str):
                errors.append(f"dependency {ref or index} has a non-string dependsOn target")
                continue
            targets.append(target)
            check(target in refs or target == root_ref, f"dependency {ref or index} points to unknown target {target}")
        graph[ref] = targets

    expected_nodes = refs | ({root_ref} if root_ref else set())
    check(node_refs == expected_nodes, "dependency nodes must cover the root component and every component")

    # A syntactically complete node set is not enough: every component must be
    # reachable from the root. Reject root-only/orphaned SBOMs.
    if root_ref and root_ref in graph:
        reachable: set[str] = {root_ref}
        pending = deque([root_ref])
        while pending:
            current = pending.popleft()
            for target in graph.get(current, []):
                if target not in reachable:
                    reachable.add(target)
                    pending.append(target)
        unreachable = sorted((refs | {root_ref}) - reachable)
        check(not unreachable, f"unreachable components: {unreachable[:10]}" + (" ..." if len(unreachable) > 10 else ""))

    if args.schema:
        try:
            import jsonschema  # type: ignore
        except ImportError:
            print("ERROR: --schema requires the optional jsonschema Python package", file=sys.stderr)
            return 2
        try:
            schema = json.loads(args.schema.read_text(encoding="utf-8"))
            validator = jsonschema.Draft7Validator(schema)
            for error in sorted(validator.iter_errors(data), key=lambda item: list(item.path)):
                errors.append("schema: " + error.message)
        except (OSError, UnicodeError, json.JSONDecodeError) as exc:
            print(f"ERROR: cannot read schema: {exc}", file=sys.stderr)
            return 2

    if warnings:
        for warning in warnings:
            print(f"WARNING: {warning}", file=sys.stderr)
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
