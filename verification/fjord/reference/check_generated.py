#!/usr/bin/env python3
"""Run generator output through the separately installed ModSecurity loader."""
import json
import subprocess
import sys
from pathlib import Path

cases = [json.loads(line) for line in sys.stdin if line.strip()]
def field(value):
    value = value.encode("utf-8")
    return len(value).to_bytes(8, "big") + value

data = b"".join(field(case["rules"]) + field(case["transactions"][0]["method"])
                + field(case["transactions"][0]["uri"]) for case in cases)
loader = Path(__file__).resolve().with_name("load_batch")
proc = subprocess.run([str(loader)], input=data, stdout=subprocess.PIPE, check=True)
results = proc.stdout.decode("ascii").splitlines()
if len(results) != len(cases):
    raise SystemExit(f"expected {len(cases)} results, got {len(results)}")
for case, result in zip(cases, results):
    load, ids, status = result.split("\t")
    print(f"{load}\t{case['id']}\t{ids}\t{status}")
