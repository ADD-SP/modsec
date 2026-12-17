"""Compare ordered public retained records; callbacks are native evidence only."""
import json
from pathlib import Path
import re

root = Path(__file__).parent
blocks = (root / "after.out").read_text().split("file=")[1:]
assert len(blocks) == 8
for block in blocks:
    name = block.splitlines()[0]
    native = (root / f"{name}.native.out").read_text()
    assert 'load=5 error=""' in native
    assert "load=accepted" in block
    def records(text, rust=False, callback=False):
        result = []
        for line in text.splitlines():
            prefix = "callback id=" if callback else "id="
            if not line.startswith(prefix):
                continue
            if rust:
                line = re.sub(r'Some\(("(?:[^"\\]|\\.)*")\)', r'\1', line)
            match = re.fullmatch(r'(?:callback )?id=(\d+) message=("(?:[^"\\]|\\.)*") data=("(?:[^"\\]|\\.)*")', line)
            assert match, line
            result.append((int(match[1]), json.loads(match[2]), json.loads(match[3])))
        return result
    assert records(native) == records(block, True), name
    assert records(native, callback=True) == records(native), name
    assert native.count("body=1 logging=1") == 3
    assert native.count("headers=1 intervention=0 status=0 disruptive=0") == 3
    print(f"{name}: accepted; 3 transactions; ordered retained messages/data agree; native callbacks agree with retained records")
print("8 configurations / 24 transactions per side; finite ordinary compatibility scope only")
