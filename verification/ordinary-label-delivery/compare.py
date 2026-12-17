"""Fixed benign label matrix; no general rule or log parser is claimed."""
import json
from pathlib import Path
import re
import sys

root = Path(sys.argv[1])
rows = []
for source in sorted(Path('verification/ordinary-label-delivery/inputs').glob('*.conf')):
    name = source.stem
    phase = int(name[1])
    delivered = any(flag in name for flag in ['nolog-auditlog', 'noauditlog-log']) or name.split('-')[1:] in [['log', 'bare'], ['log', 'fields']]
    legacy = not (name.startswith(f'p{phase}-nolog') or name.startswith(f'p{phase}-auditlog-nolog'))
    snapshots = {}
    records = {}
    for mode in ['structured', 'text', 'rust']:
        lines = (root / f'{name}-{mode}.raw').read_text().splitlines()
        assert 'LOAD 1' in lines, (name, mode)
        tx = None
        snapshots[mode] = []
        records[mode] = []
        for line in lines:
            if line.startswith('TX '):
                tx = int(line.split()[1])
            if line.startswith('PHASE '):
                m = re.fullmatch(r'PHASE ([12]) RESULT (\S+) CALLBACKS (\d+)(?: MESSAGES (\d+))? RETAINED (\d+)', line)
                assert m, line
                p, result, count, old, retained = m.groups()
                assert result == ('Continue' if mode == 'rust' else '1'), line
                matched = tx in [1, 2] and int(p) >= phase
                expected = int(matched and delivered)
                snapshots[mode].append((tx, int(p), int(count), int(retained)))
                assert int(retained) == expected, (name, mode, line)
                if mode == 'rust':
                    assert int(old) == int(matched and legacy), (name, line)
            if line.startswith(('CALLBACK ', 'RETAIN ')):
                # These inputs contain only the two fixed, ASCII literal fields.
                if mode == 'rust':
                    line = line.replace('Some(', '').replace(')', '').replace('None', '""')
                    if line.startswith('RETAIN '):
                        line = line.replace('RETAIN 753171 ', f'RETAIN 753171 {phase} ', 1)
                assert line in [f'{channel} 753171 {phase} ' + ('"ordinary basket" "papaya"' if name.endswith('fields') else '"" ""') for channel in ['CALLBACK', 'RETAIN']], (name, mode, line)
                records[mode].append((tx, line))
        assert len(snapshots[mode]) == 8, name
        for tx, p, count, retained in snapshots[mode]:
            assert count == retained, (name, mode, tx, p, count, retained)
        if mode == 'text':
            text = [line for line in lines if line.startswith('TEXT ')]
            assert len(text) == (2 if delivered else 0), (name, text)
            assert all('753171' in line for line in text)
            if name.endswith('fields'):
                assert all('ordinary basket' in line and 'papaya' in line for line in text)
    assert snapshots['structured'] == snapshots['text'] == snapshots['rust'], name
    assert records['structured'] == records['rust'], name
    rows.append({'case': name, 'transactions': 4, 'phase_snapshots': 8, 'agrees': True})
print(json.dumps(rows, indent=2))
