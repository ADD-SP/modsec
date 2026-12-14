#!/usr/bin/env python3
"""Focused, local two-dispatch adapter protocol/intervention regression smoke."""
import json
import os
import pathlib
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
ENGINE = pathlib.Path(os.environ.get("MODSEC_SOURCE", "/tmp/engine"))
OUT = pathlib.Path(os.environ.get("SLATE_SMOKE_EVIDENCE", "/tmp/slate-intervention-smoke.json"))

def configured(rules, audit=True):
    # Synthetic fixtures explicitly pin engine and audit settings on each side.
    prefix = "SecRuleEngine On\n" + ("SecAuditEngine On\nSecAuditLogFormat JSON\n" if audit else "SecAuditEngine Off\n")
    return prefix + rules

cases = [
    {"v": 1, "id": "smoke-null", "rules": configured('SecRule REQUEST_URI "@streq /x" "id:81001,phase:1,pass,log,msg:marker"'), "transactions": [{"uri": "/x", "status": 201}]},
    {"v": 1, "id": "smoke-disrupt", "rules": configured('SecRule REQUEST_URI "@streq /x" "id:81002,phase:1,deny,status:403,msg:blocked"'), "transactions": [{"uri": "/x"}]},
    {"v": 1, "id": "smoke-reject", "rules": configured("SecRule REQUEST_URI"), "transactions": [{}, {"uri": "/second"}]},
    {"v": 1, "id": "smoke-empty", "rules": configured(""), "transactions": []},
    {"v": 1, "id": "smoke-redirect-307", "rules": configured('SecRule REQUEST_URI "@streq /start" "id:81003,phase:1,redirect:/next,status:307,log,msg:redirect307"'), "transactions": [{"method": "GET", "uri": "/start", "status": 200}]},
    {"v": 1, "id": "smoke-redirect-302", "rules": configured('SecRule REQUEST_URI "@streq /start" "id:81004,phase:1,redirect:/next,status:302,log,msg:redirect302"'), "transactions": [{"method": "GET", "uri": "/start", "status": 201}]},
    {"v": 1, "id": "smoke-deny-control", "rules": configured('SecRule REQUEST_URI "@streq /start" "id:81005,phase:1,deny,status:403,log,msg:deny-control"'), "transactions": [{"method": "GET", "uri": "/start", "status": 202}]},
    {"v": 1, "id": "smoke-audit-off", "rules": configured('SecRule REQUEST_URI "@streq /x" "id:81006,phase:1,pass,log,msg:off-control"', audit=False), "transactions": [{"uri": "/x"}]},
]
dispatches = ["smoke-dispatch-null", "smoke-dispatch-disrupt", "smoke-dispatch-reject", "smoke-dispatch-empty", "smoke-dispatch-307", "smoke-dispatch-302", "smoke-dispatch-deny", "smoke-dispatch-off"]

