"""Bounded ordinary observations; no random-count or full compatibility claim."""
from pathlib import Path
import re
import sys

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent
native = re.split(r"^actions=", (root / "native.raw").read_text(), flags=re.M)[1:]
rust = re.split(r"^actions=", (root / "rust-after.raw").read_text(), flags=re.M)[1:]
assert len(native) == len(rust) == 128
accepted = transactions = logged = 0
for left, right in zip(native, rust):
    assert left.split(" later=")[0] == right.split(" later=")[0]
    assert ("load=-1" not in left) == ("load=accepted" in right), (left, right)
    if "load=-1" in left:
        continue
    accepted += 1
    native_tx = re.split(r"^method=", left, flags=re.M)[1:]
    rust_tx = re.findall(r"^method=(.*)$", right, flags=re.M)
    assert len(native_tx) == len(rust_tx) == 3
    for n, r in zip(native_tx, rust_tx):
        transactions += 1
        assert n.splitlines()[0] == r.split()[0]
        assert "headers=1 intervention=0" in n
        assert "outcome=Continue" in r
        assert ("log=" in n) == ("messages=[]" not in r), (left, right)
        if "log=" not in n:
            continue
        logged += 1
        assert n.count("log=") == r.count("RuleMessage {") == 1
        assert '[id "251401"]' in n and 'rule_id: 251401' in r
        for field in ["accuracy", "maturity"]:
            number = re.search(r'\[' + field + r' "(-?\d+)"\]', n).group(1)
            assert f"{field}: Some({number})" in r, (field, n, r)
print(f"cases=128 accepted={accepted} rejected={128-accepted} transactions={transactions} logged={logged}")
print("Admission, phase completion, no intervention, log presence/count, rule association and numeric message metadata agree.")
print("Native time/random transaction IDs are retained raw and not compared; ordered case/transaction positions define association. No log text is rewritten.")
