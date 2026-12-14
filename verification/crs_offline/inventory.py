#!/usr/bin/env python3
"""Emit a deterministic structural inventory of FTW YAML fixture files."""

from __future__ import annotations

import hashlib
import json
import re
import sys
from pathlib import Path


TEST_ID = re.compile(r"^\s{2}-\s+test_id\s*:", re.MULTILINE)
STAGE_INPUT = re.compile(r"^\s{6}-\s+input\s*:", re.MULTILINE)


def inventory(root: Path) -> dict[str, object]:
    if not root.is_dir():
        raise ValueError(f"fixture directory does not exist: {root}")

    files: list[dict[str, object]] = []
    for path in sorted(root.rglob("*")):
        if path.is_file() and path.suffix.lower() in {".yaml", ".yml"}:
            raw = path.read_bytes()
            source = raw.decode("utf-8")
            files.append(
                {
                    "path": path.relative_to(root).as_posix(),
                    "sha256": hashlib.sha256(raw).hexdigest(),
                    "test_entries": len(TEST_ID.findall(source)),
                    "stage_inputs": len(STAGE_INPUT.findall(source)),
                }
            )
    return {
        "root": str(root),
        "yaml_file_count": len(files),
        "test_entry_count": sum(int(item["test_entries"]) for item in files),
        "stage_input_count": sum(int(item["stage_inputs"]) for item in files),
        "files": files,
    }


def main(arguments: list[str]) -> int:
    if len(arguments) != 2:
        print(f"usage: {Path(arguments[0]).name} FIXTURE_TESTS_DIRECTORY", file=sys.stderr)
        return 2
    try:
        result = inventory(Path(arguments[1]))
    except (OSError, UnicodeError, ValueError) as error:
        print(f"inventory error: {error}", file=sys.stderr)
        return 1
    json.dump(result, sys.stdout, ensure_ascii=False, indent=2)
    sys.stdout.write("\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
