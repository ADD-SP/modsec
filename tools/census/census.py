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
    return {"sources": sources, "cases": cases,
            "unlisted_cases": sorted(case_paths - runner),
            "stale_runner_paths": sorted(runner - case_paths),
            "auxiliary_paths": auxiliaries}
