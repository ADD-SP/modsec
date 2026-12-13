#!/usr/bin/env python3
"""Offline batch transport for a separately-built official lexer observer.

This adapter does not parse, normalize, compare, or decide compatibility.
"""
import argparse
import json
import os
import subprocess
import sys
from pathlib import Path


def run(executable: str, cases: Path, evidence: Path) -> int:
    evidence.mkdir(parents=True, exist_ok=True)
    if any(evidence.iterdir()):
        print("evidence directory must be empty", file=sys.stderr)
        return 2
    batch_status = 0
    with cases.open("rb") as source:
        for number, raw in enumerate(source, 1):
            if not raw.strip():
                continue
            try:
                case = json.loads(raw)
                if not isinstance(case, dict) or not isinstance(case.get("source"), str):
                    raise ValueError("each JSONL record requires a string 'source'")
                source_bytes = case["source"].encode("utf-8")
            except (UnicodeDecodeError, json.JSONDecodeError, ValueError) as error:
                print(f"line {number}: {error}", file=sys.stderr)
                return 2
            stem = f"case-{number:08d}"
            (evidence / f"{stem}.input").write_bytes(raw)
            result = subprocess.run([executable], input=source_bytes,
                                    stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                    check=False)
            (evidence / f"{stem}.stdout").write_bytes(result.stdout)
            (evidence / f"{stem}.stderr").write_bytes(result.stderr)
            (evidence / f"{stem}.status").write_text(str(result.returncode) + "\n", encoding="ascii")
            if result.returncode:
                print(f"observer failed on line {number} (status {result.returncode}); evidence retained", file=sys.stderr)
                batch_status = batch_status or result.returncode
    return batch_status


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--observer", required=True, help="instrumented reference lexer executable")
    parser.add_argument("--cases", required=True, type=Path, help="JSONL with source string per record")
    parser.add_argument("--evidence", required=True, type=Path, help="new or existing evidence directory")
    args = parser.parse_args()
    if not os.path.isfile(args.observer) or not os.access(args.observer, os.X_OK):
        parser.error("--observer must name an executable file")
    return run(args.observer, args.cases, args.evidence)


if __name__ == "__main__":
    raise SystemExit(main())
