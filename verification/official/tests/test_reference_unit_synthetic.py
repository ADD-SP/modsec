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
        missing_mode = json.loads(json.dumps(good))
        missing_mode["unit"].pop("mode")
        missing_input = json.loads(json.dumps(good))
        missing_input["unit"].pop("input")
        malformed_bytes = json.loads(json.dumps(good))
        malformed_bytes["unit"]["input"] = {"other": [65]}
        cases = [good, *bad_cases, missing_mode, missing_input, malformed_bytes, absent_optional, good]
        # Keep malformed JSON between valid JSON rows to verify line-local failure.
        payload_lines = [json.dumps(case, separators=(",", ":")) for case in cases[:1 + len(bad_cases)]]
        payload_lines += [malformed] + [json.dumps(case, separators=(",", ":")) for case in cases[1 + len(bad_cases):]]
        payload = "\n".join(payload_lines) + "\n"
        run = subprocess.run(
            [str(adapter), "--reference-unit", str(reference), str(tmp)],
            input=payload, text=True, capture_output=True, check=True,
        )
        rows = [json.loads(line) for line in run.stdout.splitlines()]
        assert len(rows) == len(cases) + 1, f"expected {len(cases) + 1} output rows, got {len(rows)}"
        assert rows[0]["id"] == valid["id"]
        assert rows[0]["ledger"]["reference"]["status"] == "observed", rows[0]
        assert rows[0]["ledger"]["reference"]["ret"] is True, rows[0]
        assert rows[0]["ledger"]["reference"]["output"] == [97], rows[0]
        first = rows[0]
        assert first["ledger"]["reference"]["status"] == "observed", first
        assert first["ledger"]["assertions"][0]["reference"] == {
            "observed": True, "assertion": "not_applicable",
            "reason": "upstream does not assert transformation return values",
        }, first
        assert first["ledger"]["assertions"][1]["reference"]["assertion"] == "pass", first
        counts = first["ledger"]["reference"]["assertion_counts"]
        assert counts["total"] == len(first["ledger"]["assertions"]), counts
        assert counts["pass"] == 1 and counts["not_applicable"] == 1, counts
        assert counts["fail"] == counts["pending"] == counts["unsupported"] == 0, counts
        assert first["ledger"]["compatibility"] == "pending", first
        # The malformed row carries its physical input line, diagnostic, and no executor provenance.
        malformed_row_index = 1 + len(bad_cases)
        malformed_row = rows[malformed_row_index]
        assert malformed_row["id"] == f"reference-unit-line-{malformed_row_index + 1}", malformed_row
        assert malformed_row["original"]["source_line"] == malformed_row_index + 1, malformed_row
        assert malformed_row["ledger"]["reference"]["status"] == "invalid_case", malformed_row
        assert malformed_row["ledger"]["reference"]["errors"][0]["display"], malformed_row
        assert malformed_row["ledger"]["reference"]["provenance"]["input_parse_error"] is True, malformed_row
        after_malformed = rows[malformed_row_index + 1:]
        after_cases = cases[1 + len(bad_cases):]
        for row, case in zip(after_malformed, after_cases):
            assert row["id"] == case["id"], row
        for row in rows[1:1 + len(bad_cases)]:
            assert row["ledger"]["reference"]["status"] == "invalid_case", row
        for row, diagnostic in zip(rows[1 + len(bad_cases) + 1:1 + len(bad_cases) + 4],
                                   ("unit.mode must be a string", "missing input bytes", "missing input bytes")):
            assert row["ledger"]["reference"]["status"] == "invalid_case", row
            assert row["ledger"]["reference"]["errors"][0]["display"] == diagnostic, row
        assert rows[-2]["ledger"]["reference"]["status"] != "invalid_case"
        assert rows[-1]["ledger"]["reference"]["status"] != "invalid_case"
        # A separate inert executor verifies invalid shapes are rejected before
        # dispatch. It is not the ModSecurity reference implementation.
        fake = tmp / "fake-executor"
        received = tmp / "received.tsv"
        fake.write_text(
            "#!/bin/sh\n"
            "while IFS= read -r line; do\n"
            f"  printf '%s\\n' \"$line\" >> {received}\n"
            "  printf '1\\t-\\t-\\n'\n"
            "done\n",
            encoding="utf-8",
        )
        fake.chmod(0o755)
        dispatch_cases = [good, missing_mode, missing_input, malformed_bytes, good]
        dispatch_payload = "\n".join(
            json.dumps(case, separators=(",", ":")) for case in dispatch_cases
        ) + "\n"
        dispatched = subprocess.run(
            [str(adapter), "--reference-unit", str(fake), str(tmp)],
            input=dispatch_payload, text=True, capture_output=True, check=True,
        )
        dispatch_rows = [json.loads(line) for line in dispatched.stdout.splitlines()]
        assert len(dispatch_rows) == len(dispatch_cases), dispatch_rows
        assert [row["ledger"]["reference"]["status"] for row in dispatch_rows] == [
            "observed", "invalid_case", "invalid_case", "invalid_case", "observed"
        ], dispatch_rows
        assert dispatch_rows[0]["ledger"]["reference"]["ret"] is True
        assert dispatch_rows[0]["ledger"]["reference"]["output"] == []
        assert len(received.read_text(encoding="utf-8").splitlines()) == 2
        print("reference-unit synthetic rows: typed malformed fields rejected; absent optional fields and valid neighbors preserved")


if __name__ == "__main__":
    main()
