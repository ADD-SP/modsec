#!/usr/bin/env python3
"""Manifest-led report over existing regression batch outputs.

This bounded adapter reports source-identity coverage and delegates actual
paired stage comparisons to stage_projection; it never launches either engine.
"""
import argparse
import json
from pathlib import Path

from stage_projection import adapt_native_batch, adapt_rust_batch


def report(inventory, native_rows, rust_rows, declarations):
    """Join rows by full source identity; preserve missing, duplicate and orphan rows."""
    files = inventory.get("files", [])
    identities = set()
    for file in files:
        if not isinstance(file, dict):
            continue
        for test in file.get("tests", []):
            identity = test.get("identity") if isinstance(test, dict) else None
            if isinstance(identity, dict):
                identities.add((identity.get("path"), identity.get("sha256"), identity.get("ordinal")))
    result = {"mode": "reporting_only", "inventory_entries": files,
              "native_orphans": [], "rust_orphans": [], "matches": [], "declarations": declarations}
    def index(rows, side):
        found = {}
        for pos, row in enumerate(rows):
            if not isinstance(row, dict):
                result[side + "_orphans"].append({"index": pos, "raw": row, "reason": "malformed"})
                continue
            if side == "native":
                key = (row.get("relative_path"), row.get("source_sha256"), row.get("ordinal"))
            else:
                key = (row.get("path"), row.get("source_file_sha256"), row.get("ordinal"))
            found.setdefault(key, []).append((pos, row))
        return found
    native, rust = index(native_rows, "native"), index(rust_rows, "rust")
    for key in sorted(identities, key=repr):
        ns, rs = native.get(key, []), rust.get(key, [])
        result["matches"].append({"identity": key, "native_count": len(ns), "rust_count": len(rs),
                                  "native": [row for _, row in ns], "rust": [row for _, row in rs],
                                  "disposition": "unique_pair" if len(ns) == len(rs) == 1 else "missing_or_duplicate"})
    for side, mapping in (("native", native), ("rust", rust)):
        for key, rows in mapping.items():
            if key not in identities:
                result[side + "_orphans"].extend({"index": pos, "key": key, "raw": row} for pos, row in rows)
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("inventory", type=Path)
    parser.add_argument("native", type=Path)
    parser.add_argument("rust", type=Path)
    parser.add_argument("declarations", type=Path, help="explicit producer/config/transaction bindings")
    args = parser.parse_args()
    # JSONL producer outputs retain every source record, including failures.
    load = lambda p: [json.loads(line) for line in p.read_text().splitlines() if line.strip()]
    output = report(json.loads(args.inventory.read_text()), load(args.native), load(args.rust),
                    json.loads(args.declarations.read_text()))
    json.dump(output, __import__("sys").stdout, indent=2)
    print()


if __name__ == "__main__":
    main()
