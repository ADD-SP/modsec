#!/usr/bin/env python3
"""Extract immutable ModSecurity regression fixtures into auditable case records.

This is a staging adapter, not an execution or compatibility verdict. It reads the
upstream JSON verbatim and never rewrites source fixtures or their assertions.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
from typing import Any


def extract(path: Path) -> list[dict[str, Any]]:
    raw = path.read_bytes()
    fixtures = json.loads(raw)
    if not isinstance(fixtures, list):
        raise ValueError(f"{path}: top-level fixture must be a JSON array")
    records = []
    for index, fixture in enumerate(fixtures, start=1):
        if not isinstance(fixture, dict):
            raise ValueError(f"{path}: case {index} must be an object")
        if "expected" not in fixture:
            raise ValueError(f"{path}: case {index} has no upstream expected assertion")
        records.append({
            "case_id": f"{path.name}:{index}",
            "source": str(path),
            "source_sha256": hashlib.sha256(raw).hexdigest(),
            "input": {key: fixture.get(key) for key in ("rules", "client", "server", "request", "response")},
            "expected": fixture["expected"],
            # Retain every upstream field (including execution controls and
            # optional metadata) without interpreting or filtering it.
            "metadata": fixture,
            # Actual results are populated only by a future public-API runner.
            "actual": {"status": "not_run"},
            "assertion": "not_run",
        })
    return records


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixtures", nargs="+", type=Path)
    parser.add_argument("--output", type=Path, help="write JSONL records (default: stdout)")
    args = parser.parse_args()
    records = [record for fixture in args.fixtures for record in extract(fixture)]
    rendered = "".join(json.dumps(record, sort_keys=True) + "\n" for record in records)
    if args.output:
        args.output.write_text(rendered, encoding="utf-8")
    else:
        print(rendered, end="")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
