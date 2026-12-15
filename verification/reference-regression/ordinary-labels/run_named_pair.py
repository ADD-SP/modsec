#!/usr/bin/env python3
"""Run one explicitly named benign KAT through both ordinary-label clients."""
import hashlib
import pathlib
import subprocess
import sys
from dataclasses import dataclass

ROOT = pathlib.Path(__file__).resolve().parent
# Independent constant: never derive the expected input from the mutable fixture.
EXPECTED = b"SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:6501,phase:1,pass,log,msg:'fruit method',logdata:'method-data',tag:'fruit:synthetic',tag:'fruit:ordered'\"\n"
EXPECTED_SHA256 = hashlib.sha256(EXPECTED).hexdigest()

@dataclass(frozen=True)
class Binding:
    name: str
    byte_length: int
    sha256: str

@dataclass(frozen=True)
class ClientObservation:
    client: str
    returncode: int
    stdout: bytes
    stderr: bytes
    binding: Binding
    kat_line: bytes
    nonmatch_line: bytes

def parse_client(name, stdout, digest, size):
    # Keep exact streams at the boundary; decode only for validating the protocol.
    try:
        output = stdout.decode("utf-8")
    except UnicodeDecodeError as error:
        raise SystemExit(f"UNAVAILABLE {name} output is not UTF-8: {error}")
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
    return ClientObservation(name, 0, stdout, b"", Binding("ordinary-labels/explicit-named-kat", size, digest),
                             lines[1].encode("utf-8"), lines[2].encode("utf-8"))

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
            run = subprocess.run(command, check=False, capture_output=True)
        except OSError as error:
            raise SystemExit(f"UNAVAILABLE {name} client error: {error}")
        if run.returncode or not run.stdout.strip():
            raise SystemExit(f"UNAVAILABLE {name} client result={run.returncode} stderr={run.stderr!r}")
        parsed = parse_client(name, run.stdout, identity[1], identity[0])
        results.append(ClientObservation(name, run.returncode, run.stdout, run.stderr,
                                         parsed.binding, parsed.kat_line, parsed.nonmatch_line))
    after = fixture.read_bytes()
    if after != before or hashlib.sha256(after).hexdigest() != digest:
        raise SystemExit("UNAVAILABLE fixture changed during execution")
    for observation in results:
        print(f"{observation.client}_observation="
              f"returncode={observation.returncode} stdout={observation.stdout!r} "
              f"stderr={observation.stderr!r} binding={observation.binding!r} "
              f"kat={observation.kat_line!r} nonmatch={observation.nonmatch_line!r}")
    print(f"binding=ordinary-labels/explicit-named-kat fixture={fixture.name} bytes={len(before)} sha256={digest}")

if __name__ == "__main__":
    main()
