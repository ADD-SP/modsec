#!/usr/bin/env python3
"""Offline smoke test for reference-unit JSONL row isolation."""

import json
import pathlib
import subprocess
import tempfile


ROOT = pathlib.Path(__file__).resolve().parents[1]


def build_adapter():
    result = subprocess.run(
        ["cargo", "build", "--locked", "--message-format=json"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    )
    for line in result.stdout.splitlines():
        event = json.loads(line)
        if event.get("reason") == "compiler-artifact" and event.get("target", {}).get("name") == "official-adapter":
            executable = event.get("executable")
            if executable:
                return pathlib.Path(executable)
    raise AssertionError("Cargo emitted no official-adapter executable artifact")


def main():
    adapter = build_adapter()
    with tempfile.TemporaryDirectory() as temporary:
        tmp = pathlib.Path(temporary)
        reference = tmp / "unit_reference"
        subprocess.run(
            ["g++", "-std=c++17", "-I/opt/modsecurity-3.0.17",
             "-I/opt/modsecurity-3.0.17/others", "-I/usr/local/include",
             str(ROOT / "unit_reference.cpp"), "-L/usr/local/lib",
             "-lmodsecurity", "-o", str(reference)],
            check=True,
        )
        fixture = tmp / "synthetic.json"
        fixture.write_text(
            '[{"type":"tfn","name":"lowercase","input":"A","ret":1,"output":"a"}]',
            encoding="utf-8",
        )
        imported = subprocess.run(
            [str(adapter), "--unit", str(fixture)], text=True,
            capture_output=True, check=True,
        ).stdout
        valid = json.loads(imported)
        malformed = "{not json"
        good = valid
        good["unit"]["flags"].pop("libinjection_override", None)
        good["unit"].pop("capture", None)
        absent_optional = json.loads(json.dumps(good))
        for key in ("name", "param", "capture", "flags"):
            absent_optional["unit"].pop(key, None)
        bad_cases = []
        for key, wrong in (("name", None), ("param", 7), ("capture", None), ("mode", 7), ("flags", None)):
            bad = json.loads(json.dumps(good))
            bad["unit"][key] = wrong
            bad_cases.append(bad)
        for wrong in (None, 7, []):
            bad = json.loads(json.dumps(good))
            bad["unit"]["flags"] = {"libinjection_override": wrong}
            bad_cases.append(bad)
        cases = [good, *bad_cases, absent_optional, good]
        payload = "\n".join(json.dumps(case, separators=(",", ":")) for case in cases) + "\n"
        run = subprocess.run(
            [str(adapter), "--reference-unit", str(reference), str(tmp)],
            input=payload, text=True, capture_output=True, check=True,
        )
        rows = [json.loads(line) for line in run.stdout.splitlines()]
        assert len(rows) == len(cases), f"expected {len(cases)} output rows, got {len(rows)}"
        assert rows[0]["id"] == valid["id"]
        assert rows[0]["ledger"]["reference"]["status"] != "invalid_case"
        for index, row in enumerate(rows):
            assert row["id"] == cases[index]["id"], row
        for row in rows[1:1 + len(bad_cases)]:
            assert row["ledger"]["reference"]["status"] == "invalid_case", row
        assert rows[-2]["ledger"]["reference"]["status"] != "invalid_case"
        assert rows[-1]["ledger"]["reference"]["status"] != "invalid_case"
        print("reference-unit synthetic rows: typed malformed fields rejected; absent optional fields and valid neighbors preserved")


if __name__ == "__main__":
    main()
