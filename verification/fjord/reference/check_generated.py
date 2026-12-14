#!/usr/bin/env python3
"""Run generator output through the separately installed ModSecurity loader."""
import json
import re
import subprocess
import sys
from pathlib import Path

cases = []
for number, line in enumerate(sys.stdin, 1):
    if not line.strip():
        raise SystemExit(f"blank protocol row at line {number}")
    try:
        case = json.loads(line)
    except (json.JSONDecodeError, UnicodeDecodeError) as error:
        raise SystemExit(f"malformed JSON row {number}: {error}")
    if (not isinstance(case, dict) or not {"v", "id", "rules", "transactions"} <= case.keys()
            or case["v"] != 1 or isinstance(case["v"], bool)
            or not isinstance(case["id"], str)
            or not re.fullmatch(r"fjord-[0-9a-f]{16}-[0-9a-f]{16}", case["id"])
            or not isinstance(case["rules"], str) or not isinstance(case["transactions"], list)):
        raise SystemExit(f"invalid case shape at line {number}")
    if not case["transactions"]:
        raise SystemExit(f"empty transactions at line {number}")
    for tx in case["transactions"]:
        if (not isinstance(tx, dict) or not {"method", "uri"} <= tx.keys()
                or not isinstance(tx["method"], str) or not isinstance(tx["uri"], str)):
            raise SystemExit(f"invalid transaction at line {number}")
    cases.append(case)
if len({case["id"] for case in cases}) != len(cases):
    raise SystemExit("duplicate case ID")
def field(value):
    value = value.encode("utf-8")
    return len(value).to_bytes(8, "big") + value

data = b"".join(field(case["id"]) + field(case["rules"])
                + field(case["transactions"][0]["method"])
                + field(case["transactions"][0]["uri"]) for case in cases)
loader = Path(__file__).resolve().with_name("load_batch")
diagnostics = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("load_batch.stderr.log")
proc = subprocess.run([str(loader)], input=data, stdout=subprocess.PIPE,
                      stderr=diagnostics.open("wb"), check=True)
try:
    results = proc.stdout.decode("ascii").splitlines()
except UnicodeDecodeError as error:
    raise SystemExit(f"non-ASCII loader output: {error}")
if len(results) != len(cases):
    raise SystemExit(f"expected {len(cases)} results, got {len(results)}")
for number, (case, result) in enumerate(zip(cases, results), 1):
    fields = result.split("\t")
    if len(fields) != 4 or fields[0] not in {"ACCEPT", "REJECT"}:
        raise SystemExit(f"malformed loader TSV row {number}")
    load, ticket, ids, status = fields
    if ticket != case["id"]:
        raise SystemExit(f"loader ticket mismatch at row {number}")
    if (not status.isdecimal() or (int(status) != 0 and not 100 <= int(status) <= 599)
            or (load == "REJECT" and status != "0")):
        raise SystemExit(f"invalid status in loader TSV row {number}")
    segments = ids.split(",") if ids else []
    if any(not segment or not segment.isascii() or not segment.isdecimal()
           or segment.startswith("0") or int(segment) <= 0 or int(segment) > 2**32 - 1
           for segment in segments):
        raise SystemExit(f"invalid rule ID in loader TSV row {number}")
    if load == "REJECT" and ids:
        raise SystemExit(f"rejected load contains rule IDs at row {number}")
    cases[number - 1]["_output"] = f"{load}\t{ticket}\t{ids}\t{status}"
for case in cases:
    print(case["_output"])

# print(f"{load}\t{ticket}\t{ids}\t{status}")
