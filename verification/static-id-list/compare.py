#!/usr/bin/env python3
"""Check acceptance and ordered public garden delivery/retention, not internals."""
from pathlib import Path
HERE = Path(__file__).resolve().parent

def cases(file):
    result = {}
    for line in (HERE / 'evidence' / file).read_text().splitlines():
        if line.startswith('case='):
            current = []
            result[line[5:]] = current
        elif line.startswith(('load=', 'method=', 'delivery=', 'continue=', 'retained=')):
            current.append(line)
    return result

native, before, after = [cases(name) for name in ('native.raw', 'rust-before.raw', 'rust-after.raw')]
assert native.keys() == before.keys() == after.keys()
expected_mismatches = {'list', 'mixed', 'boundary', 'repeated', 'minimal'}
assert {name for name in native if before[name] != native[name]} == expected_mismatches
assert after == native
assert native['list'] == native['separate'] == native['repeated']
assert native['minimal'] == ['load=accepted', 'method=GET', 'continue=1', 'method=POST', 'continue=1', 'method=GET', 'continue=1']
assert native['invalid'] == ['load=rejected']
print('10 paired fixtures: load and ordered delivery/retention agree after fix; five baseline list rejections preserved.')
