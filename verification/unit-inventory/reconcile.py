#!/usr/bin/env python3
"""Offline, fail-closed UNIT occurrence accounting; never runs a fixture."""
import argparse
import base64
import copy
from collections import Counter
import hashlib
import json
from pathlib import Path
import sys
import re
import subprocess

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'verification/unit-replay'))
import paired_operators as operators
import transformation_execution as transformations

BASE = 'f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284'
RAW_KEYS = ('returncode', 'stdout_base64', 'stderr_base64', 'error')


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def read_rows(path):
    return [json.loads(line) for line in path.read_text().splitlines() if line]


def indexed(rows, category):
    """Reject ambiguity rather than picking the last duplicated observation."""
    result = {}
    for row in rows:
        key = (row['source'], row['position' if category == 'operators' else 'source_position'])
        if not key[0].startswith(category + '/') or type(key[1]) is not int or key in result:
            raise ValueError('duplicate or invalid result identity')
        result[key] = row
    return result


def authenticate(meta, case, raw, row, category):
    """Replay only adapter parsing over captured process bytes, not executables.

    Reconstruct requests/expectations from authenticated originals; check exact
    request bytes and rederive actuals/assertions. A claimed boolean or output
    field cannot override measured stdout, nor can an expectation become output.
    """
    def captured(argv, request):
        side = argv[0]
        process = row.get(side)
        if not isinstance(process, dict):
            raise ValueError('missing captured process')
        if base64.b64decode(process['request_base64'], validate=True) != request:
            raise ValueError('captured request differs from original')
        return {key: process[key] for key in RAW_KEYS if key in process}

    if category == 'operators':
        replayed = operators.execute(meta, case, ['rust'], ['native'], call=captured)
    else:
        replayed = transformations.execute(meta, raw, ['rust'], ['native'], call=captured)
    if replayed != row:
        raise ValueError('derived result differs from captured evidence')
    return replayed


def classification(row, category):
    if row is None:
        return 'missing_execution_evidence'
    reason = row.get('reason') or ''
    if 'indeterminate_upstream_sscanf' in reason:
        return 'reference_harness_indeterminate_conversion'
    if reason in ('held_security_language_not_authorized', 'held_outside_bounded_ordinary_policy'):
        return 'explicit_scope_exclusion_not_executed'
    if reason in ('rust_public_constructor_rejected_no_post_error_component',
                  'rust_public_engine_rejected_original_geo_operand'):
        return 'public_adapter_capability_limitation'
    if reason:
        return 'unresolved_adapter_or_environment'
    if row['compatible'] is False:
        return 'observable_component_difference'
    if category == 'transformations' and all(row[side]['output_assertion'] == 'fail' for side in ('native', 'rust')):
        return 'shared_reference_expectation_deviation'
    if row['compatible'] is True:
        return 'paired_component_agreement'
    return 'unavailable_comparison'


