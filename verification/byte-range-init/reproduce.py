#!/usr/bin/env python3
"""Focused, offline constructor/admission receipts; never evaluate rejected Rust state."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'verification/unit-replay'))
from transformation_execution import json2bin


def invoke(binary, parameter, inp):
    proc = subprocess.run([str(binary), parameter, inp.decode('utf-8')],
                          capture_output=True, check=True, text=True, cwd=ROOT)
    return dict(actual=json.loads(proc.stdout), stdout=proc.stdout, stderr=proc.stderr)


def main():
    if len(sys.argv) != 4:
        raise SystemExit('usage: reproduce.py NATIVE RUST OUTPUT')
    native, rust, output = map(Path, sys.argv[1:])
    source = Path('/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests/operators/validateByteRange.json')
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    manifest = json.loads((ROOT / 'verification/unit-inventory/sources.json').read_bytes())
    assert digest == next(row['sha256'] for row in manifest if row['path'] == 'operators/validateByteRange.json')
    cases = json.loads(source.read_bytes())
    rows = []
    for ordinal in (1, 2, 3):
        case = cases[ordinal]
        inp = json2bin(case['input'])
        n, r = [invoke(binary, case['param'], inp) for binary in (native, rust)]
        assert n['actual'] == dict(initialized=False, component_match=bool(case['ret']), accepted=False, intervened=None)
        assert r['actual'] == dict(initialized=False, component_match=None, accepted=False, intervened=None)
        rows.append(dict(ordinal_zero_based=ordinal, original=case, effective_input_hex=inp.hex(),
                         native=n, rust=r, native_original_assertion='pass',
                         rust_original_assertion='not_evaluated_after_rejection',
                         admission_compatible=True, unit_boolean_compatibility=None))
    controls = []
    for parameter, inp, expected in [('65-90', 'A', False), ('65-90', 'Z', False),
                                     ('65-90', 'a', True), ('0-255', 'TestCase', False),
                                     ('65-90', '', False), ('255', 'A', True)]:
        n, r = [invoke(binary, parameter, inp.encode()) for binary in (native, rust)]
        assert n['actual'] == r['actual'] == dict(initialized=True, component_match=expected, accepted=True, intervened=expected)
        controls.append(dict(parameter=parameter, input=inp, native=n, rust=r))
    for parameter in ('256', '90-65', '65,xxx,66'):
        n, r = [invoke(binary, parameter, b'B') for binary in (native, rust)]
        assert not n['actual']['initialized'] and not n['actual']['accepted']
        assert r['actual'] == dict(initialized=False, component_match=None, accepted=False, intervened=None)
        controls.append(dict(parameter=parameter, input='B', native=n, rust=r))
    faults = []
    for binary in (native, rust):
        for args in ([], ['65"', 'A']):
            proc = subprocess.run([str(binary), *args], capture_output=True, text=True)
            assert proc.returncode != 0 and not proc.stdout
            faults.append(dict(binary=binary.name, args=args, returncode=proc.returncode, stderr=proc.stderr))
    result = dict(sha=subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
                  source=str(source), source_sha256=digest, originals=rows, controls=controls, faults=faults)
    output.write_text(json.dumps(result, indent=2) + '\n')


if __name__ == '__main__':
    main()
