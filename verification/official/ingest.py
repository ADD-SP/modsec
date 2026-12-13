#!/usr/bin/env python3
"""Ingest unchanged GoogleTest XML reports into stable JSON Lines records."""

import argparse
import json
import os
import sys
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path


def parse_report(path: Path):
    root = ET.parse(path).getroot()
    if root.tag not in ("testsuites", "testsuite"):
        raise ValueError(f"{path}: expected GoogleTest <testsuites> or <testsuite>")
    def walk(suite, parents=()):
        suite_name = suite.get("name", "")
        suite_path = "/".join((*parents, suite_name))
        if suite.findall("failure") or suite.findall("error"):
            raise ValueError(f"{path}: suite setup/teardown failed in {suite_path}")
        for case in suite.findall("testcase"):
            skipped = case.find("skipped")
            failure = case.find("failure")
            error = case.find("error")
            outcome = "unsupported" if skipped is not None else ("fail" if failure is not None or error is not None else "pass")
            detail = failure if failure is not None else error if error is not None else skipped
            yield {
                "source": str(path), "suite": suite_path,
                "name": case.get("name", ""),
                "expected": "pass",
                "actual": outcome,
                "unsupported_reason": (detail.get("message") or (detail.text or "").strip()) if skipped is not None else None,
                "failure": ((detail.get("message") or "") + ("\n" + (detail.text or "").strip() if detail.text else "")) if outcome == "fail" else None,
            }
        for child in suite.findall("testsuite"):
            yield from walk(child, (*parents, suite_name))

    suites = [root] if root.tag == "testsuite" else root.findall("testsuite")
    for suite in suites:
        yield from walk(suite)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reports", nargs="+", type=Path, help="unchanged upstream GoogleTest XML reports")
    parser.add_argument("-o", "--output", type=Path, help="JSONL destination (default stdout)")
    args = parser.parse_args()
    try:
        records = []
        for report in args.reports:
            records.extend(parse_report(report))
    except (ET.ParseError, OSError, ValueError) as exc:
        parser.error(str(exc))
    if not records:
        parser.error("reports contained no testcases; refusing to claim a run")
    payload = "".join(json.dumps(record, ensure_ascii=False, sort_keys=True) + "\n" for record in records)
    if args.output:
        temporary = None
        try:
            with tempfile.NamedTemporaryFile("w", encoding="utf-8", dir=args.output.parent, delete=False) as stream:
                temporary = stream.name
                stream.write(payload)
            os.replace(temporary, args.output)
        except OSError as exc:
            if temporary:
                try:
                    os.unlink(temporary)
                except OSError:
                    pass
            parser.error(str(exc))
    else:
        sys.stdout.write(payload)


if __name__ == "__main__":
    main()
