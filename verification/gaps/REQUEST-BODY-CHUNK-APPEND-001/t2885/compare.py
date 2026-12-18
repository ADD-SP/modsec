"""Compare actual screened public-API transcripts; no engine expectations injected."""
import pathlib
import re
import sys


def row():
    return dict(append_returns=[], append_lengths=[], append_interventions=[], phase_returns={}, phase2_body=None, inbound=None, processor_error=None, control=False)


def native(text):
    rows = {}
    for line in text.splitlines():
        case = re.search(r'case=(\S+)', line)
        if not case:
            continue
        d = rows.setdefault(case[1], row())
        if line.startswith('CALL'):
            stage = re.search(r'stage=(\S+)', line)[1]
            value = int(re.search(r'result=(\d+)', line)[1])
            if stage.startswith('append-'):
                d['append_returns'].append(value)
            elif stage in ('phase1', 'phase2', 'logging'):
                assert stage not in d['phase_returns'], 'duplicate phase'
                d['phase_returns'][stage] = value
        if line.startswith('STATE') and 'stage=append-' in line:
            d['append_lengths'].append(int(re.search(r'body_length=(\d+)', line)[1]))
            d['append_interventions'].append([int(re.search(r'intervention=(\d+)', line)[1]), int(re.search(r'status=(\d+)', line)[1])])
        if line.startswith('LOG') and 'stage=phase2' in line:
            m = re.search(r'phase2 body=<([^>]*)> inbound=<(\d+)> processor_error=<(\d+)>', line)
            if m:
                assert d['phase2_body'] is None, 'duplicate body message'
                d['phase2_body'], d['inbound'], d['processor_error'] = m.groups()
            if 'fruit control matched banana' in line:
                d['control'] = True
    return rows


def rust(text):
    rows = {}
    bodies = set()
    for line in text.splitlines():
        parts = line.split('\t')
        kind, name = parts[:2]
        d = rows.setdefault(name, row())
        if kind == 'APPEND':
            d['append_returns'].append(int(parts[2]))
            d['append_lengths'].append(int(parts[3]))
            d['append_interventions'].append(list(map(int, parts[4:6])))
        elif kind == 'PHASE':
            assert parts[2] not in d['phase_returns'], 'duplicate phase'
            d['phase_returns'][parts[2]] = int(parts[3])
        elif kind == 'LOG':
            if parts[2] == '41702':
                m = re.fullmatch(r'phase2 body=<([^>]*)> inbound=<(\d+)> processor_error=<(\d+)>', parts[3])
                assert m and d['phase2_body'] is None, 'missing or duplicate body message'
                d['phase2_body'], d['inbound'], d['processor_error'] = m.groups()
            elif parts[2] == '41703':
                d['control'] = True
        elif kind == 'BODY':
            assert name not in bodies, 'duplicate host readback'
            bodies.add(name)
            assert parts[2] == d['phase2_body'], 'host readback differs from phase readback'
        else:
            raise AssertionError(f'unknown row {kind}')
    assert bodies == set(rows), 'missing host readback'
    return rows


def compare(n, r):
    left, right = native(n), rust(r)
    assert len(left) == len(right) == 11, 'incomplete fixture set'
    for records in (left, right):
        for d in records.values():
            assert d['phase_returns'] == dict(phase1=1, phase2=1, logging=1), 'missing or failed phase'
            assert d['phase2_body'] is not None, 'missing body result'
    assert left == right, f'paired observations differ: native={left!r} rust={right!r}'


if __name__ == '__main__':
    folder = pathlib.Path(sys.argv[1])
    for mode in ('reject', 'partial'):
        compare((folder / f'{mode}.native.raw.txt').read_text(), (folder / f'{mode}.rust.raw.txt').read_text())
    print('PASS: 22 actual paired fixture/config executions; append returns/lengths/interventions, phase returns, body readback, flags, control match.')
