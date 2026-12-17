"""Compare retained ordinary garden-label observations, not a new execution."""
from pathlib import Path
root = Path(__file__).resolve().parent
count = differences = 0
for stem in ["ARGS", "ARGS_GET", "ARGS-groups", "ARGS_GET-groups", "ARGS-plain", "ARGS_GET-plain"]:
    native = (root / f"{stem}.native.txt").read_text().splitlines()
    before = (root / f"{stem}.baseline.txt").read_text().splitlines()
    fixed = (root / f"{stem}.fixed.txt").read_text().splitlines()
    assert len(native) == len(before) == len(fixed) == 11
    assert [line.split("\t")[0] for line in native] == [line.split("\t")[0] for line in before]
    assert native == fixed, stem
    changed = sum(a != b for a, b in zip(native, before))
    print(f"{stem}: 11 aligned fixed observations; {changed} baseline differences")
    count += len(native)
    differences += changed
print(f"total: {count} aligned; {differences} baseline differences repaired")
