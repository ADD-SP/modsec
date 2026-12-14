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


def compare_redirect_url(expected, stages):
    """Compare against an observed intervention URL; preserve absent evidence."""
    if not isinstance(stages, list) or not stages:
        return {"expected": expected, "assertion": "unavailable_evidence"}
    interventions = [stage for stage in stages if stage.get("intervention")]
    actual = interventions[-1].get("url", "") if interventions else ""
    return {"expected": expected, "actual": actual,
            "assertion": "matched" if actual == expected else "mismatch"}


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
                    unavailable = {}
                    assertions = {}
                    for key in ("debug_log", "error_log", "audit_log"):
                        if key in expected:
                            if key == "error_log":
                                try:
                                    matched = re.search(expected[key], observation.get("server_log", "")) is not None
                                except (TypeError, re.error) as error:
                                    unavailable[key] = {"expected": expected[key], "assertion": "unvalidated",
                                                        "error": str(error)}
                                else:
                                    assertions[key] = {"expected": expected[key], "assertion":
                                                       "matched" if matched else "mismatch"}
                                    if not matched:
                                        item.update({"status": "failure", "category": "error_log_assertion_mismatch"})
                                        totals["failures"] += 1
                            else:
                                unavailable[key] = {"expected": expected[key],
                                                    "assertion": "unavailable_evidence"}
                    if "redirect_url" in expected:
                        # Upstream checks the URL attached to the transaction's
                        # disruptive intervention. Empty URL is observed negative
                        # evidence, not missing evidence.
                        result = compare_redirect_url(expected["redirect_url"], observation.get("stages"))
                        assertions["redirect_url"] = result
                        if result["assertion"] != "unavailable_evidence":
                            if result["assertion"] == "mismatch":
                                item.update({"status": "failure", "category": "redirect_url_assertion_mismatch"})
                                totals["failures"] += 1
                            else:
                                totals["observed"] += 1
                        else:
                            unavailable["redirect_url"] = result
                            totals["observed"] += 1
                    else:
                        totals["observed"] += 1
                    item["expected_assertions"] = unavailable
                    item["assertions"] = assertions
                    item["unverified_expected_fields"] = sorted(unavailable)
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
