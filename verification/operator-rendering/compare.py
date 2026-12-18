#!/usr/bin/env python3
"""Bounded synthetic operator stream comparison; not a suite adapter."""
import json
import re
from pathlib import Path

out = Path(__file__).parent / "evidence"
native = []
transaction = 0
phase = 0
root = 0
member = 0
for line in (out / "native.level4").read_text().splitlines():
    if "Initializing transaction" in line:
        transaction += 1
    if "Starting phase REQUEST_HEADERS" in line:
        phase = 1
    if "Starting phase REQUEST_BODY" in line:
        phase = 2
    call = re.search(r'\(Rule: (\d+)\) Executing operator "(.*?)" with param "(.*?)" against (.*?)\.$', line)
    if call:
        rid, op, param, target = call.groups()
        if int(rid):
            root, member = int(rid), 0
        else:
            member += 1
        native.append([transaction, phase, root, member, "call", op, param, [target]])
    result = re.search(r"Rule returned ([01])\.", line)
    if result:
        native.append([transaction, phase, root, member, "result", result[1] == "1"])

def rust(name):
    records = []
    token_map = {}
    for line in (out / name).read_text().splitlines():
        call = re.search(r'debug tx=(\d+) level=4 operator_call:phase:(\d+):rule:(\d+):member:(\d+):operator:(.*?):parameter:("(?:[^"\\]|\\.)*"):targets:(\[.*\]):negated:false$', line)
        result = re.search(r'debug tx=(\d+) level=4 operator_result:phase:(\d+):rule:(\d+):member:(\d+):matched:(true|false)$', line)
        match = call or result
        if match:
            tx, phase, rid, member, *rest = match.groups()
            token_map.setdefault(tx, len(token_map) + 1)
            prefix = [token_map[tx], int(phase), int(rid), int(member)]
            records.append(prefix + (["call", rest[0], json.loads(rest[1]), json.loads(rest[2])] if call else ["result", rest[0] == "true"]))
    return records

before = rust("rust.before.raw")
after = rust("rust.after.raw")
assert native and after
assert not before, "baseline already implements the claimed mapping"
assert native == after, (native, after)
levels = {}
for level in [0, 3, 4, 5, 9, 13]:
    text = (out / f"native.level{level}").read_text()
    count = text.count("Executing operator")
    assert count == (len(native) // 2 if level >= 4 else 0)
    levels[level] = count
(out / "normalized.json").write_text(json.dumps({
    "baseline_records": len(before), "paired_records": len(after),
    "native_call_counts": levels, "ordered_records": after,
}, indent=2) + "\n")
print(f"PASS: {len(after)} ordered call/result records; six native thresholds")
