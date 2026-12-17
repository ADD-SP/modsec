"""Check only the synthetic, load-only public observations in this directory."""
from pathlib import Path

root = Path(__file__).parent
native = (root / "native.raw").read_text().splitlines()
assert native.pop(0) == "ModSecurity v3.0.17 (Linux)"
before = (root / "before.raw").read_text().splitlines()
after = (root / "after.raw").read_text().splitlines()
assert len(native) == len(before) == len(after) == 17
assert sum(" accepted " in line for line in native) == 11
# The native failed ruleset's default value is not a successful configuration.
def normalized(lines):
    return [line.split(" rejected ")[0] + " rejected" if " rejected " in line else line for line in lines]
assert normalized(native) == normalized(after)
deltas = [(a, b) for a, b in zip(normalized(before), normalized(after)) if a != b]
assert len(deltas) == 9  # eight formerly capped digit spellings, and +3
print("17 ordinary load cases agree; 9 prior admission deltas repaired")
