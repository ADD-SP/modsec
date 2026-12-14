"""Metadata-only inventory for the official ModSecurity test tree."""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

AUXILIARY = "test/test-cases/data/GeoIP2-City-Test-source.json"


def census(root: Path) -> dict[str, object]:
    """Inventory JSON files, original array ordinals, and default-runner membership."""
    root = Path(root)
    suite = (root / "test/test-suite.in").read_text(encoding="utf-8")
    runner = {line[len("TESTS+="):] for line in suite.splitlines()
              if line.startswith("TESTS+=")}
    files = sorted((root / "test/test-cases").rglob("*.json"),
                   key=lambda path: path.relative_to(root).as_posix())
    sources: list[dict[str, object]] = []
    cases: list[dict[str, object]] = []
    auxiliaries: list[str] = []
    for path in files:
        rel = path.relative_to(root).as_posix()
        data = path.read_bytes()
        digest = hashlib.sha256(data).hexdigest()
        rows = json.loads(data)
        if not isinstance(rows, list):
            raise ValueError(f"JSON source is not an array: {rel}")
        auxiliary = rel == AUXILIARY
        if auxiliary:
            auxiliaries.append(rel)
        else:
            cases.extend({"source_path": rel, "ordinal": ordinal,
                          "source_sha256": digest}
                         for ordinal in range(len(rows)))
        sources.append({"path": rel, "sha256": digest,
                        "rows": 0 if auxiliary else len(rows),
                        "auxiliary_resource": auxiliary,
                        "in_default_runner": rel in runner})
    case_paths = {item["path"] for item in sources if not item["auxiliary_resource"]}
    # Reconcile the default runner against every discovered case source in both directions.
    if runner - {item["path"] for item in sources}:
        stale_runner_paths = sorted(runner - {item["path"] for item in sources})
    else:
        stale_runner_paths = []
    return {"sources": sources, "cases": cases,
            "unlisted_cases": sorted(case_paths - runner),
            "stale_runner_paths": stale_runner_paths,
            "auxiliary_paths": auxiliaries}


def main(argv: list[str] | None = None) -> int:
    """Export deterministic census JSON without exposing source payloads."""
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path, help="unmodified ModSecurity v3.0.17 source root")
    parser.add_argument("-o", "--output", type=Path, help="output JSON path (default: stdout)")
    args = parser.parse_args(argv)
    result = census(args.root)
    rendered = json.dumps(result, ensure_ascii=False, indent=2, sort_keys=True) + "\n"
    if args.output is None:
        print(rendered, end="")
    else:
        args.output.write_text(rendered, encoding="utf-8", newline="\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
