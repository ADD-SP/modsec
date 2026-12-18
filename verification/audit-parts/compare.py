"""Finite local known-answer comparison; no case generation or external I/O."""
import pathlib
import re

root = pathlib.Path(__file__).parent

def records(name):
    data = (root / name).read_bytes()
    result = {}
    for case in data.split(b"CASE ")[1:]:
        key = case.split(b"\n", 1)[0]
        record = case[case.index(b"---fruit---A--"):case.rindex(b"END\n")]
        # Only the A-section clock is normalized; identity and all bytes remain.
        record = re.sub(rb"\[\d{2}/[A-Za-z]{3}/\d{4}:\d{2}:\d{2}:\d{2} [+-]\d{4}\]", b"[CLOCK]", record, count=1)
        assert key not in result
        result[key] = record
    return result

a = records("native.txt")
b = records("rust.txt")
assert a.keys() == b.keys() and len(a) == 8
for key in a:
    assert a[key] == b[key], (key, a[key], b[key])
    print(key.decode(), "equal normalized bytes", len(a[key]))
# Known-answer/fault controls for framing, case accounting and normalization.
assert b"---fruit---D--\n\n\n---fruit---Z--" in a[b"ADZ"]
assert b"---fruit---H--\n\n" in a[b"AHZ"]
fault = dict(b)
fault[b"AHZ"] = fault[b"AHZ"].replace(b"---H--", b"---I--")
assert fault != a
assert re.sub(rb"\[CLOCK\]", b"[CLOCK]", a[b"AHZ"]) == a[b"AHZ"]
print("known-answer and changed-section fault controls passed")
