#!/usr/bin/env python3
"""Produce the byte-preserving method-only stage stream for modsec-unit-replay."""
from __future__ import annotations

import argparse
import json
import subprocess
from pathlib import Path

from adapter import parse_fixture


def encode(rules: bytes, fixture: Path, test_id: str) -> tuple[bytes, list[str]]:
    cases = parse_fixture(fixture.read_bytes(), fixture.name)
    matches = [item for item in cases if str(item.test_id) == test_id]
    if not matches:
        raise ValueError(f"test_id {test_id!r} not found")
    if len(matches) != 1:
        raise ValueError(f"test_id {test_id!r} is ambiguous ({len(matches)} cases)")
    case = matches[0]
    if not case.stages:
        raise ValueError("fixture has no stages")
    lines = ["RULES\t" + rules.hex()]
    unsupported: list[str] = []
    for index, stage in enumerate(case.stages):
        if stage.index != index:
            raise ValueError("malformed stage ordering")
        values = stage.input
        if "method" not in values:
            raise ValueError(f"stage {index}: missing method")
        method = values["method"]
        if not isinstance(method, str):
            raise ValueError(f"stage {index}: method is not text")
        unsupported.extend(f"stage_{index}:{field}" for field in sorted(set(values) - {"method"}))
        lines.append(f"STAGE\t{index}\t{method.encode('utf-8').hex()}")
        predictions = stage.predictions or {}
        if predictions:
            unsupported.append(f"stage_{index}:assertions_not_evaluated")
    return ("\n".join(lines) + "\n").encode("ascii"), unsupported


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("rules", type=Path)
    parser.add_argument("test_id")
    parser.add_argument("--runner", required=True, type=Path, help="built modsec-unit-replay executable")
    args = parser.parse_args()
    wire, unsupported = encode(args.rules.read_bytes(), args.fixture, args.test_id)
    result = subprocess.run([str(args.runner), "--stage"], input=wire, capture_output=True, check=False)
    report = {"test_id": args.test_id, "rules_bytes": args.rules.stat().st_size,
              "stage_output": result.stdout.decode("utf-8", errors="replace"),
              "stderr": result.stderr.decode("utf-8", errors="replace"),
              "returncode": result.returncode, "unsupported_or_unobserved": unsupported}
    print(json.dumps(report, indent=2))
    if result.returncode:
        raise SystemExit(result.returncode)


if __name__ == "__main__":
    main()
