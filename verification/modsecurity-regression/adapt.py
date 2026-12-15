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


def extract(path: Path, root: Path | None = None) -> list[dict[str, Any]]:
    """Extract one file. Case-shape errors reject this file; I/O/JSON errors
    are file-level failures. The caller supplies a stable inventory root when
    available; direct legacy calls use the file's parent.
    """
    raw = path.read_bytes()
    fixtures = json.loads(raw)
    if not isinstance(fixtures, list):
        raise ValueError(f"{path}: top-level fixture must be a JSON array")
    source = path.resolve().relative_to((root or path.parent).resolve()).as_posix()
    source_hash = hashlib.sha256(raw).hexdigest()
    records = []
    for index, fixture in enumerate(fixtures, start=1):
        if not isinstance(fixture, dict):
            raise ValueError(f"{path}: case {index} must be an object")
        if "expected" not in fixture:
            raise ValueError(f"{path}: case {index} has no upstream expected assertion")
        records.append({
            "case_id": f"{source}#{index}",
            "source": source,
            "source_sha256": source_hash,
            "ordinal": index,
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


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixtures", nargs="+", type=Path)
    parser.add_argument(
        "--root", type=Path, default=Path.cwd(),
        help="stable inventory root for relative case IDs (default: current directory)",
    )
    parser.add_argument("--output", type=Path, help="write JSONL records (default: stdout)")
    args = parser.parse_args(argv)
    # Root is intentionally independent of the invocation's fixture set:
    # adding/removing files must never rename an existing case.
    paths = sorted((path.resolve() for path in args.fixtures), key=lambda p: p.as_posix())
    root = args.root.resolve()
    records: list[dict[str, Any]] = []
    failures = 0
    for fixture in paths:
        try:
            records.extend(extract(fixture, root))
        except (OSError, ValueError, json.JSONDecodeError) as error:
            print(f"{fixture}: file failure: {error}", file=__import__("sys").stderr)
            failures += 1
    rendered = "".join(json.dumps(record, sort_keys=True) + "\n" for record in records)
    if args.output:
        args.output.write_text(rendered, encoding="utf-8")
    else:
        print(rendered, end="")
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
