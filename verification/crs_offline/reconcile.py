#!/usr/bin/env python3
"""Reconcile declared case inventory with two terminal result projections."""
import argparse
import json
from collections import defaultdict
from pathlib import Path


def key(row):
    return tuple(row[name] for name in ("suite", "revision", "source", "ordinal", "hash"))


def load(path):
    try:
        return [json.loads(line) for line in Path(path).read_text(encoding="utf-8").splitlines() if line.strip()]
    except (OSError, json.JSONDecodeError) as exc:
        raise ValueError(f"invalid input {path}: {exc}") from exc


def reconcile(inventory, left, right, discovery):
    report = {"discovery_scope": discovery, "inventory_rows": len(inventory),
              "terminal_completeness": {}, "usable_comparisons": 0, "issues": []}
    def indexed(rows, label):
        result = defaultdict(list)
        for n, row in enumerate(rows, 1):
            try:
                k = key(row)
                # JSON identity fields are not necessarily hashable (arrays and
                # objects are valid JSON values). They cannot form a dictionary
                # key and must be reported rather than escaping reconciliation.
                hash(k)
            except (KeyError, TypeError, AttributeError):
                report["issues"].append({"type": "invalid_row", "side": label, "row": n,
                                         "detail": "missing or unhashable identity field"})
                continue
            result[k].append(row)
        for k, values in result.items():
            if len(values) > 1:
                report["issues"].append({"type": "duplicate", "side": label, "identity": list(k)})
        return result
    inv = indexed(inventory, "inventory")
    sides = {"left": indexed(left, "left"), "right": indexed(right, "right")}
    for label, rows in sides.items():
        report["terminal_completeness"][label] = {"rows": sum(map(len, rows.values())), "unique_keys": len(rows)}
        for k in rows.keys() - inv.keys():
            report["issues"].append({"type": "orphan", "side": label, "identity": list(k)})
    for k, declared in inv.items():
        if len(declared) != 1:
            continue
        observations = {}
        for side in ("left", "right"):
            rows = sides[side].get(k, [])
            if not rows:
                report["issues"].append({"type": "missing", "side": side, "identity": list(k)})
                continue
            if len(rows) != 1:
                continue
            row = rows[0]
            if row.get("error"):
                report["issues"].append({"type": "error", "side": side, "identity": list(k), "detail": row["error"]})
                continue
            observations[side] = row
        if len(observations) == 2:
            hashes = {side: observations[side].get("content_hash") for side in ("left", "right")}
            invalid_hashes = [side for side, value in hashes.items()
                              if not isinstance(value, str) or not value.strip()]
            for side in invalid_hashes:
                report["issues"].append({"type": "invalid_content_hash", "side": side,
                                         "identity": list(k),
                                         "detail": "missing or empty output content_hash"})
            if invalid_hashes:
                continue
            report["usable_comparisons"] += 1
            if hashes["left"] != hashes["right"]:
                report["issues"].append({"type": "content_mismatch", "identity": list(k)})
    # Explicitly distinguish a revision disagreement from unrelated missing rows.
    for side, rows in sides.items():
        for actual in rows:
            if actual in inv:
                continue
            if any(actual[0] == expected[0] and actual[2:] == expected[2:] for expected in inv):
                report["issues"].append({"type": "revision_mismatch", "side": side, "identity": list(actual)})
    report["discovery_valid"] = discovery in ("complete", "partial", "unknown")
    if not report["discovery_valid"]:
        report["issues"].append({"type": "invalid_discovery_scope", "value": discovery})
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inventory", required=True)
    parser.add_argument("--left", required=True)
    parser.add_argument("--right", required=True)
    parser.add_argument("--discovery", required=True)
    args = parser.parse_args()
    print(json.dumps(reconcile(load(args.inventory), load(args.left), load(args.right), args.discovery), indent=2))


if __name__ == "__main__":
    main()
