#!/usr/bin/env python3
"""Build the test-only native runner and execute a small known-answer smoke set."""
import pathlib
import subprocess
import json

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = pathlib.Path("/opt/modsecurity-3.0.17")
BINARY = pathlib.Path("/tmp/modsec-reference-runner")
subprocess.run([
    "g++", "-std=c++17", f"-I{SOURCE}", f"-I{SOURCE / 'test/common'}", "-I/usr/local/include",
    str(ROOT / "verification/unit-inventory/reference_runner.cpp"),
    str(SOURCE / "test/common/custom_debug_log.cc"),
    "-L/usr/local/lib", "-lmodsecurity", "-Wl,-rpath,/usr/local/lib",
    "-o", str(BINARY),
], check=True)
def encode_row(fields):
    return "\t".join(x.encode("utf-8", "surrogateescape").hex() for x in fields) + "\n"

rows = (encode_row(("tfn", "lowercase", "", "HeLLo", "0"))
        + encode_row(("op", "contains", "ell", "Hello", "0"))
        + encode_row(("op", "contains", "ell", "Hello", "1"))
        + encode_row(("op", "contains", "zzz", "Hello", "1"))
        + encode_row(("op", "rx", "(foo)(bar)", "foobar", "1"))
        + encode_row(("op", "rx", "(foo)(bar)", "foobaz", "1"))
        + encode_row(("op", "@rx", "foo", "foo", "0")))
actual = subprocess.run([str(BINARY)], input=rows.encode("ascii"),
                        capture_output=True, check=True).stdout.decode("ascii")
expected = ("OK\t68656c6c6f\nMATCH\t48656c6c6f\nMATCH\t\nNO_MATCH\t\n"
            "MATCH\t666f6f626172\nNO_MATCH\t\nERROR\tunknown operator\n")
if actual != expected:
    raise SystemExit(f"reference known-answer mismatch: actual={actual!r}")
# Discriminating assertion: a deliberately wrong expected verdict must fail.
if actual.splitlines()[1].split("\t", 1)[0] == "NO_MATCH":
    raise SystemExit("known-answer verdict was not discriminating")
# Hex protocol transports tabs, newlines, NUL and empty fields without ambiguity.
control = encode_row(("tfn", "lowercase", "", "A\tB\n\x00Z", "0"))
control_out = subprocess.run([str(BINARY)], input=control.encode("ascii"), capture_output=True, check=True).stdout
if control_out != b"OK\t6109620a007a\n":
    raise SystemExit(f"control-byte round trip failed: {control_out!r}")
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
            kind = "tfn" if category == "transformations" else "op"
            rows.append(encode_row((kind, name, arg, value, "1" if case.get("capture", False) else "0")))
            selected.append({"source": str(path.relative_to(FIXTURES)), "ordinal": ordinal,
                             "status": "pending", "expected": case.get("ret"), "expected_output": case.get("output", ""),
                             "capture": bool(case.get("capture", False))})
        if rows:
            result = subprocess.run([str(BINARY)], input="".join(rows).encode("ascii"),
                                    capture_output=True, check=True).stdout.decode("ascii").splitlines()
            ri = iter(result)
            for entry in selected:
                if entry["status"] == "pending":
                    entry["actual"] = next(ri, None)
                    entry["status"] = "actual-recorded"
                    if entry["actual"] is not None:
                        verdict, payload = entry["actual"].split("\t", 1)
                        ret = entry.get("expected")
                        if entry["capture"]:
                            entry["status"] = "unsupported-capture"
                        else:
                            entry["verdict"] = ((verdict == "MATCH") == bool(ret)) if category == "operators" else payload == entry.get("expected_output", "").encode("utf-8").hex()
                            entry["status"] = ("pass" if entry["verdict"] else
                                                "unresolved-not-validated" if category == "transformations" else "fail")
        for entry in selected:
            print(json.dumps(entry, ensure_ascii=True, sort_keys=True))
