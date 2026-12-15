#!/usr/bin/env python3
"""Run one explicitly named benign KAT through both ordinary-label clients."""
import hashlib
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent
EXPECTED = (ROOT / "fixtures.rules").read_bytes()

def main():
    if len(sys.argv) != 3:
        raise SystemExit("usage: run_named_pair.py NATIVE_BINARY RUST_BINARY")
    fixture = ROOT / "fixtures.rules"
    before = fixture.read_bytes()
    digest = hashlib.sha256(before).hexdigest()
    if before != EXPECTED:
        raise SystemExit("UNAVAILABLE changed fixture bytes")
    results = []
    for name, command in (("native", [sys.argv[1], "--named-pair-kat", str(fixture)]),
                          ("rust", [sys.argv[2], "--named-pair-kat", str(fixture)])):
        try:
            run = subprocess.run(command, check=False, capture_output=True, text=True)
        except OSError as error:
            raise SystemExit(f"UNAVAILABLE {name} client error: {error}")
        if run.returncode or not run.stdout.strip():
            raise SystemExit(f"UNAVAILABLE {name} client result={run.returncode} stderr={run.stderr!r}")
        results.append((name, run.stdout))
    after = fixture.read_bytes()
    if after != before or hashlib.sha256(after).hexdigest() != digest:
        raise SystemExit("UNAVAILABLE fixture changed during execution")
    for name, output in results:
        lines = output.splitlines()
        if len(lines) != 2 or not lines[0].startswith("KAT method=POST ") or not lines[1].startswith("NONMATCH method=GET "):
            raise SystemExit(f"UNAVAILABLE {name} output missing/ambiguous binding: {output!r}")
        print(f"{name}_observation={output!r}")
    print(f"binding=ordinary-labels/explicit-named-kat fixture={fixture.name} bytes={len(before)} sha256={digest}")

if __name__ == "__main__":
    main()
