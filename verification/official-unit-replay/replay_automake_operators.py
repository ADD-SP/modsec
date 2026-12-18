#!/usr/bin/env python3
"""Replay the four unchanged Automake UNIT operator inputs without harness injection."""
import argparse
import hashlib
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'verification/unit-replay'))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import automake_registration as registration
import paired_operators as paired
from transformation_execution import json2bin


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-root', type=Path, default=Path('/opt/modsecurity-3.0.17'))
    parser.add_argument('--native', type=Path, required=True)
    parser.add_argument('--rust', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    bound = registration.bind(registration.snapshot(args.source_root))
    rows = []
    for meta, case in bound:
        if case.get('libinjection_override') is not None:
            # Deliberately do not emulate this C++ harness-only injection.
            pass
        # Reuse the paired adapter's existing exact-position authorization for
        # these unchanged UNIT bytes; retain the true Automake identity below.
        admitted = dict(meta, source=f"operators/{case['name']}.json",
                        original_ordinal_zero_based=0)
        row = paired.execute(admitted, case, [str(args.rust.resolve())],
                             [str(args.native.resolve())])
        row.update(source=meta['source'],
                   position=meta['original_ordinal_zero_based'],
                   source_sha256=meta['source_sha256'])
        row['source_expected'] = dict(ret=case.get('ret'),
                                      capture=bool(case.get('capture')),
                                      output_hex=json2bin(case.get('output', '')).hex())
        rows.append(row)
    report = dict(format='t3158-operator-no-override-replay-v1',
                  source_root=str(args.source_root.resolve()),
                  source_archive_sha256='f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50',
                  fixture='test/test-cases/unit/operator-libinjection-error.json',
                  fixture_sha256=registration.PIN, fixture_count=len(bound),
                  adapter='verification/unit-replay/paired_operators.py',
                  native=dict(path=str(args.native.resolve()), sha256=sha(args.native)),
                  rust=dict(path=str(args.rust.resolve()), sha256=sha(args.rust)),
                  override_policy='not supplied; override rows are not faithful original UNIT executions',
                  rows=rows)
    encoded = (json.dumps(report, sort_keys=True, indent=2) + '\n').encode()
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_bytes(encoded)
    print(json.dumps(dict(rows=len(rows), output=str(args.output.resolve()),
                          output_sha256=hashlib.sha256(encoded).hexdigest())))


if __name__ == '__main__':
    main()