def reconcile(operator_bound, transform_bound, operator_rows, transform_rows):
    ledger = []
    for category, bound, observed in (
            ('operators', operator_bound, indexed(operator_rows, 'operators')),
            ('transformations', transform_bound, indexed(transform_rows, 'transformations'))):
        for meta, case, raw in bound:
            position = meta.get('original_ordinal_zero_based', meta.get('ordinal'))
            key = (meta['source'], position)
            row = observed.pop(key, None)
            if row is not None:
                authenticate(meta, case, raw, row, category)
            ledger.append({
                'category': category, 'source': key[0], 'ordinal': key[1],
                'source_sha256': meta.get('source_sha256') or transformations.digest(raw),
                'source_case': copy.deepcopy(case),
                # Static source eligibility is not a receipt from the original
                # executable. Never collapse declaration/registration/execution.
                'registration': 'unknown_no_original_harness_receipt',
                'declaration': 'authenticated_original_occurrence',
                'classification': classification(row, category),
                'internal_assertions': ({'re_groups': 'not_read_by_upstream_harness'} if 're_groups' in case else {})
                if category == 'operators' else {'ret': 'not_asserted_by_upstream_harness'},
                'execution_evidence': copy.deepcopy(row),
            })
        if observed:
            raise ValueError('orphan producer occurrence')
    summary = {
        'fixed_engine_revision': BASE,
        'declared': dict(Counter(row['category'] for row in ledger)),
        'total': len(ledger),
        'registration': dict(Counter(row['registration'] for row in ledger)),
        'classifications': dict(Counter(row['classification'] for row in ledger)),
        'historical_headline': 4329,
        'historical_delta': len(ledger) - 4329,
        'historical_reconciliation': 'unproven_headline_not_a_registration_denominator',
        'complete_original_suite_execution': False,
        'scope': 'component observations only; no full stage/log/state compatibility claim',
    }
    summary['outcomes'] = {}
    for category in ('operators', 'transformations'):
        entries = [item['execution_evidence'] for item in ledger if item['category'] == category]
        assertion = 'boolean_assertion' if category == 'operators' else 'output_assertion'
        actual = 'observation' if category == 'operators' else 'actual_output_hex'
        summary['outcomes'][category] = {
            side: {'actual_observed': sum(row is not None and row.get(side) is not None
                                          and row[side].get(actual) is not None for row in entries),
                   'original_assertions': dict(Counter(
                       row[side][assertion] if row is not None and row.get(side) is not None else 'held'
                       for row in entries))}
            for side in ('native', 'rust')}
    return ledger, summary


# A later verification-only commit may reproduce the same fixed engine. Bind
# both the producing checkout and the current adapter implementations to BASE.
FIXED_PATHS = ('Cargo.toml', 'Cargo.lock', 'crates', 'native',
               'verification/unit-replay',
               'verification/unit-inventory/reference_runner.cpp',
               'verification/unit-inventory/run_reference.py',
               'verification/unit-inventory/sources.json',
               'verification/unit-inventory/cases.jsonl')


def producing_revision(directory):
    log = (directory / 'commands.log').read_text()
    match = re.search(r'^\+ git rev-parse HEAD\n([0-9a-f]{40})$', log, re.MULTILINE)
    if match is None:
        raise ValueError('missing producing checkout revision')
    revision = match[1]
    for comparison in ((BASE, revision), (BASE,)):
        subprocess.run(['git', 'diff', '--exit-code', *comparison, '--', *FIXED_PATHS],
                       cwd=ROOT, check=True, capture_output=True)
    return {'checkout': revision, 'fixed_code_equal_to': BASE,
            'commands_sha256': sha((directory / 'commands.log').read_bytes())}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--operators', type=Path, required=True, help='reproduce_operators.sh output directory')
    parser.add_argument('--transformations', type=Path, required=True, help='reproduce_transformations.sh output directory')
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    provenance = {name: producing_revision(path) for name, path in
                  (('operators', args.operators), ('transformations', args.transformations))}
    op = operators.bind(args.operators / 'sources.json')
    snapshot = json.loads((args.transformations / 'replay/sources.json').read_bytes())
    tf = [(meta, meta['case'], raw) for meta, raw in transformations.bind_snapshot(snapshot)]
    ledger, summary = reconcile(op, tf, read_rows(args.operators / 'replay/results.jsonl'),
                                read_rows(args.transformations / 'replay/results.jsonl'))
    summary['provenance'] = provenance
    args.output.mkdir(parents=True, exist_ok=True)
    raw = ''.join(json.dumps(row, sort_keys=True) + '\n' for row in ledger).encode()
    (args.output / 'ledger.jsonl').write_bytes(raw)
    summary['ledger_sha256'] = sha(raw)
    summary['inputs'] = {str(path): sha(path.read_bytes()) for path in (
        args.operators / 'sources.json', args.operators / 'replay/results.jsonl',
        args.transformations / 'replay/sources.json', args.transformations / 'replay/results.jsonl')}
    (args.output / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    residuals = [row for row in ledger if row['classification'] != 'paired_component_agreement'
                 or (row['source'], row['ordinal']) == ('transformations/base64Decode.json', 5)]
    (args.output / 'residuals.json').write_text(json.dumps(residuals, indent=2) + '\n')
    print(json.dumps(summary, sort_keys=True))


if __name__ == '__main__':
    main()
