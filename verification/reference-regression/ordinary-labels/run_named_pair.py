#!/usr/bin/env python3
"""Run one explicitly named benign KAT through both ordinary-label clients."""
import hashlib
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent
# Independent constant: never derive the expected input from the mutable fixture.
EXPECTED = b"SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:6501,phase:1,pass,log,msg:'fruit method',logdata:'method-data',tag:'fruit:synthetic',tag:'fruit:ordered'\"\n"
EXPECTED_SHA256 = hashlib.sha256(EXPECTED).hexdigest()

def parse_client(name, output, digest, size):
    lines = output.splitlines()
    if len(lines) != 3:
        raise SystemExit(f"UNAVAILABLE {name} output line count: {output!r}")
    binding = f"READ binding=ordinary-labels/explicit-named-kat bytes={size} bytes_hex={EXPECTED.hex()}"
    if lines[0] != binding:
        raise SystemExit(f"UNAVAILABLE {name} read binding/identity mismatch: {lines[0]!r}")
    if lines[1] != "KAT method=POST outcome=Continue messages=1 id=6501 msg=fruit method data=method-data tags=fruit:synthetic,fruit:ordered":
        raise SystemExit(f"UNAVAILABLE {name} typed KAT output mismatch: {lines[1]!r}")
    if lines[2] != "NONMATCH method=GET outcome=Continue messages=0":
        raise SystemExit(f"UNAVAILABLE {name} typed nonmatch output mismatch: {lines[2]!r}")
    return (lines[1], lines[2])

def main():
    if len(sys.argv) != 3:
        raise SystemExit("usage: run_named_pair.py NATIVE_BINARY RUST_BINARY")
    fixture = ROOT / "fixtures.rules"
    before = fixture.read_bytes()
    digest = hashlib.sha256(before).hexdigest()
    if before != EXPECTED or digest != EXPECTED_SHA256:
        raise SystemExit("UNAVAILABLE changed fixture bytes")
    identity = (len(EXPECTED), EXPECTED_SHA256)
    results = []
    for name, command in (("native", [sys.argv[1], "--named-pair-kat", str(fixture)]),
                          ("rust", [sys.argv[2], "--named-pair-kat", str(fixture)])):
        try:
            run = subprocess.run(command, check=False, capture_output=True, text=True)
        except OSError as error:
            raise SystemExit(f"UNAVAILABLE {name} client error: {error}")
        if run.returncode or not run.stdout.strip():
            raise SystemExit(f"UNAVAILABLE {name} client result={run.returncode} stderr={run.stderr!r}")
        results.append((name, parse_client(name, run.stdout, identity[1], identity[0])))
    after = fixture.read_bytes()
    if after != before or hashlib.sha256(after).hexdigest() != digest:
        raise SystemExit("UNAVAILABLE fixture changed during execution")
    for name, output in results:
        print(f"{name}_observation={output!r}")
    print(f"binding=ordinary-labels/explicit-named-kat fixture={fixture.name} bytes={len(before)} sha256={digest}")

if __name__ == "__main__":
    main()
