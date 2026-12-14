#!/usr/bin/env python3
"""Input-dependent synthetic endpoint; never a compatibility implementation."""
import json
import re
import sys

for line in sys.stdin:
    case = json.loads(line)
    rules = case["rules"]
    txs = []
    for i, tx in enumerate(case["transactions"]):
        values = {}
        match = re.search(r'@streq ([^" ]+).*?setvar:tx\.([A-Za-z0-9_]+)=([^,\"]+)', rules)
        if match and tx.get("uri", "/") == match.group(1):
            values["TX:" + match.group(2)] = [match.group(3)]
        txs.append({"index": i, "phase_ids": [1, 2, 3, 4, 5, 6, 7],
                    "returns": [1, 1, 1, 1, 1, 1, 1],
                    "probe_phase_ids": [1, 2, 3, 4, 5, 6],
                    "intervention": None, "logs": ["synthetic divergence"],
                    "probes": [{p: values.get(p, []) for p in case.get("probes", [])}
                               for _ in range(6)]})
    print(json.dumps({"engine": "synthetic-test-only", "version": "fixture-1",
      "accepted": True, "load_result": 0, "rejection_reason": "",
      "transactions": txs}, separators=(",", ":")), flush=True)
