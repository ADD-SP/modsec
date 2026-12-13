#!/usr/bin/env python3
"""Inventory official suites and emit honest per-case adapter evidence.

This deliberately does not modify upstream fixtures. A case is only called
executed when a runner implementing the JSON-lines protocol is supplied.
"""
import argparse
import hashlib
import json
from pathlib import Path
import sys


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def discover(root, suite):
    root = Path(root)
    if suite == "crs":
        paths = sorted((root / "tests/regression/tests").rglob("*.yaml"))
        cases = []
        for p in paths:
            try:
                import yaml
                doc = yaml.safe_load(p.read_text()) or {}
                tests = doc.get("tests", [])
            except ImportError:
                tests = []
            except Exception as exc:
                cases.append((p, p.stem, "inventory_error: " + str(exc), None))
                continue
            if tests:
                for t in tests:
                    cases.append((p, str(t.get("test_id", "unknown")), None, t))
            else:
                cases.append((p, "file", "cannot_expand_yaml_cases_without_PyYAML", None))
        return cases
    base = root / "test/test-cases"
    patterns = ("*.json", "*.conf", "*.rules", "*.txt")
    paths = sorted(p for pattern in patterns for p in base.rglob(pattern)
                   if ".git" not in p.parts)
    return [(p, p.relative_to(base).as_posix(), None, None) for p in paths]


def run(command, case):
    """Invoke runner once per case; stdin/stdout are one JSON object each."""
    import subprocess
    payload = json.dumps(case, ensure_ascii=False) + "\n"
    proc = subprocess.run(command, input=payload, text=True, capture_output=True)
    if proc.returncode:
        return {"status": "runner_error", "exit_code": proc.returncode,
                "stderr": proc.stderr}
    try:
        result = json.loads(proc.stdout)
    except Exception as exc:
        return {"status": "runner_error", "error": str(exc), "stdout": proc.stdout}
    return {"status": "executed", "result": result}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("suite", choices=("modsecurity", "crs"))
    ap.add_argument("root", type=Path)
    ap.add_argument("--runner", nargs="+", help="JSON-lines runner command")
    ap.add_argument("--output", type=Path, default=Path("evidence.jsonl"))
    args = ap.parse_args()
    root = args.root.resolve()
    cases = discover(root, "crs" if args.suite == "crs" else "modsecurity")
    if not cases:
        ap.error("no cases discovered; check the pinned source checkout")
    with args.output.open("w") as out:
        for path, case_id, issue, expected in cases:
            record = {"suite": args.suite, "case_id": case_id,
                      "source": str(path.relative_to(root)), "source_sha256": digest(path),
                      "expected": expected if expected is not None else
                      {"evidence": "unchanged upstream fixture", "file": str(path)},
                      "actual": {"status": "unsupported", "reason": issue or "runner_not_supplied"},
                      "assertion": "not_run", "compatibility": "undetermined"}
            if args.runner and not issue:
                record["actual"] = run(args.runner, record)
                record["assertion"] = "runner_result_recorded" if record["actual"]["status"] == "executed" else "not_run"
            out.write(json.dumps(record, sort_keys=True, ensure_ascii=False) + "\n")
    print(json.dumps({"suite": args.suite, "cases": len(cases), "output": str(args.output)}))


if __name__ == "__main__":
    main()
