#!/usr/bin/env python3
"""Bounded author receipts using local synthetic inputs; never follows destinations."""
import argparse
import json
from pathlib import Path
import subprocess


def native_headers(raw):
    rows = [line.split('\t') for line in raw.splitlines() if line.startswith('stage\trequest_headers\t')]
    if len(rows) != 2 or any(len(row) != 7 for row in rows):
        raise ValueError('missing/malformed native stage observations')
    # A stage return is deliberately NOT used as an intervention predicate.
    return [(row[2], row[3], row[4], row[5], row[6]) for row in rows]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--native', type=Path, required=True)
    parser.add_argument('--rust', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(exist_ok=False)
    original = Path(__file__).parent / 'evidence/original.rules'
    cases = [('original', original.read_text(), '1', '403', '')]
    for actions, intervention, status, url in [
        ('pass,redirect:/local-safe,drop', '1', '403', ''),
        ('drop,redirect:/local-safe', '1', '302', '2f6c6f63616c2d73616665'),
        ('redirect:/local-safe,pass', '0', '200', ''),
        ('drop,pass', '0', '200', ''), ('pass,drop', '1', '403', ''),
    ]:
        cases.append((actions.replace('/', '_').replace(',', '_').replace(':', '_'),
                      f'SecRuleEngine On\nSecAction "id:289302,phase:1,{actions}"\n', intervention, status, url))
    for action, intervention, status, url in [
        ('deny,status:418', '1', '418', ''), ('drop,status:409', '1', '409', ''),
        ('redirect:/local-safe,status:307', '1', '307', '2f6c6f63616c2d73616665'),
        ('allow', '0', '200', ''), ('allow:phase', '0', '200', ''), ('allow:request', '0', '200', ''),
        ('pass', '0', '200', ''),
    ]:
        for late in (False, True):
            default = 'SecDefaultAction "phase:1,pass,nolog,setvar:TX.fruit=pear,setvar:TX.count=+1"\n'
            decl = f'SecAction "id:83100,phase:1,{action},setvar:TX.fruit=apple"\n'
            witness = 'SecAction "id:83101,phase:5,pass,log,msg:\'fruit=%{TX.fruit};count=%{TX.count}\'"\n'
            cases.append((f'default-{len(cases)}', 'SecRuleEngine On\n' + (decl + default if late else default + decl) + witness, intervention, status, url))
    results = []
    for index, (name, source, intervention, status, url) in enumerate(cases):
        path = args.output / f'{index:02}.rules'
        path.write_text(source)
        row = {'name': name, 'input': path.name}
        for label, binary in [('native', args.native), ('rust', args.rust)]:
            cmd = [str(binary.resolve()), str(path.resolve())]
            run = subprocess.run(cmd, capture_output=True, text=True, check=True)
            row[label] = {'command': cmd, 'exit': run.returncode, 'stdout': run.stdout, 'stderr': run.stderr}
        raw = row['native']['stdout']
        assert 'ModSecurity v3.0.17' in raw and 'load\t1' in raw
        assert native_headers(raw) == [('1', intervention, status, intervention, url)] * 2, row
        rust = row['rust']['stdout']
        assert 'load\t1' in rust and rust.count('stage\trequest_headers\t') == 2
        expected = 'Continue' if intervention == '0' else (f'Redirect {{ status: {status},' if url else f'Deny {{ status: {status},')
        assert rust.count('stage\trequest_headers\t' + expected) == 2, row
        if name.startswith('default-'):
            assert raw.count('message\t83101\tfruit=pear;count=1') == 2, row
            assert rust.count('fruit=pear;count=1') == 2, row
        results.append(row)
    (args.output / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
    print(f'{len(results)} cases, two fresh transactions each; bounded predicates passed')


if __name__ == '__main__':
    main()
