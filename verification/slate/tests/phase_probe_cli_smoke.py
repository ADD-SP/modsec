#!/usr/bin/env python3
"""Exercise checked-in phase-stop probes through the real Slate CLI and both adapters."""
import json
import os
import pathlib
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
ENGINE = pathlib.Path(os.environ.get("MODSEC_SOURCE", "/tmp/engine"))
FIXTURE = ROOT / "evidence/phase-stop-audit-probes.jsonl"
EVIDENCE = pathlib.Path(os.environ.get("SLATE_PHASE_EVIDENCE", "/tmp/slate-phase-stop-cli-evidence"))

with tempfile.TemporaryDirectory(prefix="slate-phase-probes-") as directory:
    tmp = pathlib.Path(directory)
    reference = tmp / "reference"
    subprocess.run([
        "c++", "-std=c++17", "-Wall", "-Wextra", "-Werror",
        str(ROOT / "reference.cpp"), "-o", str(reference),
        "-I/usr/local/include", "-L/usr/local/lib", "-Wl,-rpath,/usr/local/lib",
        "-lmodsecurity", "-lfuzzy", "-lpcre2-8", "-lyajl", "-lxml2", "-lmaxminddb",
    ], check=True)
    env = os.environ.copy()
    env["MODSEC_SOURCE"] = str(ENGINE)
    built = subprocess.run([str(ROOT / "build-candidate.sh")], check=True, text=True,
                           capture_output=True, env=env)
    candidate = pathlib.Path(built.stdout.strip().splitlines()[-1])
    subprocess.run([
        "cargo", "build", "--locked", "--manifest-path", str(ROOT / "Cargo.toml"),
    ], check=True, cwd=ROOT, env=env)
    cli = ROOT / "target/debug/slate-diff"
    evidence = EVIDENCE
    assert not evidence.exists(), f"evidence path must be fresh: {evidence}"
    cases = [json.loads(line) for line in FIXTURE.read_text().splitlines() if line]
    assert any(case.get("probes") == [] for case in cases), "fixture must cover zero probes"
    assert any(len(case.get("probes", [])) >= 2 for case in cases), "fixture must cover multiple probes"
    run = subprocess.run([
        str(cli), json.dumps([str(candidate)]), json.dumps([str(reference)]), str(evidence),
    ], input=FIXTURE.read_text(), text=True, capture_output=True, timeout=120, env=env)
    assert run.returncode == 0, (run.returncode, run.stdout, run.stderr)
    rows = [json.loads(line) for line in run.stdout.splitlines() if line]
    assert len(rows) == len(cases), (len(rows), len(cases), run.stdout, run.stderr)
    assert all(row.get("status") in {"equal", "difference"} for row in rows), (rows, run.stderr)
    for index, (case, row) in enumerate(zip(cases, rows)):
        record = json.loads((evidence / f"case-{index:08}.json").read_text())
        for side in ("actual_raw", "reference_raw"):
            observation = record[side]
            tx = observation["transactions"][0]
            requested = case.get("probes", [])
            if side == "reference_raw":
                snapshots = tx["probes"]
                assert len(snapshots) == len(tx["phase_ids"]), (case["id"], snapshots, tx["phase_ids"])
                assert all(s["phase"] == phase for s, phase in zip(snapshots, tx["phase_ids"]))
                assert all([v["name"] for v in s["values"]] == requested for s in snapshots)
            else:
                phases = tx["phases"]
                assert all([v["name"] for v in p["probes"]] == requested for p in phases)
        if case["id"] in {"audit-parts-h-and-request-headers-b", "audit-parts-omit-h"}:
            # Evidence keys identify the sides; do not infer direction from data shape.
            assert set(record) >= {"actual_raw", "reference_raw"}
            expected = case["id"] == "audit-parts-h-and-request-headers-b"
            for side in ("actual_raw", "reference_raw"):
                raw_audit = record[side]["transactions"][0]["audit"]
                audit = json.loads(raw_audit) if isinstance(raw_audit, str) else raw_audit
                transaction = audit["transaction"]
                headers = transaction["request"].get("headers", {})
                if expected:
                    assert headers.get("X-Slate-Audit") == "visible", (side, audit)
                    assert any("known-audit-message" in json.dumps(m) for m in transaction.get("messages", [])), (side, audit)
                else:
                    # The reference honors explicit omission of B and H.
                    # Candidate also omits configured parts here; keep
                    # that semantic difference visible rather than normalizing it away.
                    if side == "reference_raw":
                        assert "X-Slate-Audit" not in headers, (side, audit)
                        assert not any("must-be-omitted" in json.dumps(m) for m in transaction.get("messages", [])), (side, audit)
                    else:
                        assert "X-Slate-Audit" not in headers, (side, audit)
        if case["id"].startswith("redirect-"):
            assert row.get("status") in {"equal", "difference"}, row
            actual_url = record["actual_raw"]["transactions"][0]["intervention"]["url"]
            reference_url = record["reference_raw"]["transactions"][0]["intervention"]["url"]
            assert actual_url == list(b"/login" if "307" not in case["id"] else b"/login307")
            assert reference_url == ("/login" if "307" not in case["id"] else "/login307")
    print(f"PASS: Slate CLI processed {len(cases)} checked-in cases through both adapters; evidence={evidence}")
