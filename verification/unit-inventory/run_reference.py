#!/usr/bin/env python3
"""Build the test-only native runner and execute a small known-answer smoke set."""
import pathlib
import subprocess
import json

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = pathlib.Path("/opt/modsecurity-3.0.17")
BINARY = pathlib.Path("/tmp/modsec-reference-runner")
subprocess.run([
    "g++", "-std=c++17", f"-I{SOURCE}", "-I/usr/local/include",
    str(ROOT / "verification/unit-inventory/reference_runner.cpp"),
    "-L/usr/local/lib", "-lmodsecurity", "-Wl,-rpath,/usr/local/lib",
    "-o", str(BINARY),
], check=True)
rows = "tfn\tlowercase\t\tHeLLo\nop\tcontains\tell\tHello\n"
actual = subprocess.run([str(BINARY)], input=rows, text=True,
                        capture_output=True, check=True).stdout
expected = "OK\thello\nMATCH\tHello\n"
if actual != expected:
    raise SystemExit(f"reference known-answer mismatch: actual={actual!r}")
print(actual, end="")

# Replay fixture values independently of the upstream harness. Keep expected
# fields in the report only; the native caller receives inputs, never expecteds.
FIXTURES = SOURCE / "test/test-cases/secrules-language-tests"
for category, folder in (("transformations", "transformations"), ("operators", "operators")):
    for path in sorted((FIXTURES / folder).rglob("*.json")):
        cases = json.loads(path.read_text(encoding="utf-8"))
        rows, selected = [], []
        for ordinal, case in enumerate(cases):
            typ = case.get("type")
            if typ not in ("op", "tfn"):
                continue
            name = case.get("name", path.stem)
            value = case.get("input", "")
            arg = case.get("param", "")
            # Current native wire format is line-oriented. Do not alter or
            # silently normalize bytes: explicitly identify unsupported rows.
            if any(ch in value + arg + name for ch in "\t\r\n\x00"):
                selected.append({"source": str(path.relative_to(FIXTURES)), "ordinal": ordinal,
                                 "status": "unsupported", "reason": "line protocol cannot carry control bytes",
                                 "expected": case.get("ret")})
                continue
            kind = "tfn" if category == "transformations" else "op"
            rows.append(f"{kind}\t{name}\t{arg}\t{value}\n")
            selected.append({"source": str(path.relative_to(FIXTURES)), "ordinal": ordinal,
                             "status": "pending", "expected": case.get("ret")})
        if rows:
            result = subprocess.run([str(BINARY)], input="".join(rows), text=True,
                                    capture_output=True, check=True, errors="surrogateescape").stdout.splitlines()
            ri = iter(result)
            for entry in selected:
                if entry["status"] == "pending":
                    entry["actual"] = next(ri, None)
                    entry["status"] = "actual-recorded"
        for entry in selected:
            print(json.dumps(entry, ensure_ascii=True, sort_keys=True))
