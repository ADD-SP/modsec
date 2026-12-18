#!/usr/bin/env python3
"""Compare quarantined inventory fields with untouched FTW YAML sources.

This is an evidence emitter only: it never rewrites an inventory or fixture and
never changes quarantine/admission decisions.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
from typing import Any

import yaml

_MISSING = object()


def canonical(value: Any) -> str:
    return json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":"))


def field_result(left: Any, right: Any) -> dict[str, Any]:
    if left is _MISSING or right is _MISSING:
        kind = "unknown"
    elif left == right:
        kind = "equal"
    elif isinstance(left, str) and isinstance(right, str) and left.strip() == right.strip():
        kind = "whitespace_only"
    elif type(left) is not type(right):
        kind = "scalar_type_mismatch"
    elif not isinstance(left, (dict, list)):
        kind = "scalar_mismatch"
    else:
        kind = "value_mismatch"
    return {"disposition": kind, "inventory": _evidence_value(left), "source": _evidence_value(right)}


def _evidence_value(value: Any) -> Any:
    return {"present": False} if value is _MISSING else {"present": True, "value": value}


def get_at(value: Any, *keys: Any) -> Any:
    for key in keys:
        if not isinstance(value, (dict, list)):
            return _MISSING
        try:
            value = value[key]
        except (KeyError, IndexError, TypeError):
            return _MISSING
    return value


def compare(identity_file: Path, inventory_paths: list[Path], root: Path) -> dict[str, Any]:
    ids = json.loads(identity_file.read_text())
    loaded = [json.loads(p.read_text()) for p in inventory_paths]
    rows = []
    for ident in ids["identities"]:
        name, ordinal, digest, stage_no = (ident[k] for k in ("path", "ordinal", "sha256", "stage_ordinal"))
        source_path = root / name
        raw = source_path.read_bytes()
        source_hash = hashlib.sha256(raw).hexdigest()
        if source_hash != digest:
            evidence = {
                f"inventory_{idx+1}": {
                    "identity_checks": {"source_hash": False},
                    "disposition": "held_source_hash_mismatch",
                }
                for idx, _ in enumerate(loaded)
            }
            rows.append({"identity": ident, "source_sha256": source_hash,
                         "source_hash_matches_identity": False,
                         "evidence": evidence,
                         "disposition": "held_source_hash_mismatch"})
            continue
        try:
            doc = yaml.safe_load(raw)
            test = doc["tests"][ordinal]
            stage = test["stages"][stage_no]
        except (yaml.YAMLError, UnicodeDecodeError, KeyError, IndexError, TypeError) as exc:
            rows.append({"identity": ident, "source_sha256": source_hash,
                         "source_hash_matches_identity": source_hash == digest,
                         "disposition": "source_decode_or_lookup_error", "error": str(exc)})
            continue
        evidence: dict[str, Any] = {}
        for idx, inv in enumerate(loaded):
            file_row = next((f for f in inv.get("files", []) if f.get("path") == name), None)
            inv_test = get_at(file_row, "tests", ordinal)
            inv_stage = get_at(inv_test, "stages", stage_no)
            expected_test = {"path": name, "ordinal": ordinal, "sha256": digest}
            expected_stage = {**expected_test, "stage_ordinal": stage_no}
            identity_checks = {
                "file": get_at(file_row, "identity") == {"path": name, "sha256": digest}
                    and get_at(file_row, "sha256") == digest,
                "test": get_at(inv_test, "identity") == expected_test
                    and get_at(inv_test, "ordinal") == ordinal
                    and get_at(inv_test, "source_sha256") == digest,
                "stage": get_at(inv_stage, "identity") == expected_stage
                    and get_at(inv_stage, "ordinal") == stage_no
                    and get_at(inv_stage, "source_sha256") == digest,
            }
            if not all(identity_checks.values()):
                evidence[f"inventory_{idx+1}"] = {
                    "identity_checks": identity_checks,
                    "disposition": "held_inventory_identity_mismatch",
                }
                continue
            fields = {
                "rule_id": (get_at(inv_test, "rule_id"), doc.get("rule_id")),
                "test_id": (get_at(inv_test, "test_id"), test.get("test_id")),
                "stage_input": (get_at(inv_stage, "input"), stage.get("input", {})),
                "expectation_present": (get_at(inv_stage, "expectation_present"), "output" in stage),
                "expectation": (get_at(inv_stage, "expectation"), stage.get("output")),
            }
            evidence[f"inventory_{idx+1}"] = {
                "identity_checks": identity_checks,
                "disposition": "comparable",
                "fields": {field: field_result(a, b) for field, (a, b) in fields.items()},
            }
        rows.append({"identity": ident, "source_sha256": source_hash,
                     "source_hash_matches_identity": source_hash == digest,
                     "evidence": evidence,
                     "disposition": "held_source_hash_mismatch" if source_hash != digest else "held_review_required"})
    return {"schema": "disputed-inventory-field-comparison/1", "identity_count": len(rows),
            "inputs": [str(p) for p in inventory_paths], "source_root": str(root), "cases": rows}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--identities", type=Path, default=Path(__file__).with_name("disputed_inventory_identities.json"))
    parser.add_argument("--inventory", type=Path, nargs=2, required=True, metavar=("LEFT", "RIGHT"))
    parser.add_argument("--source-root", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    result = compare(args.identities, args.inventory, args.source_root)
    args.output.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
