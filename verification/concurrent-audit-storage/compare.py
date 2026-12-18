"""Compare only newly generated synthetic garden evidence; no external input paths."""
import hashlib
from pathlib import Path
import re

root = Path(__file__).resolve().parent
native = (root / "native.txt").read_text()
rust = (root / "rust.txt").read_text()
assert "ModSecurity v3.0.17" in native and "LOAD 0 " in native
assert "CLEANED 1" in native

def files(text, prefix):
    result = {}
    for path, content in re.findall(r"FILE ([^\n]+)\n(.*?)END_FILE", text, re.S):
        if not path.startswith(prefix):
            continue
        match = re.fullmatch(r"(?:records/)?(\d{8})/(\d{8}-\d{4})/(\d{8}-\d{6})-(apple|pear)", path)
        assert match, path
        day, minute, second, identity = match.groups()
        assert minute.startswith(day) and second.startswith(minute)
        assert identity not in result
        result[identity] = (path, content)
    assert set(result) == {"apple", "pear"}
    return result

n = files(native, "records/")
r = files(rust, "2026")
for identity, (path, content) in n.items():
    row = next(line for line in native.splitlines() if f" {path} " not in line and f" {identity} - /tmp/" in line)
    # Native index uses an absolute private scratch path.
    fields = row.split()
    assert fields[-4].endswith(path)
    assert float(fields[-2]) == len(content.encode())
    assert fields[-1] == "md5:" + hashlib.md5(content.encode()).hexdigest()
    assert f"TX {identity} connection=1 uri=1 headers=1 logging=1" in native
for identity, (path, content) in r.items():
    row = next(line for line in rust.splitlines() if line.startswith(identity + "\t"))
    assert row.split("\t") == [identity, path, str(len(content.encode())), "md5:" + hashlib.md5(content.encode()).hexdigest()]

def normalized(content):
    content = re.sub(r"---[A-Za-z0-9]+---([AZ])--", r"---BOUNDARY---\1--", content)
    return re.sub(r"\[\d{2}/Dec/2026:\d{2}:\d{2}:\d{2} \+0000\]", "[TIME]", content)

for identity in n:
    assert normalized(n[identity][1]) == normalized(r[identity][1])
print("PASS: apple/pear A/Z records, distinct identity, date/minute/second-ID hierarchy, associated paths/lengths/MD5")
print("Normalized only generated boundaries and timestamp labels; retained identities, endpoints, section order and exact remaining bytes.")
print("LIMIT: native HTTP index and absolute paths differ intentionally from host TSV/relative paths; no full Concurrent parity claimed.")
