#!/usr/bin/env python3
"""Synthetic candidate endpoint for harness plumbing tests only."""
import json, sys
for line in sys.stdin:
    case = json.loads(line)
    count = len(case["transactions"])
    print(json.dumps({"engine":"synthetic-test-only","version":"fixture-1",
      "accepted":True,"load_result":0,"rejection_reason":"",
      "transactions":[{"index":i,"logs":["synthetic divergence"],
        "probes":[{name:[case["transactions"][i].get("uri","/")]
                    for name in case.get("probes",[])} for _ in range(6)]}
        for i in range(count)]},separators=(",",":")), flush=True)
