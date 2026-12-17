"""Compare retained ordinary data fields, preserving transaction and rule order."""
import json
import pathlib
import re

root = pathlib.Path(__file__).parent
rust = {}
for line in (root / 'after.out').read_text().splitlines():
    match = re.fullmatch(r'fixture=(\S+) method=(\S+) id=(\d+) data=Some\((".*")\)', line)
    if match:
        fixture, method, rule, data = match.groups()
        rust.setdefault(fixture, []).append((method, int(rule), json.loads(data)))
for fixture, actual in rust.items():
    expected = []
    method = None
    for line in (root / (fixture + '.native.out')).read_text().splitlines():
        if line.startswith('method='):
            method = line.split()[0].split('=')[1]
        match = re.fullmatch(r'id=(\d+) message=".*" data=(".*")', line)
        if match:
            rule, data = match.groups()
            expected.append((method, int(rule), json.loads(data)))
    assert actual == expected, fixture
    print(f'{fixture}: {len(actual)} retained records equal')
assert len(rust) == 12
