#!/usr/bin/env python3
"""Isolated batch adapter for local synthetic rule-load fixtures only."""
import argparse
import json
import os
import pathlib
import subprocess
import sys
import tempfile


DEFAULT_TIMEOUT_SECONDS = 30.0


def run_case(case, executable, timeout=DEFAULT_TIMEOUT_SECONDS):
    if not isinstance(case, dict) or not isinstance(case.get("id"), str) or not case["id"]:
        raise ValueError("each JSONL record requires a nonempty string id")
    rules = case.get("rules")
    if not isinstance(rules, str):
        raise ValueError("each JSONL record requires rules as a string")
    # Never accept caller-selected paths, arguments, or configurations.
    with tempfile.TemporaryDirectory(prefix="modsec-reference-case-") as temp:
        rule_file = pathlib.Path(temp) / "fixture.conf"
        rule_file.write_text(rules, encoding="utf-8")
        try:
            proc = subprocess.run([executable, str(rule_file)], cwd=temp,
                                  capture_output=True, text=True, check=False,
                                  timeout=timeout)
            return {"id": case["id"], "returncode": proc.returncode,
                    "stdout": proc.stdout, "stderr": proc.stderr}
        except OSError as error:
            return {"id": case["id"], "returncode": None, "stdout": "", "stderr": str(error)}
        except subprocess.TimeoutExpired as error:
            def partial(value):
                if isinstance(value, bytes):
                    return value.decode("utf-8", errors="replace")
                return value or ""
            return {"id": case["id"], "returncode": None,
                    "stdout": partial(error.stdout), "stderr": partial(error.stderr),
                    "timed_out": True, "timeout_seconds": timeout}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--executable", default=os.environ.get("MODSEC_RULES_CHECK", "modsec-rules-check"))
    parser.add_argument("--timeout", type=float, default=DEFAULT_TIMEOUT_SECONDS,
                        help="maximum seconds allowed for one case (default: 30)")
    args = parser.parse_args()
    if args.timeout <= 0:
        parser.error("--timeout must be positive")
    for line_number, line in enumerate(sys.stdin, 1):
        if not line.strip():
            continue
        try:
            case = json.loads(line)
            result = run_case(case, args.executable, args.timeout)
        except (json.JSONDecodeError, ValueError) as error:
            result = {"id": None, "input_line": line_number, "adapter_error": str(error)}
        print(json.dumps(result, ensure_ascii=False), flush=True)

if __name__ == "__main__":
    main()
