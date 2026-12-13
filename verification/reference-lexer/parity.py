#!/usr/bin/env python3
"""Compare pristine and instrumented reference commands on identical stdin cases.

This checks only captured process behavior (status/stdout/stderr); it does not
prove parser state equivalence or qualify an observer for formal use.
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path


def run(cases: Path, pristine: list[str], instrumented: list[str], evidence: Path) -> int:
    evidence.mkdir(parents=True, exist_ok=True)
    if any(evidence.iterdir()):
        print("evidence directory must be empty", file=sys.stderr)
        return 2
    summary = []
    with cases.open("rb") as stream:
        for number, raw in enumerate(stream, 1):
            if not raw.strip():
                continue
            try:
                case = json.loads(raw)
                if not isinstance(case, dict) or not isinstance(case.get("source"), str):
                    raise ValueError("each JSONL record requires a string 'source'")
                payload = case["source"].encode("utf-8")
            except (UnicodeDecodeError, json.JSONDecodeError, ValueError) as error:
                print(f"line {number}: {error}", file=sys.stderr)
                return 2
            stem = f"case-{number:08d}"
            (evidence / f"{stem}.input").write_bytes(raw)
            results = []
            for label, command in (("pristine", pristine), ("instrumented", instrumented)):
                result = subprocess.run(command, input=payload, stdout=subprocess.PIPE,
                                        stderr=subprocess.PIPE, check=False)
                (evidence / f"{stem}.{label}.stdout").write_bytes(result.stdout)
                (evidence / f"{stem}.{label}.stderr").write_bytes(result.stderr)
                (evidence / f"{stem}.{label}.status").write_text(
                    f"{result.returncode}\n", encoding="ascii")
                results.append((result.returncode, result.stdout, result.stderr))
            equal = results[0] == results[1]
            summary.append({"line": number, "equal": equal})
    (evidence / "parity.json").write_text(
        json.dumps({"cases": summary, "all_equal": all(item["equal"] for item in summary)},
                   indent=2) + "\n", encoding="utf-8")
    return 0 if summary and all(item["equal"] for item in summary) else 1


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cases", required=True, type=Path)
    parser.add_argument("--evidence", required=True, type=Path)
    parser.add_argument("--pristine", required=True, nargs="+", help="argv for pristine CLI")
    parser.add_argument("--instrumented", required=True, nargs="+", help="argv for instrumented CLI")
    args = parser.parse_args()
    return run(args.cases, args.pristine, args.instrumented, args.evidence)


if __name__ == "__main__":
    raise SystemExit(main())
