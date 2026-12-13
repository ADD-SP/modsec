#!/usr/bin/env python3
"""Run generator output through the separately installed ModSecurity loader."""
import json
import subprocess
import sys
from pathlib import Path

cases = [json.loads(line) for line in sys.stdin if line.strip()]
data = b"".join(case["rules"].encode("utf-8") + b"\0" for case in cases)
loader = Path(__file__).resolve().with_name("load_batch")
proc = subprocess.run([str(loader)], input=data, stdout=subprocess.PIPE, check=True)
results = proc.stdout.decode("ascii").splitlines()
if len(results) != len(cases):
    raise SystemExit(f"expected {len(cases)} results, got {len(results)}")
for case, result in zip(cases, results):
    print(f"{result}\t{case['id']}")
