#!/usr/bin/env python3
"""Execute and account for authenticated ordinary UNIT public-component pairs."""
import argparse
import base64
from collections import Counter
import json
from pathlib import Path
import subprocess

import build_source_snapshot
import paired_operators as operators
import transformation_execution as transforms

ROOT = operators.ROOT


def identity(category, source, ordinal):
    """Use identity values, never dictionary iteration keys (see #1398)."""
    if category not in ('operators', 'transformations') or not source.startswith(category + '/'):
        raise ValueError('invalid_category_or_source')
    if type(ordinal) is not int or ordinal < 0:
        raise ValueError('invalid_ordinal')
    return category, source, ordinal


def account(declarations, records):
    """Join exact occurrences, retaining omissions and both measured assertions.

    Declarations and records are independently authenticated before this join.
    This intentionally requires no native unit executable membership receipt:
    these are adapted public observations, not native harness registrations.
    """
    declared = {}
    for row in declarations:
        key = identity(row['category'], row['source'], row['ordinal'])
        if key in declared:
            raise ValueError('duplicate_declaration')
        declared[key] = row
    indexed = {}
    for category, record in records:
        key = identity(category, record['source'], record['position'] if category == 'operators' else record['source_position'])
        if key in indexed or key not in declared:
            raise ValueError('duplicate_or_orphan_observation')
        expected = declared[key]
        case = record['case'] if category == 'operators' else record['source_case']
        if case != expected['case'] or record['source_sha256'] != expected['source_sha256']:
            raise ValueError('source_binding_mismatch')
        # Reparse raw child output through the original executor. An altered
        # summary/assertion/observation can never manufacture execution credit.
        def retained_call(argv, request):
            side = argv[0]
            receipt = record.get(side)
            if not receipt or base64.b64decode(receipt['request_base64'], validate=True) != request:
                raise ValueError('missing_or_changed_process_request')
            return {k: receipt[k] for k in ('returncode', 'stdout_base64', 'stderr_base64', 'error') if k in receipt}
        if category == 'operators':
            meta = dict(source=key[1], original_ordinal_zero_based=key[2], source_sha256=expected['source_sha256'])
            verified = operators.execute(meta, case, ['rust'], ['native'], call=retained_call)
        else:
            verified = transforms.execute(dict(source=key[1], ordinal=key[2], case=case),
                                          expected['raw_source'], ['rust'], ['native'], call=retained_call)
        if verified != record:
            raise ValueError('record_differs_from_reparsed_observation')
        indexed[key] = record
    rows = []
    for key, declaration in declared.items():
        record = indexed.get(key)
        category = key[0]
        paired = record is not None and record['compatible'] is not None
        assertions = {}
        for side in ('native', 'rust'):
            value = (record or {}).get(side)
            assertions[side] = ({kind: value[kind] for kind in ('boolean_assertion', 'capture_assertion')}
                                if value and category == 'operators' else
                                {'output_assertion': value['output_assertion']} if value else None)
        rows.append(dict(identity=dict(zip(('category', 'path', 'ordinal'), key)),
                         source_sha256=declaration['source_sha256'], original=declaration['case'],
                         state='paired' if paired else 'omitted',
                         omission=None if paired else record['reason'] if record else 'missing_producer_record',
                         compatible=record['compatible'] if record else None,
                         assertions=assertions,
                         internal_assertions=(record.get('re_groups') if category == 'operators' else
                                              record.get('ret_assertion')) if record else None,
                         producer_record=record))
    return rows


def summarize(rows):
    return dict(indexed_occurrences=len(rows),
                categories=dict(Counter(r['identity']['category'] for r in rows)),
                states=dict(Counter(r['state'] for r in rows)),
                compatible=sum(r['compatible'] is True for r in rows),
                incompatible=sum(r['compatible'] is False for r in rows),
                omissions=dict(Counter(r['omission'] for r in rows if r['omission'])),
                assertions={side: dict(Counter(f'{kind}:{value}' for r in rows
                                               for kind, value in (r['assertions'][side] or {}).items()))
                            for side in ('native', 'rust')},
                unexpected_official=[r['identity'] for r in rows if 'fail' in (r['assertions']['native'] or {}).values()],
                internal_metadata=dict(Counter(r['internal_assertions'] for r in rows if r['internal_assertions'])),
                full_UNIT_completed=all(r['state'] == 'paired' for r in rows),
                scope='Adapted ordinary public component observations only, not full section 5.3 engine compatibility')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--rust', type=Path, required=True)
    parser.add_argument('--native-operators', type=Path, required=True)
    parser.add_argument('--native-transforms', type=Path, required=True)
    parser.add_argument('--source-root', type=Path, default=transforms.SOURCE / 'test/test-cases/secrules-language-tests')
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    op_snapshot = build_source_snapshot.build(args.source_root)
    tf_snapshot = transforms.build_snapshot(args.source_root)
    declarations, records = [], []
    rust, native_op, native_tf = ([str(path.resolve())] for path in (args.rust, args.native_operators, args.native_transforms))
    for meta, case, _ in operators.bind(_save(args.output / 'operator-sources.json', op_snapshot)):
        source = meta['source']
        raw = (args.source_root / source).read_bytes()
        declarations.append(dict(category='operators', source=source, ordinal=meta['original_ordinal_zero_based'],
                                 source_sha256=meta['source_sha256'], case=case, raw_source=raw))
        records.append(('operators', operators.execute(meta, case, rust, native_op)))
    _save(args.output / 'transformation-sources.json', tf_snapshot)
    for row, raw in transforms.bind_snapshot(tf_snapshot):
        declarations.append(dict(category='transformations', source=row['source'], ordinal=row['ordinal'],
                                 source_sha256=transforms.digest(raw), case=row['case'], raw_source=raw))
        records.append(('transformations', transforms.execute(row, raw, rust, native_tf)))
    # Preserve actual receipts before accounting, including failures/counterexamples.
    _save(args.output / 'producer-records.json', records)
    rows = account(declarations, records)
    path = args.output / 'occurrences.jsonl'
    path.write_text(''.join(json.dumps(row, sort_keys=True) + '\n' for row in rows))
    summary = summarize(rows)
    summary.update(revision=subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
                   observations_sha256=transforms.digest(path.read_bytes()))
    _save(args.output / 'summary.json', summary)
    print(json.dumps(summary, indent=2))


def _save(path, value):
    path.write_text(json.dumps(value, sort_keys=True) + '\n')
    return path


if __name__ == '__main__':
    main()
