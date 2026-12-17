#!/usr/bin/env python3
"""Compare native retained messages, callbacks, admission and phase continuation."""
import pathlib
import re

root = pathlib.Path(__file__).parent
rust = (root / 'after.out').read_text()
blocks = {pathlib.Path(block.splitlines()[0]).stem: block for block in rust.split('file=')[1:]}

def records(text):
    result = []
    for line in text.splitlines():
        if re.match(r'(callback )?id=', line) or line.startswith('tag='):
            line = re.sub(r'Some\((".*?")\)', r'\1', line)
            line = line.replace('None', '""')
            result.append(line)
    return result

for path in sorted(root.glob('*.native.out')):
    label = path.name.removesuffix('.native.out')
    native = path.read_text()
    block = blocks[label]
    accepted = 'load=-1' not in native
    if label == 'other-family':
        assert accepted and 'load=rejected' in block
        print(f'{label}: known separate mixed-family admission residual (not corrected)')
        continue
    assert accepted == ('load=accepted' in block), label
    assert records(native) == records(block), (label, records(native), records(block))
    if accepted:
        assert native.count('headers=1 intervention=0 status=0 disruptive=0') == 3, label
        assert block.count('headers=Continue') == 3, label
        native_counts = re.findall(r'messages=(\d+)', native)
        assert native_counts == re.findall(r'retained=(\d+)', block), label
    print(f'{label}: admission, ordered callbacks/retained records, continuation agree')
