#!/usr/bin/env python3
"""Compare only the fixed ordinary plant-label observations of this increment."""
from pathlib import Path
HERE = Path(__file__).resolve().parent

def read(name):
    cases = {}
    for line in (HERE / 'evidence' / name).read_text().splitlines():
        if line.startswith('case='):
            current = []
            cases[line[5:]] = current
        elif line.startswith(('load=', 'method=', 'continue=', 'delivery=', 'retained=')):
            current.append(line)
    return cases

native, before, after = map(read, ('native.raw', 'rust-before.raw', 'rust-after.raw'))
assert native.keys() == before.keys() == after.keys()
assert {name for name in native if native[name] != before[name]} == {
    'minimal', 'tabs', 'tab-space', 'space-tab', 'range-tab', 'repeated'
}
assert native == after
expected = {
    'minimal': [(73114, 'mint')],
    'single': [(73114, 'mint'), (73117, 'fern')],
    'tabs': [(73114, 'mint'), (73117, 'fern')],
    'spaces': [],
    'tab-space': [(73114, 'mint')],
    'space-tab': [(73117, 'fern')],
    'range': [(73117, 'fern')],
    'range-tab': [(73117, 'fern')],
    'repeated': [(73114, 'mint'), (73117, 'fern')],
}
for name, labels in expected.items():
    rows = ['load=accepted']
    for method in ('HEAD', 'PUT', 'HEAD'):
        rows += [f'method={method}']
        active = labels if method == 'HEAD' else []
        rows += [f'delivery={i}:{m}' for i, m in active]
        rows += ['continue=1']
        rows += [f'retained={i}:{m}' for i, m in active]
    assert native[name] == rows, name
assert native['invalid'] == ['load=rejected']
print('10 paired fixtures agree; six baseline tab rejections retained; explicit plant-label order and transaction isolation confirmed.')
