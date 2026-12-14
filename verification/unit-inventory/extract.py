#!/usr/bin/env python3
"""Inventory pinned ModSecurity operator/transformation JSON fixtures."""
import argparse
import hashlib
import json
from pathlib import Path

CATEGORIES = ("operators", "transformations")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture_root", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    rows = []
    sources = []
    for category in CATEGORIES:
        root = args.fixture_root / category
        for path in sorted(root.rglob("*.json")):
            raw = path.read_bytes()
            cases = json.loads(raw)
            if not isinstance(cases, list):
                raise ValueError(f"expected a JSON array: {path}")
            relpath = f"{category}/{path.relative_to(root).as_posix()}"
            sources.append({
                "path": relpath,
                "sha256": hashlib.sha256(raw).hexdigest(),
                "case_count": len(cases),
            })
            for ordinal, case in enumerate(cases):
                if not isinstance(case, dict):
                    raise ValueError(f"expected case object: {path}[{ordinal}]")
                rows.append({
                    "category": category,
                    "source": relpath,
                    "ordinal": ordinal,
                    "case": case,
                })
    args.output.mkdir(parents=True, exist_ok=True)
    with (args.output / "cases.jsonl").open("w", encoding="utf-8", newline="\n") as out:
        for row in rows:
            out.write(json.dumps(row, ensure_ascii=False, separators=(",", ":")) + "\n")
    (args.output / "sources.json").write_text(
        json.dumps(sources, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(f"{len(sources)} source files; {len(rows)} cases")


if __name__ == "__main__":
    main()
