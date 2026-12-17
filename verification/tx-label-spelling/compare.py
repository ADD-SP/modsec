"""Compare only ordered public message ID, text and logdata for garden fixtures."""
import re
import sys
from pathlib import Path

root = Path(__file__).parent
observations = {}
current = None
for line in (root / sys.argv[1]).read_text().splitlines():
    if line.startswith("file "):
        current = Path(line.split()[1]).stem
        observations[current] = []
    elif line.startswith("message "):
        match = re.fullmatch(r'message (\d+) Some\("([^"]*)"\) Some\("([^"]*)"\)', line)
        if match is None:
            raise ValueError("Unexpected garden message format")
        observations[current].append(match.groups())

differences = 0
for name, records in observations.items():
    native = []
    lines = (root / f"{name}.native.raw.txt").read_text().splitlines()
    if not any(re.fullmatch(r"load [1-9][0-9]*", line) for line in lines):
        raise ValueError("Native fixture did not load")
    for phase in ["uri 1", "headers 1", "logging 1"]:
        if lines.count(phase) != 3:
            raise ValueError("Incomplete native garden phase results")
    for line in lines:
        if "log ModSecurity:" in line:
            match = re.search(r'\[id "(\d+)"\].*?\[msg "([^"]*)"\].*?\[data "([^"]*)"\]', line)
            if match is None:
                raise ValueError("Unexpected native garden message format")
            native.append(match.groups())
    same = native == records
    differences += not same
    print(f"{name}: {'agree' if same else 'DIFFER'}; native={len(native)} rust={len(records)} messages")
    if not same:
        print(f"native={native!r}\nrust={records!r}")
print(f"{len(observations)} configurations, {3 * len(observations)} fresh transactions per engine; {differences} differing message sequences")
if not observations:
    raise ValueError("No garden observations parsed")
sys.exit(bool(differences))
