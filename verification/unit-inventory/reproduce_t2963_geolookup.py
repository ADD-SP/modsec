#!/usr/bin/env python3
"""Reproduce one previously held, benign GeoLookup UNIT component pair only."""
import argparse
import hashlib
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
REFERENCE = Path('/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests/operators/geoLookup.json')
EXPECTED_SOURCE_SHA256 = '1fdb9290df7145d8e7698311bcbbb3cbb2d45a23de9d07873ff7ec8b33633007'
SOURCE = 'operators/geoLookup.json'
ORDINAL = 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--native', required=True, type=Path)
    parser.add_argument('--rust', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    raw = REFERENCE.read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != EXPECTED_SOURCE_SHA256:
        raise SystemExit('reference fixture SHA-256 does not match pinned local source')
    cases = json.loads(raw)
    case = cases[ORDINAL]
    if case != {'type': 'op', 'ret': 0, 'resource': 'geoip', 'name': 'geoLookup',
                'param': 'TestCase', 'input': ''}:
        raise SystemExit('pinned fixture occurrence differs from expected original case')
    sys.path.insert(0, str(ROOT / 'verification/unit-replay'))
    import paired_operators
    meta = {'source': SOURCE, 'original_ordinal_zero_based': ORDINAL,
            'source_sha256': digest}
    result = paired_operators.execute(meta, case, [str(args.rust.resolve())],
                                      [str(args.native.resolve())])
    if (result['state'] != 'executed' or result['compatible'] is not True
            or any(result[side]['boolean_assertion'] != 'pass'
                   for side in ('native', 'rust'))):
        raise SystemExit('paired observation did not meet the expected KAT')
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True) + '\n')
    print(json.dumps({'source': SOURCE, 'ordinal': ORDINAL,
                      'source_sha256': digest, 'compatible': result['compatible'],
                      'native': result['native']['observation'],
                      'rust': result['rust']['observation']}, sort_keys=True))


if __name__ == '__main__':
    main()
