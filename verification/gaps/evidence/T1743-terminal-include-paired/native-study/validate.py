#!/usr/bin/env python3
"""Known-answer checks on public results, not engine internals."""
from pathlib import Path
import sys, collections
rows = [line.split('\t') for line in Path(sys.argv[1]).read_text().splitlines()]
by_name = collections.defaultdict(list)
for row in rows:
    if row[0] != 'VERSION': by_name[row[1]].append(row)
end = {'eof': b'', 'lf': b'\n', 'crlf': b'\r\n'}
def expected_label(name):
    if name.startswith('complete-'): return b'bilberry-7!'
    parts = name.split('-')
    suffix = b''.join(end[p] for p in parts if p in end)
    return b'bilberry-7!"' + suffix
assert len(by_name) == 77, len(by_name)
accepted = rejected = 0
with Path(sys.argv[1]).with_name('labels.tsv').open('w') as labels:
    labels.write('case\tlabel_hex\tlabel_python_bytes\n')
    for name, group in by_name.items():
        load = [r for r in group if r[0] == 'LOAD']
        assert len(load) == 1
        if name.startswith('unknown-'):
            rejected += 1
            assert int(load[0][3]) == -1
            error = bytes.fromhex(load[0][4])
            assert b'Line: 2.' in error and b'Expecting an action' in error and b'fruitAction' in error
            if name.startswith('unknown-fruit-include-'): assert b'/unknown-fruit-action.conf.' in error
            assert len(group) == 1
            continue
        accepted += 1
        assert int(load[0][3]) > 0
        label = expected_label(name)
        labels.write(f'{name}\t{label.hex()}\t{label!r}\n')
        rich = name.startswith(('rich-', 'complete-'))
        for tx in ['0', '1', '2']:
            meta = [r for r in group if r[0] == 'META' and r[2] == tx and r[4] in ['91305', '91405']]
            assert len(meta) == 1 and bytes.fromhex(meta[0][5]) == label, (name, tx, meta, label)
            if rich:
                if '-direct-' in name:
                    source_name = name.removesuffix('-memory') + '.conf'; source_line = '6'
                else:
                    source_name = '-'.join(name.split('-')[:3]) + '.conf'; source_line = '1'
            else:
                parts = name.split('-')
                if name.startswith('nested-'): source_name = 'minimal-child-' + parts[2] + '.conf'
                else: source_name = '-'.join(parts[:3]) + '.conf'
                source_line = '2'
            assert Path(bytes.fromhex(meta[0][6]).decode()).name == source_name, (name, meta)
            assert meta[0][7] == source_line, (name, meta)
            stage = [r for r in group if r[0] == 'STAGE' and r[2] == tx]
            assert [r[3] for r in stage] == ['connection', 'uri', 'headers', 'body']
            assert all(r[4] == '1' for r in stage)
            host = [r for r in group if r[0] == 'HOST' and r[2] == tx]
            retained = [r for r in group if r[0] == 'RETAINED' and r[2] == tx and r[3] == 'body']
            if rich:
                if tx == '1':
                    ids = ['91402','91403','91404']
                    messages = [b'fig',b'grape',b'pear']
                    data = [b'-fig']*3
                else:
                    ids = ['91401','91402','91403','91405','91404']
                    messages = [b'apricot',b'fig',b'grape',label,b'pear']
                    data = [b'apricot',b'apricot-fig',b'apricot-fig',b'apricot-fig-pluot',b'apricot-fig-pluot']
            else:
                ids = [] if tx == '1' else ['91305']
                messages = [] if tx == '1' else [label]
                data = [] if tx == '1' else [b'']
            actual_host = [(r[4], bytes.fromhex(r[5]), bytes.fromhex(r[6])) for r in host]
            actual_retained = [(r[5], bytes.fromhex(r[6]), bytes.fromhex(r[7])) for r in retained]
            expected = list(zip(ids, messages, data))
            assert actual_host == expected, (name, tx, actual_host, expected)
            assert actual_retained == expected, (name, tx, actual_retained, expected)
            for retained_row in retained:
                if retained_row[5] in ['91305','91405']:
                    assert retained_row[8:] == meta[0][6:], (name, retained_row, meta)
        # Fresh PUT must have exactly equal semantic outputs to initial PUT.
        for kind in ['HOST','RETAINED','META']:
            a = [r[3:] for r in group if r[0] == kind and r[2] == '0']
            b = [r[3:] for r in group if r[0] == kind and r[2] == '2']
            assert a == b, (name, kind)
print(f'PASS: {accepted} accepted groups, {rejected} known action-error groups; {accepted*3} fresh transactions')
print('PASS: all effective msg getters, ordered host callbacks, retained messages/data, staged returns and PUT/GET/PUT known answers')
print('PASS: exact EOF/LF/CRLF concatenation across 27 nested and 9 minimal root groups; complete quote controls unchanged')
print('PASS: terminal declaration source file/start-line, retained provenance; included unknown-action diagnostics name physical child line 2')
