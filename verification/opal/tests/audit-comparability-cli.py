#!/usr/bin/env python3
"""Exercise audit-comparability policy through the persistent-worker CLI."""
import json
import os
import pathlib
import subprocess
import sys
import tempfile

CASES = [
    {"id": "same-invalid-off", "rules": "SecAuditEngine Off\n", "transactions": [{}], "v": 1},
    {"id": "tagged-and-return", "rules": "SecAuditEngine On\n", "transactions": [{}], "v": 1},
    {"id": "null-fields", "rules": "SecAuditEngine On\n", "transactions": [{}], "v": 1},
    {"id": "same-invalid-on", "rules": "SecAuditEngine On\n", "transactions": [{}], "v": 1},
]
WORKER = r'''#!/usr/bin/env python3
import json, os, sys
reference = os.path.basename(sys.argv[0]).endswith("reference")
for line in sys.stdin:
    case = json.loads(line)
    txs = []
    for i, _ in enumerate(case["transactions"]):
        tx = {"index": i, "phase_ids": [1,2,3,4,5,6,7], "returns": [1]*7,
              "probe_phase_ids": [1,2,3,4,5,6], "probes": [{}]*6,
              "intervention": None, "logs": [], "audit_logs": []}
        if case["id"] in ("same-invalid-off", "same-invalid-on"):
            tx["audit_raw"] = "not json"
        elif case["id"] == "tagged-and-return":
            tx["audit_raw"] = {"byte_hex": "41"}
            tx["returns"][2] = int(reference)
        else:
            tx["audit_raw"] = '{"transaction":{"request":null,"response":null}}'
        txs.append(tx)
    print(json.dumps({"engine":"synthetic", "version":"1", "accepted":True,
          "load_result":1, "rejection_reason":"", "transactions":txs}), flush=True)
'''


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: audit-comparability-cli.py /path/to/opal-diff")
    with tempfile.TemporaryDirectory(prefix="opal-audit-cli-") as temp:
        root = pathlib.Path(temp)
        worker = root / "worker.py"
        worker.write_text(WORKER)
        worker.chmod(0o755)
        actual, reference = root / "adapter-actual", root / "adapter-reference"
        actual.symlink_to(worker)
        reference.symlink_to(worker)
        run = subprocess.run([sys.argv[1], str(actual), str(reference)],
            input="".join(json.dumps(c) + "\n" for c in CASES), text=True,
            capture_output=True, check=True, env={**os.environ, "PYTHONDONTWRITEBYTECODE":"1"})
        results = [json.loads(line) for line in run.stdout.splitlines()]
        assert len(results) == 4, run.stdout
        assert [r["id"] for r in results] == [c["id"] for c in CASES]
        assert [r["status"] for r in results] == ["inconclusive"] * 4
        for result in results:
            assert result["input"] == CASES[results.index(result)]
            assert "actual_raw" in result and "reference_raw" in result
            assert result["actual_raw"]["transactions"][0]["index"] == 0
            assert result["reference_raw"]["transactions"][0]["index"] == 0
            assert "transaction indexes [0]" in result["note"]
        retained = results[1]
        assert retained["actual_raw"]["transactions"][0]["audit_raw"] == {"byte_hex":"41"}
        assert retained["reference_raw"]["transactions"][0]["audit_raw"] == {"byte_hex":"41"}
        assert "/transactions/0/returns/2" in retained["category"]
        assert retained["actual_raw"]["transactions"][0]["returns"][2] == 0
        assert retained["reference_raw"]["transactions"][0]["returns"][2] == 1
    print("audit comparability CLI regression passed")


if __name__ == "__main__":
    main()
