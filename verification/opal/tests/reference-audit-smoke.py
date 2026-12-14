#!/usr/bin/env python3
"""Reference-only smoke for genuine rule-message observations."""
import json
import subprocess
import sys

case = {
    "v": 1,
    "rules": 'SecRule ARGS:color "@streq blue" "id:909901,msg:\'synthetic color match\',phase:1,log,severity:2"',
    "transactions": [
        {"method": "GET", "uri": "/?color=blue"},
        {"method": "GET", "uri": "/?color=green"},
    ],
}
result = subprocess.run([sys.argv[1]], input=json.dumps(case) + "\n", text=True,
                        capture_output=True, check=True)
output = json.loads(result.stdout)
assert output["accepted"] is True
hit, clean = output["transactions"]
assert len(hit["audit_logs"]) == 1
entry = hit["audit_logs"][0]
assert entry["rule_id"] == 909901
assert "synthetic color match" in entry["log_message"]
assert entry["phase"] == 1 and entry["severity"] == 2 and entry["disruptive"] is False
assert clean["audit_logs"] == []
assert hit["audit_raw"] and hit["logs"]
print("reference audit evidence smoke passed")
