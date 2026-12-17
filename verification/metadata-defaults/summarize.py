"""Bounded evidence sanity check, not a general compatibility oracle."""
from pathlib import Path
import re
root = Path(__file__).parent
native = re.split(r"^actions=", (root / "native.raw").read_text(), flags=re.M)[1:]
rust = re.split(r"^actions=", (root / "rust-after.raw").read_text(), flags=re.M)[1:]
assert len(native) == len(rust) == 96
accepted = 0
differences = []
for n, r in zip(native, rust):
    assert n.split(" later=")[0] == r.split(" later=")[0]
    ok = "load=-1" not in n
    assert ok == ("load=accepted" in r), (n, r)
    if not ok:
        continue
    accepted += 1
    observations = re.split(r"^method=", n, flags=re.M)[1:]
    rust_observations = re.findall(r"^method=(.*)$", r, flags=re.M)
    assert len(observations) == len(rust_observations) == 3
    for left, right in zip(observations, rust_observations):
        assert left.splitlines()[0] == right.split()[0]
        assert "headers=1 intervention=0" in left
        assert "outcome=Continue" in right
        if ("log=" in left) != ("messages=[]" not in right):
            differences.append((n.splitlines()[0], right.split()[0]))
print(f"cases={len(native)} accepted={accepted} rejected={len(native)-accepted}; admission, phase completion and no intervention agree")
print("Label content is retained in raw outputs and asserted by the permanent Rust regression; native fields reviewed separately. No nondeterministic log text is rewritten.")

print(f"Log-presence differences: {len(differences)}")
for difference in differences:
    print(difference)
