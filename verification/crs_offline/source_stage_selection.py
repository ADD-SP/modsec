"""Reconcile CRS source-manifest stage identities to a parsed source inventory.

The source manifest is evidence about stage identity, not a runnable test
selection. This module validates that evidence and returns ordered stage keys;
callers must retain the distinction between selected, excluded and quarantined
identities when constructing an execution plan.
"""
from __future__ import annotations

import hashlib
from pathlib import Path
from typing import Any


def reconcile(source_manifest: dict[str, Any], inventory: dict[str, Any],
              source_root: Path) -> dict[str, Any]:
    cases = source_manifest.get("cases")
    excluded = source_manifest.get("excluded")
    files = inventory.get("files")
    if not isinstance(cases, list) or not isinstance(excluded, list) or not isinstance(files, list):
        raise ValueError("manifest or inventory has no cases/files/excluded arrays")
    if source_manifest.get("selected_count") != len(cases):
        raise ValueError("manifest selected_count does not match source identity records")
    file_by_path: dict[str, dict[str, Any]] = {}
    for entry in files:
        if not isinstance(entry, dict) or not isinstance(entry.get("path"), str):
            continue
        if entry["path"] in file_by_path:
            raise ValueError(f"duplicate inventory source path: {entry['path']}")
        file_by_path[entry["path"]] = entry

    selected: list[dict[str, Any]] = []
    seen: set[tuple[str, int, int]] = set()
    file_hashes: dict[str, str] = {}
    for case in cases:
        identity = case.get("identity") if isinstance(case, dict) else None
        if not isinstance(identity, dict):
            raise ValueError("malformed source stage identity")
        path, ordinal, stage_ordinal = (identity.get("path"), identity.get("test_ordinal"),
                                        identity.get("stage_ordinal"))
        if (not isinstance(path, str) or not isinstance(ordinal, int) or isinstance(ordinal, bool)
                or not isinstance(stage_ordinal, int) or isinstance(stage_ordinal, bool)):
            raise ValueError("malformed source stage identity fields")
        key = (path, ordinal, stage_ordinal)
        if key in seen:
            raise ValueError(f"duplicate selected stage identity: {key}")
        seen.add(key)
        entry = file_by_path.get(path)
        digest = case.get("source_sha256")
        if (entry is None or entry.get("status") != "parsed" or entry.get("sha256") != digest):
            raise ValueError(f"source manifest hash/status mismatch: {path}")
        tests = entry.get("tests")
        if not isinstance(tests, list) or ordinal < 0 or ordinal >= len(tests):
            raise ValueError(f"source manifest test ordinal out of range: {key}")
        stages = tests[ordinal].get("stages", [])
        if not isinstance(stages, list) or stage_ordinal < 0 or stage_ordinal >= len(stages):
            raise ValueError(f"source manifest stage ordinal out of range: {key}")
        expected = stages[stage_ordinal]
        expected_identity = expected.get("identity") if isinstance(expected, dict) else None
        if expected_identity is not None and expected_identity != {
                "path": path, "sha256": digest, "ordinal": ordinal,
                "stage_ordinal": stage_ordinal}:
            raise ValueError(f"inventory stage identity mismatch: {key}")
        if path not in file_hashes:
            raw = (source_root / path).read_bytes()
            actual = hashlib.sha256(raw).hexdigest()
            if actual != digest:
                raise ValueError(f"source YAML bytes differ from manifest identity: {path}")
            file_hashes[path] = actual
        selected.append({"identity": key, "source_sha256": digest})

    selected_source_file_count = len(file_hashes)
    excluded_rows = []
    excluded_keys: set[tuple[str, int, int]] = set()
    for item in excluded:
        if not isinstance(item, dict):
            raise ValueError("malformed excluded source identity")
        identity = item.get("identity")
        if isinstance(identity, dict):
            key = (identity.get("path"), identity.get("test_ordinal"), identity.get("stage_ordinal"))
        elif isinstance(identity, list) and len(identity) == 3:
            # The upstream quarantine index encodes [path, test ordinal,
            # stage ordinal], while selected source records use named fields.
            key = tuple(identity)
        else:
            raise ValueError("excluded row has no recognizable identity")
        if (not isinstance(key[0], str)
                or not isinstance(key[1], int) or isinstance(key[1], bool)
                or not isinstance(key[2], int) or isinstance(key[2], bool)):
            raise ValueError("malformed excluded identity fields")
        if key in seen or key in excluded_keys:
            raise ValueError(f"selected/excluded identity collision or duplicate: {key}")
        path, ordinal, stage_ordinal = key
        entry = file_by_path.get(path)
        if entry is None or entry.get("status") != "parsed":
            raise ValueError(f"excluded source path is absent/unparsed: {path}")
        tests = entry.get("tests")
        if (not isinstance(tests, list) or ordinal < 0 or ordinal >= len(tests)
                or not isinstance(tests[ordinal].get("stages"), list)
                or stage_ordinal < 0 or stage_ordinal >= len(tests[ordinal]["stages"])):
            raise ValueError(f"excluded test/stage ordinal out of range: {key}")
        digest = entry.get("sha256")
        if path not in file_hashes:
            actual = hashlib.sha256((source_root / path).read_bytes()).hexdigest()
            if actual != digest:
                raise ValueError(f"excluded source YAML bytes differ from inventory: {path}")
            file_hashes[path] = actual
        excluded_keys.add(key)
        excluded_rows.append({"identity": key, "source_sha256": digest,
                              "reason": item.get("reason")})
    return {"selected": selected, "excluded": excluded_rows,
            "selected_stage_count": len(selected), "excluded_stage_count": len(excluded_rows),
            "selected_source_file_count": selected_source_file_count,
            "hash_verified_source_file_count": len(file_hashes)}
