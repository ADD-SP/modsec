#!/usr/bin/env python3
"""Replay one explicitly selected FTW case through the local native adapter.

Only method and URI are currently mapped to the public transaction API. Other
fixture fields/predicates are surfaced as unsupported, never silently passed.
"""
from __future__ import annotations

import argparse
import json
import subprocess
from pathlib import Path

from adapter import evaluate_log_ids, parse_fixture


def replay(fixture: Path, rules: Path, runner: Path, test_id: str) -> dict:
    cases = parse_fixture(fixture.read_bytes(), fixture.name)
    case = next((c for c in cases if str(c.test_id) == test_id), None)
    if case is None:
        raise ValueError(f"test_id {test_id!r} not found in {fixture}")
    if len(case.stages) != 1:
        raise ValueError("baseline replay requires exactly one stage")
    stage = case.stages[0]
    fields = stage.input
    # This runner currently models only method/URI plus its documented Host
    # default. In particular FTW headers are not forwarded to the transaction.
    unsupported_fields = sorted(set(fields) - {"method", "uri"})
    expected_ids = []
    unexpected_ids = []
    pred = stage.predictions or {}
    if isinstance(pred, dict) and isinstance(pred.get("log"), dict):
        log = pred["log"]
        for key in ("expect_ids", "expect_id", "no_expect_ids", "no_expect_id"):
            if key in log:
                values = log[key] if isinstance(log[key], list) else [log[key]]
                target = unexpected_ids if key.startswith("no_") else expected_ids
                target.extend(int(value) for value in values)
    if "method" not in fields or "uri" not in fields:
        raise ValueError("baseline stage must explicitly supply method and uri")
    method = fields["method"]
    uri = fields["uri"]
    if not isinstance(method, str) or not isinstance(uri, str):
        raise ValueError("method and uri must be text")
    result = subprocess.run([str(runner), str(rules), method, uri], check=True,
                            capture_output=True, text=True)
    observed = set()
    for line in result.stdout.splitlines():
        parts = line.split("\t")
        if len(parts) >= 2 and parts[0] == "rule":
            observed.add(int(parts[1]))
    failures = evaluate_log_ids(stage.predictions, observed)
    supported_predicates = {"log"}
    output = pred if isinstance(pred, dict) else {}
    unsupported_predicates = sorted(set(output) - supported_predicates)
    return {"fixture": fixture.name, "rule_id": case.rule_id, "test_id": case.test_id,
            "stage": stage.index, "mapped_input": {"method": method, "uri": uri},
            "unsupported_input_fields": unsupported_fields,
            "expected_log_ids": expected_ids, "unexpected_log_ids": unexpected_ids,
            "observed_log_ids": sorted(observed),
            "log_assertion_failures": failures,
            "unsupported_predicates": unsupported_predicates,
            "native_output": result.stdout}


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("fixture", type=Path); p.add_argument("rules", type=Path)
    p.add_argument("runner", type=Path); p.add_argument("test_id")
    a = p.parse_args()
    print(json.dumps(replay(a.fixture, a.rules, a.runner, a.test_id), indent=2))


if __name__ == "__main__":
    main()
