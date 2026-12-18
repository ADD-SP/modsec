#!/usr/bin/env python3
"""Replay the explicitly authorized immutable UNIT positions, offline."""
import argparse
import json
from pathlib import Path
import sys
import tempfile

import build_source_snapshot
import paired_operators as pair


def selected(snapshot):
    rows = [(meta, case) for meta, case, _ in pair.bind(snapshot)
            if (meta['source'], meta['original_ordinal_zero_based']) in pair.AUTHORIZED_POSITIONS]
    identities = {(meta['source'], meta['original_ordinal_zero_based']) for meta, _ in rows}
    if identities != pair.AUTHORIZED_POSITIONS or len(rows) != 12:
        raise ValueError('authorized_slice_incomplete_or_duplicate')
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-root', type=Path,
                        default=Path('/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests'))
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--rust', type=Path, required=True)
    parser.add_argument('--native', type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='modsec-unit-snapshot-') as temporary:
        snapshot = Path(temporary) / 'sources.json'
        snapshot.write_text(json.dumps(build_source_snapshot.build(args.source_root), sort_keys=True,
                                       separators=(',', ':')) + '\n')
        pairs = selected(snapshot)
    rows = [pair.execute(meta, case, [str(args.rust.resolve())], [str(args.native.resolve())])
            for meta, case in pairs]
    # Do not persist fixture bytes, transformed text, or raw bridge receipts.
    public_rows = []
    for row in rows:
        public_rows.append(dict(
            source=row['source'], ordinal=row['position'], source_sha256=row['source_sha256'],
            state=row['state'], reason=row['reason'], compatible=row['compatible'],
            sides={side: dict(initialized=(row[side] or {}).get('observation', {}).get('initialized'),
                              matched=(row[side] or {}).get('observation', {}).get('matched'),
                              boolean_assertion=(row[side] or {}).get('boolean_assertion'),
                              capture_assertion=(row[side] or {}).get('capture_assertion'))
                   for side in ('native', 'rust')}))
    (args.output / 'results.json').write_text(json.dumps(public_rows, indent=2, sort_keys=True) + '\n')
    failed = [row for row in rows if row['state'] != 'executed' or row['compatible'] is not True or
              any(row[side]['boolean_assertion'] != 'pass' for side in ('native', 'rust'))]
    print(json.dumps(dict(total=len(rows), executed=sum(r['state'] == 'executed' for r in rows),
                          compatible=sum(r['compatible'] is True for r in rows), failed=len(failed)), sort_keys=True))
    if failed:
        raise SystemExit('paired_slice_failed; sanitized per-occurrence outcomes saved')


if __name__ == '__main__':
    main()
