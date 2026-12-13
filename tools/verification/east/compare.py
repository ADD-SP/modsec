#!/usr/bin/env python3
"""Compare paired, adapter-produced ModSecurity observations (JSON Lines)."""

import argparse
import json
import sys
from typing import Any


def _json_equal(left: Any, right: Any) -> bool:
    """Compare JSON values without Python's bool/int or int/float coercions."""
    if type(left) is not type(right):
        return False
    if isinstance(left, dict):
        return (left.keys() == right.keys()
                and all(_json_equal(left[key], right[key]) for key in left))
    if isinstance(left, list):
        return (len(left) == len(right)
                and all(_json_equal(a, b) for a, b in zip(left, right)))
    return left == right


def compare_case(case: Any) -> dict[str, Any]:
    """Return a conservative verdict; absent required observations are inconclusive."""
    result = {"case_id": case.get("case_id") if isinstance(case, dict) else None,
              "verdict": "inconclusive", "differences": [], "raw": case}
    if (not isinstance(case, dict)
            or type(case.get("schema_version")) is not int
            or case["schema_version"] != 1):
        result["differences"].append({"path": "$", "reason": "invalid_record_or_schema"})
        return result
    identity = case.get("identity")
    identity_fields = ("rules", "configuration", "initial_state", "inputs")
    if (not isinstance(case.get("case_id"), str) or not case["case_id"]
            or not isinstance(identity, dict)
            or any(not isinstance(identity.get(key), str) or not identity[key] for key in identity_fields)):
        result["differences"].append({"path": "$.identity", "reason": "missing_or_invalid_case_identity"})
        return result
    sides = case.get("sides")
    if not isinstance(sides, dict) or not all(isinstance(sides.get(k), dict) for k in ("reference", "candidate")):
        result["differences"].append({"path": "$.sides", "reason": "missing_side_observation"})
        return result
    a, b = sides["reference"], sides["candidate"]
    required = ("load", "transactions")
    missing = [f"$.sides.{side}.{key}" for side, obj in (("reference", a), ("candidate", b))
               for key in required if key not in obj or obj[key] is None]
    if missing:
        result["differences"].extend({"path": p, "reason": "missing_observation"} for p in missing)
        return result
    if not isinstance(a["load"], dict) or not isinstance(b["load"], dict):
        result["differences"].append({"path": "$.sides.*.load", "reason": "invalid_load_observation"})
        return result
    if not isinstance(a["load"].get("accepted"), bool) or not isinstance(b["load"].get("accepted"), bool):
        result["differences"].append({"path": "$.sides.*.load.accepted", "reason": "missing_or_invalid_acceptance"})
        return result
    diffs = result["differences"]
    invalid = False
    def invalid_observation(path: str, reason: str) -> None:
        nonlocal invalid
        invalid = True
        diffs.append({"path": path, "reason": reason})
    if not _json_equal(a["load"]["accepted"], b["load"]["accepted"]):
        diffs.append({"path": "$.load.accepted", "reason": "load_acceptance_mismatch",
                      "reference": a["load"]["accepted"], "candidate": b["load"]["accepted"]})
    elif not a["load"]["accepted"]:
        for k in ("rejection_reason", "load_effect"):
            if k not in a["load"] or k not in b["load"] or a["load"][k] is None or b["load"][k] is None:
                invalid_observation(f"$.load.{k}", "missing_rejection_observation")
            elif k == "rejection_reason" and (not isinstance(a["load"][k], str) or not isinstance(b["load"][k], str) or not a["load"][k] or not b["load"][k]):
                invalid_observation(f"$.load.{k}", "invalid_rejection_observation")
            elif k == "load_effect" and (not isinstance(a["load"][k], (dict, list, str, int, float, bool)) or not isinstance(b["load"][k], (dict, list, str, int, float, bool))):
                invalid_observation(f"$.load.{k}", "invalid_rejection_observation")
            elif not _json_equal(a["load"][k], b["load"][k]):
                diffs.append({"path": f"$.load.{k}", "reason": "rejection_observation_mismatch",
                              "reference": a["load"][k], "candidate": b["load"][k]})
    ta, tb = a["transactions"], b["transactions"]
    if not isinstance(ta, list) or not isinstance(tb, list):
        invalid_observation("$.transactions", "invalid_transaction_sequence")
    else:
        for side_name, transactions in (("reference", ta), ("candidate", tb)):
            if any(not isinstance(transaction, dict) for transaction in transactions):
                invalid_observation(f"$.sides.{side_name}.transactions", "invalid_transaction_record")
        if len(ta) != len(tb):
            diffs.append({"path": "$.transactions", "reason": "transaction_count_mismatch",
                          "reference": len(ta), "candidate": len(tb)})
        for i, (left, right) in enumerate(zip(ta, tb)):
            for key in ("transaction_id", "observations", "effects"):
                path = f"$.transactions[{i}].{key}"
                if not isinstance(left, dict) or key not in left or left[key] is None or not isinstance(right, dict) or key not in right or right[key] is None:
                    invalid_observation(path, "missing_transaction_observation")
                elif key == "transaction_id" and (not isinstance(left[key], str) or not left[key] or not isinstance(right[key], str) or not right[key]):
                    invalid_observation(path, "invalid_transaction_observation")
                elif key == "observations" and (not isinstance(left[key], dict) or not isinstance(right[key], dict)):
                    invalid_observation(path, "invalid_transaction_observation")
                elif key == "effects" and (not isinstance(left[key], list) or not isinstance(right[key], list)):
                    invalid_observation(path, "invalid_transaction_observation")
                elif not _json_equal(left[key], right[key]):
                    reason = "ordered_effect_mismatch" if key == "effects" else "transaction_observation_mismatch"
                    diffs.append({"path": path, "reason": reason, "reference": left[key], "candidate": right[key]})
    result["verdict"] = "inconclusive" if invalid else ("different" if diffs else "compatible")
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", nargs="?", default="-", help="JSONL input file (default stdin)")
    args = parser.parse_args()
    stream = sys.stdin if args.input == "-" else open(args.input, encoding="utf-8")
    try:
        for number, line in enumerate(stream, 1):
            if not line.strip():
                continue
            try:
                record = json.loads(line)
                outcome = compare_case(record)
            except (json.JSONDecodeError, AttributeError) as exc:
                outcome = {"case_id": None, "verdict": "inconclusive", "differences": [
                    {"path": f"$line[{number}]", "reason": "invalid_json", "detail": str(exc)}], "raw_line": line.rstrip("\n")}
            print(json.dumps(outcome, ensure_ascii=False, separators=(",", ":")))
    finally:
        if stream is not sys.stdin:
            stream.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
