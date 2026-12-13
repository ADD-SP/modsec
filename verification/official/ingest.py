#!/usr/bin/env python3
"""Ingest unchanged GoogleTest XML reports into stable JSON Lines records."""

import argparse
import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


def parse_report(path: Path):
    root = ET.parse(path).getroot()
    if root.tag not in ("testsuites", "testsuite"):
        raise ValueError(f"{path}: expected GoogleTest <testsuites> or <testsuite>")
    suites = [root] if root.tag == "testsuite" else root.findall("testsuite")
    for suite in suites:
        suite_name = suite.get("name", "")
        if suite.findall("failure") or suite.findall("error"):
            raise ValueError(f"{path}: suite setup/teardown failed in {suite_name}")
        for case in suite.findall("testcase"):
            skipped = case.find("skipped")
            failure = case.find("failure")
            error = case.find("error")
            outcome = "unsupported" if skipped is not None else ("fail" if failure is not None or error is not None else "pass")
            detail = failure if failure is not None else error if error is not None else skipped
            yield {
                "source": str(path), "suite": suite_name,
                "name": case.get("name", ""),
                "expected": "pass",
                "actual": outcome,
                "unsupported_reason": (detail.get("message") or (detail.text or "").strip()) if skipped is not None else None,
                "failure": ((detail.get("message") or "") + ("\n" + (detail.text or "").strip() if detail.text else "")) if outcome == "fail" else None,
            }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reports", nargs="+", type=Path, help="unchanged upstream GoogleTest XML reports")
    parser.add_argument("-o", "--output", type=Path, help="JSONL destination (default stdout)")
    args = parser.parse_args()
    output = args.output.open("w", encoding="utf-8") if args.output else sys.stdout
    count = 0
    try:
        for report in args.reports:
            for record in parse_report(report):
                output.write(json.dumps(record, ensure_ascii=False, sort_keys=True) + "\n")
                count += 1
    except (ET.ParseError, OSError, ValueError) as exc:
        parser.error(str(exc))
    finally:
        if args.output:
            output.close()
    if count == 0:
        parser.error("reports contained no testcases; refusing to claim a run")


if __name__ == "__main__":
    main()
