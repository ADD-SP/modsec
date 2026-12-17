#!/usr/bin/env python3
"""Compare only supported semantic tuples, retaining real cross-channel order."""
import json
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE / "evidence"

def events(path, native):
    transactions = []
    for line in path.read_text().splitlines():
        if line.startswith("transaction"):
            transactions.append([])
        if not transactions:
            continue
        event = None
        if native:
            if match := re.search(r"Skipped rule id '(25540[13])'", line):
                event = ["skip", int(match[1])]
            elif match := re.search(r"\(Rule: (255402)\) Executing operator", line):
                event = ["evaluation", int(match[1])]
            elif line.startswith("log phase="):
                assert 'phase=1 rule=255402 msg="fern"' in line
                event = ["delivery", 255402]
            elif line.startswith("result="):
                assert line == "result=1"
            elif line.startswith("later_results="):
                assert line == "later_results=1,1,1,1"
        else:
            if match := re.search(r"rule_skipped:phase:1:rule:(25540[13]):reason:SecRuleRemoveByTag", line):
                event = ["skip", int(match[1])]
            elif "rule_evaluated:phase:1:rule:255402:" in line:
                assert line.endswith("matched:" + ("false" if len(transactions) == 2 else "true"))
                event = ["evaluation", 255402]
            elif line.startswith("log tx="):
                assert 'phase=1 rule=255402 msg=Some("fern")' in line
                event = ["delivery", 255402]
            elif line.startswith("result="):
                assert line == "result=Continue"
            elif line.startswith("later_results="):
                assert line == "later_results=Continue,Continue,Continue,Continue"
        if event:
            transactions[-1].append(event)
    assert len(transactions) == 3
    assert transactions[0] == transactions[2]
    return transactions

report = {}
for suffix in ("", "-reduced"):
    native = events(OUT / f"native{suffix}.raw", True)
    rust = events(OUT / f"rust{suffix}.raw", False)
    before = events(OUT / f"rust-before{suffix}.raw", False)
    expected = [["skip", 255401], ["evaluation", 255402], ["delivery", 255402]]
    if not suffix:
        expected.append(["skip", 255403])
    assert native == [expected, [e for e in expected if e[0] != "delivery"], expected]
    assert rust == native
    assert before != native
    assert before[0][0] == ["delivery", 255402]
    report[suffix or "ordinary"] = {"native": native, "rust": rust, "rust_before": before}
(OUT / "normalized.json").write_text(json.dumps(report, indent=2) + "\n")
print("PASS: fresh native/Rust cross-channel chronology; pre-fix mismatch retained in both cases")
