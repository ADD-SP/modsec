#!/usr/bin/env python3
"""Replay original local regression JSON records and retain a source index."""
import json
import pathlib
import re
import subprocess
import sys


def failure_category(reason):
    if "reference rejected fixture rules" in reason:
        return "reference_load_rejection"
    if "expected HTTP " in reason and ", observed " in reason:
        return "http_assertion_mismatch"
    if "runner not found" in reason or "runner returned" in reason or "stage observations" in reason:
        return "adapter_runner_error"
    if "request setup failed" in reason or "header rejected" in reason or "body append failed" in reason:
        return "adapter_transaction_error"
    return "adapter_or_unclassified_error"

SINGLE = pathlib.Path(__file__).with_name("run_fixture.py")


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: run_batch.py REGRESSION_DIRECTORY")
    root = pathlib.Path(sys.argv[1]).resolve()
    if not root.is_dir():
        raise SystemExit(f"not a fixture directory: {root}")
    totals = {"cases": 0, "observed": 0, "unhandled": 0, "failures": 0}
    for path in sorted(root.rglob("*.json")):
        try:
            records = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, UnicodeError, json.JSONDecodeError) as error:
            print(json.dumps({"source": str(path), "status": "unhandled", "reason": str(error)}))
            totals["unhandled"] += 1
            continue
        if not isinstance(records, list):
            print(json.dumps({"source": str(path), "status": "unhandled", "reason": "root is not record list"}))
            totals["unhandled"] += 1
            continue
        for index, record in enumerate(records):
            totals["cases"] += 1
            result = subprocess.run([sys.executable, str(SINGLE), str(path), str(index)],
                                    text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            source = f"{path}:{index}"
            if result.returncode == 0:
                observation = json.loads(result.stdout)
                item = {"source": source, "status": "observed", "raw_case": record,
                        "observation": observation}
                expected = record.get("expected", {}) if isinstance(record, dict) else {}
                parser_error = expected.get("parser_error") if isinstance(expected, dict) else None
                if isinstance(parser_error, str) and parser_error:
                    item.update({"status": "failure", "category": "expected_parser_error_but_loaded",
                                 "expected_parser_error_regex": parser_error,
                                 "actual_parser_error": None, "assertion": "mismatch"})
                    totals["failures"] += 1
                else:
                    # The native probe currently exposes stage outcomes and
                    # rule-message callbacks, not debug/error/audit log files
                    # or redirect URL. Do not count these assertions as passes.
                    unavailable = {}
                    for key in ("debug_log", "error_log", "audit_log", "redirect_url"):
                        if key in expected:
                            unavailable[key] = {"expected": expected[key],
                                                "assertion": "unavailable_evidence"}
                    item["expected_assertions"] = unavailable
                    item["unverified_expected_fields"] = sorted(unavailable)
                    totals["observed"] += 1
            else:
                message = result.stderr.strip()
                unsupported = message.startswith("unsupported ") or "native reference runner not found" in message
                item = {"source": source, "status": "unhandled" if unsupported else "failure",
                        "raw_case": record, "reason": message}
                if not unsupported:
                    category = failure_category(message)
                    if category == "reference_load_rejection":
                        expected = record.get("expected", {}) if isinstance(record, dict) else {}
                        parser_error = expected.get("parser_error") if isinstance(expected, dict) else None
                        actual = message.partition("parser_error=")[2]
                        item["actual_parser_error"] = actual
                        if isinstance(parser_error, str) and parser_error:
                            item["expected_parser_error_regex"] = parser_error
                            try:
                                matched = re.search(parser_error, actual) is not None
                            except re.error as error:
                                matched = None
                                item["assertion_error"] = f"invalid upstream regex: {error}"
                            item["assertion"] = ("matched" if matched else "mismatch" if matched is False
                                                  else "unvalidated")
                            item["category"] = ("expected_parser_error_match" if matched is True else
                                                 "expected_parser_error_mismatch" if matched is False else
                                                 "expected_parser_error_unvalidated")
                        else:
                            item["assertion"] = "missing"
                            item["category"] = "unexpected_reference_load_rejection"
                    else:
                        item["category"] = category
                totals["unhandled" if unsupported else "failures"] += 1
            print(json.dumps(item, sort_keys=True))
    print(json.dumps({"summary": totals}, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
