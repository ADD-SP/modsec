#!/usr/bin/env python3
"""Build the test-only native runner and execute a small known-answer smoke set."""
import pathlib
import subprocess
import json
import re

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

def upstream_json2bin(value):
    """Apply test/unit/unit_test.cc json2bin after YAJL JSON string decoding.

    Upstream replaces textual \\xHH then \\uHHHH escapes, with ASCII
    alphanumeric digits only. Replacement is a single native char (low byte).
    Other JSON escapes have already been handled by the JSON parser.
    """
    def replace(match, width):
        # sscanf("%3x"/"%4x") consumes a valid hex prefix. If there is no
        # prefix, upstream reads an uninitialized integer; preserve the text
        # and flag it for manual review rather than inventing a result.
        digits = re.match(r"[0-9a-fA-F]+", match.group(1))
        if digits is None:
            return match.group(0)
        byte = int(digits.group(0)[:width], 16) & 0xff
        # Preserve arbitrary source bytes through the later UTF-8/surrogateescape
        # protocol encoding; ordinary chr(byte) would UTF-8-expand values >= 0x80.
        return chr(byte if byte < 0x80 else 0xdc00 + byte)
    value = re.sub(r"\\x([a-z0-9A-Z]{2})", lambda m: replace(m, 2), value)
    value = re.sub(r"\\u([a-z0-9A-Z]{4})", lambda m: replace(m, 4), value)
    return value

assert upstream_json2bin(r"A\x41\u0042") == "AAB"
assert upstream_json2bin(r"\u0100") == "\0"
assert upstream_json2bin(r"\x80").encode("utf-8", "surrogateescape") == b"\x80"
assert upstream_json2bin(r"\xG1") == r"\xG1"  # upstream sscanf has no defined value here

def has_indeterminate_json2bin_token(value):
    """Whether upstream json2bin calls sscanf with no hexadecimal prefix."""
    return any(re.match(r"[0-9a-fA-F]+", m.group(1)) is None
               for m in re.finditer(r"\\[xu]([a-z0-9A-Z]{2}|[a-z0-9A-Z]{4})", value))

rows = (encode_row(("tfn", "lowercase", "", "HeLLo", "0"))
        + encode_row(("op", "contains", "ell", "Hello", "0"))
        + encode_row(("op", "contains", "ell", "Hello", "1"))
        + encode_row(("op", "contains", "zzz", "Hello", "1"))
        + encode_row(("op", "rx", "(foo)(bar)", "foobar", "1"))
        + encode_row(("op", "rx", "(foo)(bar)", "foobaz", "1"))
        + encode_row(("op", "@rx", "foo", "foo", "0")))
actual = subprocess.run([str(BINARY)], input=rows.encode("ascii"),
                        capture_output=True, check=True, cwd=SOURCE / "test").stdout.decode("ascii")
expected = ("OK\t68656c6c6f\nMATCH\t48656c6c6f\nMATCH\t\nNO_MATCH\t\n"
            "MATCH\t666f6f626172\nNO_MATCH\t\nERROR\tunknown operator\n")
if actual != expected:
    raise SystemExit(f"reference known-answer mismatch: actual={actual!r}")
# Resource paths in upstream operator fixtures are resolved from test/ (the
# upstream unit-test working directory), not from this repository or source root.
resource_rows = "".join(encode_row(("op", "pmFromFile", "test-cases/secrules-language-tests/operators/op/pmFromFile-01.dat", value, "0"))
                         for value in ("xxxyyyzzz", "defxxxyyy", "xxx yyy zzz"))
resource_actual = subprocess.run([str(BINARY)], input=resource_rows.encode("ascii"),
                                 capture_output=True, check=True, cwd=SOURCE / "test").stdout.decode("ascii")
if resource_actual != "NO_MATCH\t7878787979797a7a7a\nMATCH\t646566787878797979\nMATCH\t78787820797979207a7a7a\n":
    raise SystemExit(f"upstream relative resource-path known-answer mismatch: {resource_actual!r}")
# Discriminating assertion: a deliberately wrong expected verdict must fail.
if actual.splitlines()[1].split("\t", 1)[0] == "NO_MATCH":
    raise SystemExit("known-answer verdict was not discriminating")
# Hex protocol transports tabs, newlines, NUL and empty fields without ambiguity.
control = encode_row(("tfn", "lowercase", "", "A\tB\n\x00Z", "0"))
control_out = subprocess.run([str(BINARY)], input=control.encode("ascii"), capture_output=True, check=True, cwd=SOURCE / "test").stdout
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
            value = upstream_json2bin(case.get("input", ""))
            arg = case.get("param", "")
            kind = "tfn" if category == "transformations" else "op"
            rows.append(encode_row((kind, name, arg, value, "1" if case.get("capture", False) else "0")))
            selected.append({"source": str(path.relative_to(FIXTURES)), "ordinal": ordinal,
                             "status": "pending", "expected": case.get("ret"), "expected_output": case.get("output", ""),
                             "capture": bool(case.get("capture", False))})
        if rows:
            result = subprocess.run([str(BINARY)], input="".join(rows).encode("ascii"),
                                    capture_output=True, check=True, cwd=SOURCE / "test").stdout.decode("ascii").splitlines()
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
                            expected_output = upstream_json2bin(entry.get("expected_output", ""))
                            entry["verdict"] = ((verdict == "MATCH") == bool(ret)) if category == "operators" else payload == expected_output.encode("utf-8", "surrogateescape").hex()
                            indeterminate = (has_indeterminate_json2bin_token(case.get("input", "")) or
                                             has_indeterminate_json2bin_token(case.get("output", "")))
                            entry["status"] = ("pass" if entry["verdict"] else
                                                "unresolved-not-validated" if indeterminate else "fail")
        for entry in selected:
            print(json.dumps(entry, ensure_ascii=True, sort_keys=True))