with tempfile.TemporaryDirectory(prefix="slate-intervention-") as tmp:
    tmp = pathlib.Path(tmp)
    ref = tmp / "reference"
    subprocess.run([
        "c++", "-std=c++17", "-Wall", "-Wextra", "-Werror",
        str(ROOT / "reference.cpp"), "-o", str(ref),
        "-I/usr/local/include", "-L/usr/local/lib", "-Wl,-rpath,/usr/local/lib",
        "-lmodsecurity", "-lfuzzy", "-lpcre2-8", "-lyajl", "-lxml2", "-lmaxminddb",
    ], check=True)
    env = os.environ.copy()
    env["MODSEC_SOURCE"] = str(ENGINE)
    built = subprocess.run([str(ROOT / "build-candidate.sh")], check=True, text=True, capture_output=True, env=env)
    candidate = pathlib.Path(built.stdout.strip().splitlines()[-1])
    observations = {}
    for name, argv in (("reference", [str(ref)]), ("candidate", [str(candidate)])):
        payload = "".join(json.dumps({"dispatch_id": d, "case": c}, separators=(",", ":")) + "\n" for d, c in zip(dispatches, cases))
        run = subprocess.run(argv, input=payload, text=True, capture_output=True, timeout=30)
        if run.returncode:
            raise AssertionError(f"{name} exited {run.returncode}: {run.stderr}")
        lines = run.stdout.splitlines()
        if len(lines) != len(cases):
            raise AssertionError(f"{name}: expected {len(cases)} protocol records, got {len(lines)}; stderr={run.stderr}")
        rows = [json.loads(line) for line in lines]
        for wanted, row in zip(dispatches, rows):
            assert row.get("dispatch_id") == wanted, (name, wanted, row)
            assert "error" not in row, (name, row)
            assert "error" not in row, (name, row)
        assert all(rows[i].get("load") == "accept" and len(rows[i]["transactions"]) == 1 for i in (0, 1, 4, 5, 6, 7)), (name, rows)
        assert all(rows[i]["transactions"][0].get("transaction_id") == "slate-tx-0" for i in (0, 1, 4, 5, 6, 7)), (name, rows)
        assert rows[2].get("load") == "reject" and len(rows[2].get("transactions", [])) == 2, (name, rows[2])
        assert [tx.get("transaction_id") for tx in rows[2]["transactions"]] == ["slate-tx-0", "slate-tx-1"], (name, rows[2])
        assert all(isinstance(tx.get("error"), str) for tx in rows[2]["transactions"]), (name, rows[2])
        assert rows[3].get("load") == "accept" and rows[3].get("transactions") == [], (name, rows[3])
        interventions = [rows[i]["transactions"][0].get("intervention", "MISSING") for i in (0, 1)]
        assert interventions[0] is None, (name, "null intervention expected", interventions[0])
        assert isinstance(interventions[1], dict), (name, "intervention object expected", interventions[1])
        if name == "reference":
            assert set(interventions[1]) == {"status", "disruptive", "log"}, interventions[1]
            assert interventions[1]["status"] == 403 and interventions[1]["disruptive"] is True
            assert isinstance(interventions[1]["log"], str) and '[id "81002"]' in interventions[1]["log"]
        else:
            assert interventions[1].get("type") == "deny", (name, "deny expected", interventions[1])
        assert all(rows[i]["transactions"][0].get("transaction_id") == "slate-tx-0" for i in (4, 5, 6)), (name, rows)
        assert rows[4]["transactions"][0]["http_response"]["status"] == {"available": True, "value": 200}, (name, rows[4])
        assert rows[5]["transactions"][0]["http_response"]["status"] == {"available": True, "value": 201}, (name, rows[5])
        assert rows[6]["transactions"][0]["http_response"]["status"] == {"available": True, "value": 202}, (name, rows[6])
        assert rows[4]["audit_enabled"] and rows[4]["transactions"][0].get("audit"), (name, rows[4])
        assert rows[7]["audit_enabled"] is False, (name, rows[7])
        # http_response is the status explicitly supplied by the host. It is
        # not the status delivered by processResponseHeaders, nor audit data.
        assert rows[0]["transactions"][0]["http_response"]["status"] == {"available": True, "value": 201}, (name, rows[0])
        assert rows[0]["transactions"][0].get("intervention") is None, (name, rows[0])
        for idx, host_status in ((1, 200), (4, 200), (5, 201), (6, 202)):
            tx = rows[idx]["transactions"][0]
            if name == "reference":
                assert tx["http_response"]["status"] == {"available": True, "value": host_status}, (name, idx, tx)
            elif idx == 1:
                # Candidate exposes a delivered status, not the host's unconsumed
                # future response input after early interruption.
                assert tx["http_response"]["status"] == {"available": False, "value": None}, (name, idx, tx)
            elif idx == 4:
                assert tx["http_response"]["status"] == {"available": True, "value": 200}, (name, idx, tx)
            else:
                assert tx["http_response"]["status"] == {"available": True, "value": host_status}, (name, idx, tx)
            assert "ResponseHeaders" not in tx.get("phase_ids", [p.get("phase") for p in tx.get("phases", [])]), (name, idx, tx)
            audit = tx.get("audit")
            if name == "reference" and isinstance(audit, str):
                audit = json.loads(audit)
            # Public reference runtime reports its default HTTP response 200
            # in audit even when ResponseHeaders was never delivered.
            if name == "reference":
                assert audit["transaction"]["response"]["http_code"] == 200, (idx, audit)
            else:
                assert audit["transaction"]["response"]["http_code"] == 200, (idx, audit)
        # No response phase ran after the phase-1 disruptive intervention.
        for idx in (1, 4, 5, 6):
            assert rows[idx]["transactions"][0].get("intervention") is not None, (name, rows[idx])
        for idx, code in ((4, 307), (5, 302)):
            action = rows[idx]["transactions"][0]["intervention"]
            if name == "reference":
                assert action["status"] == code and action["url"] == "/next", (name, idx, action)
            else:
                assert action["status"] == code and action["url"] == list(b"/next"), (name, idx, action)
        if name == "reference":
            assert rows[1]["transactions"][0]["intervention"]["status"] == 403
            assert rows[6]["transactions"][0]["intervention"]["status"] == 403
        else:
            assert rows[1]["transactions"][0]["intervention"] == {"status": 403, "type": "deny"}
            assert rows[6]["transactions"][0]["intervention"] == {"status": 403, "type": "deny"}
        # Reference Transaction::toJSON produces diagnostic audit text even
        # with SecAuditEngine Off; the comparator must use config metadata.
        if name == "candidate":
            assert rows[7]["transactions"][0].get("audit") is None, (name, rows[7])
            assert rows[7]["transactions"][0].get("audit_logs") == [{"disruptive": False, "message": "off-control", "rule": "81006"}], (name, rows[7])
        if name == "reference":
            # Reference toJSON is diagnostic and emits text even with auditing off;
            # logger callback still captures the pass rule on both adapters.
            assert isinstance(rows[7]["transactions"][0].get("audit"), str), rows[7]
        assert any("marker" in str(entry) for entry in rows[0]["transactions"][0].get("audit_logs", rows[0]["transactions"][0].get("logs", []))), (name, rows[0])
        for index in (1, 4, 5, 6):
            tx = rows[index]["transactions"][0]
            assert rows[index]["audit_enabled"] and tx.get("audit"), (name, rows[index])
            if name == "candidate":
                assert isinstance(tx.get("audit_logs"), list), (name, rows[index])
                assert isinstance(tx.get("logs"), list), (name, rows[index])
                assert isinstance(tx["audit"], dict), (name, "structured audit must be retained raw", tx)
        observations[name] = {"command": argv, "returncode": run.returncode, "stdout_raw": run.stdout,
                              "stderr_raw": run.stderr, "rows": rows}
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps({"verdict": "smoke-only-not-parity", "dispatch_ids": dispatches,
                               "commands": {"reference": ["c++", "-std=c++17", "-Wall", "-Wextra", "-Werror", str(ROOT / "reference.cpp"), "-o", "<temporary-reference>", "-I/usr/local/include", "-L/usr/local/lib", "-Wl,-rpath,/usr/local/lib", "-lmodsecurity", "-lfuzzy", "-lpcre2-8", "-lyajl", "-lxml2", "-lmaxminddb"], "candidate_build": ["./build-candidate.sh"], "candidate_env_MODSEC_SOURCE": str(ENGINE)},
                               "reference": observations["reference"], "candidate": observations["candidate"]},
                              indent=2, sort_keys=True) + "\n")
    print(f"PASS: {len(dispatches)} dispatches per adapter, null/object shapes; evidence: {OUT}")
