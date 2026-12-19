"""Check message projections against literal fixture expectations, not just equality."""
from pathlib import Path
p = Path(__file__).resolve().parent
names = ['garden', 'quoted', 'parameters', 'empty', 'single', 'fresh', 'garden']
def parse(kind):
    cases = []
    for line in (p / f'{kind}.out').read_text().splitlines():
        if line.startswith('CASE '):
            cases.append((line, []))
        elif line.startswith('MESSAGE '):
            cases[-1][1].append(line)
        elif line.startswith('HOST '):
            if kind == 'native':
                assert 'rc=1 intervention=0 status=200' in line, line
            else:
                assert 'Ok(Continue)' in line, line
    assert len(cases) == len(names)
    return cases

def expected(case, kind):
    result = []
    counts = {'garden': (4, 2, 1, 1), 'quoted': (4, 2, 1, 1), 'parameters': (4, 2, 1, 1), 'empty': (1, 0, 1, 0), 'single': (1, 0, 0, 1), 'fresh': (0, 0, 0, 0)}
    for phase in (1, 2, 3, 5):  # Response-body access is off on both sides.
        n, rose, mint, sage = counts[case] if phase != 1 and not (case == 'parameters' and kind == 'native') else (0, 0, 0, 0)
        base = 253700 + (phase - 1) * 28
        def add(offset, label, data=None):
            result.append(f'MESSAGE {base + offset} p{phase}-{label} {label if data is None else data}')
        add(1, 'snapshot', 'value=pink' if rose else 'value=')
        for offset, label, present in [(2, 'rose-red', rose), (3, 'rose-pink', rose), (4, 'mint-empty', mint), (5, 'sage-green', sage), (6, 'rose-name', rose), (7, 'mint-name', mint), (8, 'sage-name', sage)]:
            if present:
                add(offset, label)
        for offset, label, count in [(9, 'names', n), (14, 'rose-count', rose), (19, 'mint-count', mint), (24, 'sage-count', sage)]:
            add(offset + count, f'{label}-{count}')
    return result

native, rust = parse('native'), parse('rust')
for kind, cases in [('native', native), ('rust', rust)]:
    for name, (header, messages) in zip(names, cases):
        assert header.startswith(f'CASE {name} bytes=')
        assert messages == expected(name, kind), (kind, name, messages)
    (p / f'{kind}.normalized').write_text('\n'.join(line for header, messages in cases for line in [header, *messages]) + '\n')
for name, nc, rc in zip(names, native, rust):
    assert (nc == rc) == (name != 'parameters'), name
print('PASS: six ordinary/control transactions agree; one parameter-extension case differs as recorded.')
print('PASS: exact expected ordered message IDs, phase labels, literal matches, counts, scalar values and host outcomes checked.')
