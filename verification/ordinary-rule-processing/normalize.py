#!/usr/bin/env python3
"""Compare only garden debug association/reason/order, not warning delivery."""
from pathlib import Path
import re

root = Path(__file__).parent / "evidence"
native = []
tx = 0
rule = None
for line in (root / "native.debug.raw").read_text().splitlines():
    if "Starting phase REQUEST_HEADERS." in line:
        tx += 1
    skip = re.search(r"Skipped rule id '(\d+)'. Removed by a (\w+) directive", line)
    if skip:
        native.append((tx, 1, int(skip[1]), "skipped", skip[2]))
    operator = re.search(r"\(Rule: (\d+)\) Executing operator", line)
    if operator:
        rule = int(operator[1])
    result = re.search(r"Rule returned ([01])\.", line)
    if result:
        assert rule is not None
        native.append((tx, 1, rule, "evaluated", result[1] == "1"))
rust = []
for line in (root / "rust.raw").read_text().splitlines():
    event = re.fullmatch(r"debug tx=(\d+) level=(\d+) rule_(skipped|evaluated):phase:(\d+):rule:(\d+):(reason|matched):(.+)", line)
    if event:
        token, level, kind, phase, rule, field, value = event.groups()
        assert (level, field) == (("9", "reason") if kind == "skipped" else ("4", "matched"))
        rust.append((int(token), int(phase), int(rule), kind, value if kind == "skipped" else value == "true"))
expected = [(tx, 1, rule, kind, value) for tx in (1, 2, 3) for rule, kind, value in (
    (254201, "skipped", "SecRuleRemoveByTag"),
    (254202, "evaluated", tx != 2),
    (254203, "skipped", "SecRuleRemoveByTag"))]
assert native == expected, "native debug projection mismatch"
assert rust == expected, "Rust debug projection mismatch"
assert "rule_skipped:" not in (root / "rust-before.raw").read_text()
# These independent channels cannot substitute for the debug comparisons above.
for name in ("native.raw", "rust.raw", "rust-before.raw"):
    lines = (root / name).read_text().splitlines()
    for prefix in ("log ", "retained "):
        channel = [line for line in lines if line.startswith(prefix)]
        assert len(channel) == 2
        assert all("rule=254202" in line and "fern" in line for line in channel)
print("Debug projection: 9 ordered associated records equal; 6 skip reasons newly present.")
print("Log and retained channels: separately checked, 2 fern records each, before/after/native.")
for record in expected:
    print(record)
