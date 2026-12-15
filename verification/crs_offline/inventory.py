#!/usr/bin/env python3
"""Emit a deterministic, failure-preserving structural FTW inventory."""

from __future__ import annotations

import hashlib
import json
import sys
from pathlib import Path

from adapter import FixtureError, parse_fixture


def inventory(root: Path) -> dict[str, object]:
    if not root.is_dir():
        raise ValueError(f"fixture directory does not exist: {root}")

    files: list[dict[str, object]] = []
    for path in sorted(root.rglob("*"), key=lambda item: item.relative_to(root).as_posix()):
        if not path.is_file() or path.suffix.lower() not in {".yaml", ".yml"}:
            continue
        relative = path.relative_to(root).as_posix()
        record: dict[str, object] = {"path": relative}
        try:
            raw = path.read_bytes()
        except OSError as error:
            record.update(status="read_error", error=f"{type(error).__name__}: {error}")
            files.append(record)
            continue
        digest = hashlib.sha256(raw).hexdigest()
        record["sha256"] = digest
        record["identity"] = {"path": relative, "sha256": digest}
        record["status"] = "parsed"
        try:
            cases = parse_fixture(raw, relative)
        except FixtureError as error:
            message = str(error)
            status = "parse_error" if "YAML parse failed" in message else "unsupported"
            record.update(status=status, error=message, tests=[])
            files.append(record)
            continue
        tests: list[dict[str, object]] = []
        for ordinal, case in enumerate(cases):
            test_identity = {"path": relative, "ordinal": ordinal, "sha256": digest}
            tests.append({
                "ordinal": ordinal,
                "identity": test_identity,
                "source": case.source,
                "source_sha256": digest,
                "rule_id": case.rule_id,
                "test_id": case.test_id,
                "status": "parsed",
                "stages": [{
                    "ordinal": stage.index,
                    "identity": {**test_identity, "stage_ordinal": stage.index},
                    "source": stage.source,
                    "source_sha256": digest,
                    "input": dict(stage.input),
                    "expectation_present": stage.predictions_present,
                    "expectation": stage.predictions,
                    "status": "parsed",
                } for stage in case.stages],
            })
        record.update(test_count=len(tests), stage_count=sum(len(test["stages"]) for test in tests), tests=tests)
        files.append(record)
    return {
        "root": str(root), "yaml_file_count": len(files),
        "test_entry_count": sum(int(item.get("test_count", 0)) for item in files),
        "stage_input_count": sum(int(item.get("stage_count", 0)) for item in files),
        "files": files,
    }


def main(arguments: list[str]) -> int:
    if len(arguments) != 2:
        print(f"usage: {Path(arguments[0]).name} FIXTURE_TESTS_DIRECTORY", file=sys.stderr)
        return 2
    try:
        result = inventory(Path(arguments[1]))
    except (OSError, ValueError) as error:
        print(f"inventory error: {error}", file=sys.stderr)
        return 1
    json.dump(result, sys.stdout, ensure_ascii=False, indent=2)
    sys.stdout.write("\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
