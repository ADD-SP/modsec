#!/usr/bin/env python3
"""Replay only the four ordinary T2844 adapter holds, never prior paired rows."""
import argparse
import base64
import json
from pathlib import Path

import paired_operators as pair

IDENTITIES = {('operators/geoLookup.json', 1),
              *(('operators/validateByteRange.json', i) for i in (1, 2, 3))}


def selected(root):
    residuals = json.loads((pair.ROOT / 'verification/unit-inventory/evidence/T2844/residuals.json').read_bytes())
    rows, sources = [], {}
    for row in residuals:
        if row['classification'] != 'public_adapter_capability_limitation':
            continue
        identity = row['source'], row['ordinal']
        if identity not in IDENTITIES:
            raise ValueError('unexpected_residual')
        raw = (root / row['source']).read_bytes()
        if pair.digest(raw) != row['source_sha256']:
            raise ValueError('source_digest_mismatch')
        original = json.loads(raw)[row['ordinal']]
        if original != row['source_case']:
            raise ValueError('source_case_mismatch')
        sources[row['source']] = dict(sha256=pair.digest(raw), bytes_base64=base64.b64encode(raw).decode())
        rows.append((dict(source=row['source'], original_ordinal_zero_based=row['ordinal'],
                          source_sha256=row['source_sha256']), original))
    if { (m['source'], m['original_ordinal_zero_based']) for m, _ in rows } != IDENTITIES or len(rows) != 4:
        raise ValueError('incomplete_or_duplicate_residuals')
    return rows, sources


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-root', type=Path, default=Path('/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests'))
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--rust', type=Path, required=True)
    parser.add_argument('--native', type=Path, required=True)
    args = parser.parse_args()
    cases, sources = selected(args.source_root)
    args.output.mkdir(parents=True, exist_ok=True)
    rows = [pair.execute(m, c, [str(args.rust.resolve())], [str(args.native.resolve())]) for m, c in cases]
    (args.output / 'sources.json').write_text(json.dumps(sources, indent=2) + '\n')
    (args.output / 'results.json').write_text(json.dumps(rows, indent=2) + '\n')
    (args.output / 'summary.json').write_text(json.dumps(pair.summary(rows), indent=2) + '\n')
    # Actual observations survive even when a comparison or assertion fails.
    if not all(r['compatible'] is True and all(r[s]['boolean_assertion'] == 'pass'
                                              for s in ('native', 'rust')) for r in rows):
        raise SystemExit('paired observations incomplete, incompatible, or original assertion failed')


if __name__ == '__main__':
    main()
