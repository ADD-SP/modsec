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
        payload = json.dumps(valid, separators=(",", ":")) + "\n" + malformed + "\n" + json.dumps(valid, separators=(",", ":")) + "\n"
        run = subprocess.run(
            [str(adapter), "--reference-unit", str(reference), str(tmp)],
            input=payload, text=True, capture_output=True, check=True,
        )
        rows = [json.loads(line) for line in run.stdout.splitlines()]
        assert len(rows) == 3, f"expected three output rows, got {len(rows)}"
        assert rows[0]["id"] == valid["id"]
        assert rows[0]["ledger"]["reference"]["status"] != "invalid_case"
        assert rows[1]["id"] == "reference-unit-line-2"
        assert rows[1]["ledger"]["reference"]["status"] == "invalid_case"
        assert rows[1]["ledger"]["reference"]["provenance"]["input_parse_error"] is True
        assert rows[2]["id"] == valid["id"]
        assert rows[2]["ledger"]["reference"]["status"] != "invalid_case"
        print("reference-unit synthetic rows: valid/malformed/valid; cardinality and row identities preserved")


if __name__ == "__main__":
    main()
