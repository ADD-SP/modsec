"""Check retained ordinary observations, not a new engine execution."""
from pathlib import Path

root = Path(__file__).parent
native = (root / "native.out").read_text().splitlines()[1:]
before = (root / "rust.before.out").read_text().splitlines()
fixed = (root / "rust.fixed.out").read_text().splitlines()
assert len(native) == len(before) == len(fixed) == 40
assert all(a.split("\t")[:2] == b.split("\t")[:2] == c.split("\t")[:2]
           for a, b, c in zip(native, before, fixed))
assert sum(a != b for a, b in zip(native[:20], before[:20])) == 4
assert native[:20] == fixed[:20]
assert before[20:] == fixed[20:]
assert sum(a != b for a, b in zip(native[20:], fixed[20:])) == 12
print("40 pairs; 20 literal cases aligned; 4 repaired; 20 pattern controls unchanged; 12 open pattern discrepancies")
