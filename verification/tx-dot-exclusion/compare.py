"""Compare only ordinary public admission, callback/retained echo and continuation."""
import json
from pathlib import Path
import re

root = Path(__file__).parent
rust = (root / "after.out").read_text()
blocks = rust.split("file=")[1:]
assert len(blocks) == len(list(root.glob("*.conf")))
original = blocks.pop(next(i for i,b in enumerate(blocks) if b.splitlines()[0].endswith("/original.conf")))
assert "load=accepted" in original


def records(text, rust_side=False):
    result = []
    for line in text.splitlines():
        if not (line.startswith("callback id=") or line.startswith("id=")):
            continue
        if rust_side:
            line = re.sub(r'Some\(("(?:[^"\\]|\\.)*")\)', r'\1', line)
        match = re.fullmatch(r'(callback )?id=(\d+) message=("(?:[^"\\]|\\.)*") data=("(?:[^"\\]|\\.)*")', line)
        assert match, line
        result.append((bool(match[1]), int(match[2]), json.loads(match[3]), json.loads(match[4])))
    return result

for block in blocks:
    filename = Path(block.splitlines()[0]).stem
    native = (root / f"{filename}.native.out").read_text()
    assert 'load=4 error=""' in native
    assert "load=accepted" in block
    assert records(native) == records(block, True), filename
    assert re.findall(r"method=(\w+) headers=Continue", block) == ["POST", "GET", "POST"]
    assert len(re.findall(r"headers=1 intervention=0 status=0 disruptive=0", native)) == 3
    print(f"{filename}: admission agrees; ordered callback/retained message/data agree; 3 transactions continue")
print(f"{len(blocks)} configurations / {len(blocks)*3} transactions per implementation; no broad compatibility claim")

assert records(original, True) == []
for stem in ["all", "exclude-first", "missing", "mixed", "query-excluded", "tx-only"]:
    assert records((root / f"{stem}-dot.native.out").read_text()) == records((root / f"{stem}-colon.native.out").read_text())
print("Six dot/colon pairs have identical native effective selection; original admission uses public #1228 receipt 7821923494")
