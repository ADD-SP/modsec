#!/usr/bin/env python3
"""Join independently collected official/candidate observations to source cases."""
import argparse
import json
from pathlib import Path


def index(path):
    result = {}
    for line in path.read_text(encoding='utf-8').splitlines():
        row = json.loads(line)
        key = (row['fixture'], row['index'])
        if key in result:
            raise ValueError(f'duplicate observation key: {key}')
        result[key] = row
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('metadata', type=Path)
    parser.add_argument('reference', type=Path)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    reference, candidate = index(args.reference), index(args.candidate)
    output = []
    for source in args.metadata.read_text(encoding='utf-8').splitlines():
        case = json.loads(source)
        key = (case['fixture'], case['index'])
        ref, cand = reference.get(key), candidate.get(key)
        expected = case['expectation']
        # Native unit results expose ret/output; regressions expose assertion
        # maps collected by their runner. Never infer pass from engine agreement.
        if ref is None or cand is None:
            status, detail = 'unassessable', 'one or both implementation observations missing'
        elif 'native_invocation' in case:
            invocation = case['native_invocation']
            checks = []
            if invocation['expected_ret'] is not None:
                checks.append(ref.get('ret') == invocation['expected_ret'])
                checks.append(cand.get('ret') == invocation['expected_ret'])
            if invocation['expected_output_hex'] is not None:
                checks.append(ref.get('output_hex') == invocation['expected_output_hex'])
                checks.append(cand.get('output_hex') == invocation['expected_output_hex'])
            status = 'passed' if checks and all(checks) else ('failed' if checks else 'unassessable')
            detail = 'original unit ret/output assertions applied to each result'
        else:
            assertions = case.get('assertion', {})
            if assertions.get('status', '').startswith('unassessable:'):
                status, detail = 'unassessable', assertions['status']
            elif not isinstance(expected, list):
                status, detail = 'unassessable', 'original assertion schema is not externally mapped'
            else:
                # A regression runner must report named original assertions;
                # absent assertion keys are unassessable, never implicit passes.
                checks = [ref.get('assertions', {}).get(k) == v and
                          cand.get('assertions', {}).get(k) == v for k, v in expected]
                status = 'passed' if checks and all(checks) else ('failed' if checks else 'unassessable')
                detail = 'original named regression assertions applied to both observations'
        output.append({'fixture': key[0], 'index': key[1], 'id': case['id'],
                       'expectation': expected, 'reference': ref, 'candidate': cand,
                       'assertion': {'status': status, 'detail': detail}})
    args.out.write_text(''.join(json.dumps(row, ensure_ascii=False) + '\n' for row in output),
                        encoding='utf-8')


if __name__ == '__main__':
    main()
