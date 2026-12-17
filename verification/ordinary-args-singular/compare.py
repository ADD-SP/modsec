"""Check the narrow paired garden observations without hiding known control gaps."""
from pathlib import Path

root = Path(__file__).parent

def read(name):
    records = {}
    target = uri = None
    for line in (root / name).read_text().splitlines():
        if line.startswith('TARGET '):
            target = line[7:]
        elif line.startswith('URI '):
            uri = line[4:]
            records[target, uri] = []
        elif line.startswith(('garden data=', 'readback data=')):
            records[target, uri].append(line.split(' reference=')[0])
        elif line.startswith(('outcome=', 'intervention=')):
            assert line in ('outcome=Continue', 'intervention=0'), line
    return records

native = read('native.out')
before = read('rust-before.out')
before.update(read('rust-before-extra.out'))
after = read('rust-after.out')
assert len(native) == len(before) == len(after) == 45
primary = keyed = identity = 0
for key, expected in native.items():
    target, uri = key
    if target == 'ARGS':
        assert after[key] == expected, (key, expected, after[key])
        primary += before[key] != expected
    elif target == 'ARGS:a':
        # Existing keyed effect ordering is unchanged, not claimed compatible.
        assert before[key] == after[key], key
        keyed += after[key] != expected
    else:
        # Existing bare ARGS_GET name-prefix discrepancy is not changed here.
        assert before[key] == after[key], key
        identity += after[key] != expected
assert primary == 7, primary
assert keyed == 2, keyed
assert identity == 13, identity
print(f'45 paired cases: 15 bare ARGS align; {primary} repaired examples; '
      f'{keyed} keyed effect and {identity} ARGS_GET identity control gaps unchanged')
