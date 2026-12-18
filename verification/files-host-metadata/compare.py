"""Compare public message traces only; retain API/phase returns in raw output."""
import re
from pathlib import Path

root = Path(__file__).parent

def traces(name):
    cases = {}
    case = 'single'
    transaction = None
    for line in root.joinpath(name).read_text().splitlines():
        if line.startswith('CASE '):
            case = line[5:]
        elif line.startswith('transaction '):
            transaction = int(line.split()[1])
            cases[case, transaction] = []
        else:
            match = re.search(r'\blog (\d+) (.*)', line)
            if match:
                assert transaction is not None
                cases[case, transaction].append((int(match[1]), match[2]))
    return cases

native, rust = traces('native.stdout'), traces('rust-after.stdout')
assert native.keys() == rust.keys()
known = {'filename-star.body', 'incomplete.body'}
for key in native:
    if key[0] in known and key[1] == 0:
        assert native[key] != rust[key], f'Expected preserved out-of-scope difference: {key}'
        print('KNOWN DIFFERENCE', *key)
    else:
        assert native[key] == rust[key], (key, native[key], rust[key])
        print('MATCH', *key)
assert traces('native-off.stdout') == traces('rust-off.stdout')
print('MATCH disabled inspection FILES lifecycle, both transactions')
native, rust = traces('native-off-status.stdout'), traces('rust-off-status.stdout')
for key in native:
    if key[1] == 0:
        assert native[key] == rust[key], key
        print('MATCH disabled inspection status', *key)
    else:
        # Existing non-processor default-status distinction; do not normalize it.
        assert native[key] == [(701, 'error=0;processor=0;file=')]
        assert rust[key] == [(701, 'error=0;processor=;file=')]
        print('KNOWN DIFFERENCE fresh GET processor-error default', *key)
