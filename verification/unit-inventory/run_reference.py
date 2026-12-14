#!/usr/bin/env python3
"""Build the test-only native runner and execute a small known-answer smoke set."""
import pathlib
import subprocess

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
