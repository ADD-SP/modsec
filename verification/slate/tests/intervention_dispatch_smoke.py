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

cases = [
    {"v": 1, "id": "smoke-null", "rules": 'SecRuleEngine On\nSecRule REQUEST_URI "@streq /x" "id:81001,phase:1,pass,log,msg:marker"', "transactions": [{"uri": "/x"}]},
    {"v": 1, "id": "smoke-disrupt", "rules": 'SecRuleEngine On\nSecRule REQUEST_URI "@streq /x" "id:81002,phase:1,deny,status:403,msg:blocked"', "transactions": [{"uri": "/x"}]},
]
dispatches = ["smoke-dispatch-null", "smoke-dispatch-disrupt"]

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
        if len(lines) != 2:
            raise AssertionError(f"{name}: expected two protocol records, got {len(lines)}; stderr={run.stderr}")
        rows = [json.loads(line) for line in lines]
        for wanted, row in zip(dispatches, rows):
            assert row.get("dispatch_id") == wanted, (name, wanted, row)
            assert "error" not in row, (name, row)
            assert row.get("load") == "accept", (name, row)
            assert len(row.get("transactions", [])) == 1, (name, row)
        interventions = [row["transactions"][0].get("intervention", "MISSING") for row in rows]
        assert interventions[0] is None, (name, "null intervention expected", interventions[0])
        assert isinstance(interventions[1], dict), (name, "intervention object expected", interventions[1])
        if name == "reference":
            assert set(interventions[1]) == {"status", "disruptive", "log"}, interventions[1]
            assert interventions[1]["status"] == 403 and interventions[1]["disruptive"] is True
            assert isinstance(interventions[1]["log"], str) and '[id "81002"]' in interventions[1]["log"]
        else:
            assert interventions[1].get("type") == "deny", (name, "deny expected", interventions[1])
        assert all(row["transactions"][0]["transaction_id"] == "slate-tx-0" for row in rows)
        observations[name] = rows
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps({"verdict": "smoke-only-not-parity", "dispatch_ids": dispatches,
                               "reference": observations["reference"], "candidate": observations["candidate"]},
                              indent=2, sort_keys=True) + "\n")
    print(f"PASS: two dispatches per adapter, null/object shapes; evidence: {OUT}")
