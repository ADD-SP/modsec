#!/usr/bin/env python3
"""Compare paired, locally captured ModSecurity observation records.

This module deliberately consumes observations, not rules or live traffic. See
docs/verification-west.{en,zh}.md for the versioned adapter contract.
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any


# Every transaction adapter must explicitly report every §5.4 observable class.
# Empty values are valid when the adapter observed that no event/value occurred.
REQUIRED_OBSERVATIONS = (
    "lifecycle", "rules", "variables", "effects", "intervention", "logs",
    "persistent_state",
)


def _compare_values(left: Any, right: Any, path: str, differences: list[dict[str, Any]]) -> None:
    if type(left) is not type(right):
        differences.append({"path": path, "reference": left, "candidate": right, "reason": "type_or_value"})
    elif isinstance(left, dict):
        for key in sorted(left.keys() | right.keys()):
            if key not in left or key not in right:
                differences.append({"path": f"{path}/{key}", "reference": left.get(key), "candidate": right.get(key), "reason": "missing_field"})
            else:
                _compare_values(left[key], right[key], f"{path}/{key}", differences)
    elif isinstance(left, list):
        if len(left) != len(right):
            differences.append({"path": path, "reference": left, "candidate": right, "reason": "ordered_list_length"})
        for i, (a, b) in enumerate(zip(left, right)):
            _compare_values(a, b, f"{path}/{i}", differences)
    elif left != right:
        differences.append({"path": path, "reference": left, "candidate": right, "reason": "value"})


def compare(pair: Any) -> dict[str, Any]:
    """Return a report; absent/incomplete observations are inconclusive."""
    report: dict[str, Any] = {"schema_version": 1, "case_id": None, "status": "inconclusive", "differences": [], "raw": pair}
    if not isinstance(pair, dict) or type(pair.get("schema_version")) is not int or pair["schema_version"] != 1:
        report["reason"] = "expected schema_version 1 paired record"
        return report
    report["case_id"] = pair.get("case_id")
    sides = (pair.get("reference"), pair.get("candidate"))
    if not all(isinstance(s, dict) for s in sides):
        report["reason"] = "both reference and candidate observations are required"
        return report
    for label, side in zip(("reference", "candidate"), sides):
        if not isinstance(side.get("load"), dict) or type(side["load"].get("accepted")) is not bool:
            report["reason"] = f"{label} load.accepted is missing or not boolean"
            return report
        if side["load"]["accepted"] is False:
            reasons = side["load"].get("rejection_reasons")
            if not isinstance(reasons, list) or not reasons:
                report["reason"] = f"{label} rejected load requires non-empty rejection_reasons"
                return report
            for i, reason in enumerate(reasons):
                if not isinstance(reason, dict) or not any(
                    isinstance(reason.get(key), str) and reason[key].strip()
                    for key in ("category", "code")
                ):
                    report["reason"] = (
                        f"{label} rejection_reasons[{i}] requires a non-empty category or code"
                    )
                    return report
        if not isinstance(side.get("transactions"), list):
            report["reason"] = f"{label} transactions must be an ordered list (use [] when none)"
            return report
        seen_ids: set[str] = set()
        for i, txn in enumerate(side["transactions"]):
            if not isinstance(txn, dict) or not isinstance(txn.get("transaction_id"), str) or not txn["transaction_id"].strip():
                report["reason"] = f"{label} transaction {i} requires a non-empty transaction_id"
                return report
            if txn["transaction_id"] in seen_ids:
                report["reason"] = f"{label} transaction_id values must be unique"
                return report
            seen_ids.add(txn["transaction_id"])
            observations = txn.get("observations")
            if not isinstance(observations, dict) or any(key not in observations for key in REQUIRED_OBSERVATIONS):
                report["reason"] = f"{label} transaction {i} observations must include all required §5.4 classes"
                return report
            coverage = txn.get("coverage")
            if not isinstance(coverage, list) or any(not isinstance(item, str) for item in coverage) or set(coverage) != set(REQUIRED_OBSERVATIONS) or len(coverage) != len(REQUIRED_OBSERVATIONS):
                report["reason"] = f"{label} transaction {i} coverage must declare each required §5.4 class exactly once"
                return report
    diffs: list[dict[str, Any]] = report["differences"]
    for field in ("accepted", "rejection_reasons"):
        # Rejection reasons are semantically relevant; adapters should supply
        # stable categories, not engine-specific prose.
        a, b = sides[0]["load"], sides[1]["load"]
        if field == "rejection_reasons" and a["accepted"] and b["accepted"]:
            continue
        if field not in a or field not in b:
            diffs.append({"path": f"/load/{field}", "reason": "missing_field"})
        else:
            _compare_values(a[field], b[field], f"/load/{field}", diffs)
    if len(sides[0]["transactions"]) != len(sides[1]["transactions"]):
        diffs.append({"path": "/transactions", "reason": "ordered_list_length", "reference": len(sides[0]["transactions"]), "candidate": len(sides[1]["transactions"])})
    for i, (a, b) in enumerate(zip(sides[0]["transactions"], sides[1]["transactions"])):
        _compare_values(a["transaction_id"], b["transaction_id"], f"/transactions/{i}/transaction_id", diffs)
        _compare_values(a["observations"], b["observations"], f"/transactions/{i}/observations", diffs)
    report["status"] = "compatible" if not diffs else "different"
    return report


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", nargs="?", default="-", help="one JSON record, or JSONL when --jsonl (default: stdin)")
    parser.add_argument("--jsonl", action="store_true", help="compare each input line independently")
    parser.add_argument("-o", "--output", help="write JSON report (default: stdout)")
    args = parser.parse_args()
    source = sys.stdin if args.input == "-" else Path(args.input).open(encoding="utf-8")
    try:
        if args.jsonl:
            results = [compare(json.loads(line)) for line in source if line.strip()]
            rendered = "".join(json.dumps(r, ensure_ascii=False, sort_keys=True) + "\n" for r in results)
        else:
            rendered = json.dumps(compare(json.load(source)), ensure_ascii=False, indent=2, sort_keys=True) + "\n"
    finally:
        if source is not sys.stdin:
            source.close()
    if args.output:
        Path(args.output).write_text(rendered, encoding="utf-8")
    else:
        sys.stdout.write(rendered)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
