#!/usr/bin/env python3
"""Standalone immutable Automake registration prototype; no detector changes."""
import argparse
import base64
import hashlib
import json
from pathlib import Path
import re
import subprocess

import paired_operators as pair
import replay
from transformation_execution import json2bin

MANIFEST = replay.ROOT / 'verification/unit-inventory/automake_sources.json'
SOURCE = 'test/test-cases/unit/operator-libinjection-error.json'
PIN = '53aababefb65107cec12b9c086e07db59e972ab81a6d20e9bb1189d8aa398cb2'


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def bind(snapshot):
    """Authenticate complete independent registration before exposing any case."""
    manifest = json.loads(MANIFEST.read_bytes())
    expected = dict(source=SOURCE, sha256=PIN, case_count=4,
                    ordinals_zero_based=[0, 1, 2, 3])
    if manifest != dict(format='modsec-automake-registration-v1', sources=[expected]):
        raise ValueError('registration_manifest_changed')
    if not isinstance(snapshot, dict) or snapshot.get('format') != 'modsec-automake-snapshot-v1':
        raise ValueError('snapshot_format')
    records = snapshot.get('sources')
    if not isinstance(records, list) or len(records) != 1 or not isinstance(records[0], dict):
        raise ValueError('missing_or_duplicate_source')
    record = records[0]
    if record.get('source') != SOURCE or record.get('sha256') != PIN:
        raise ValueError('source_identity')
    try:
        raw = base64.b64decode(record['bytes_base64'], validate=True)
    except (KeyError, ValueError, TypeError) as error:
        raise ValueError('source_encoding') from error
    if digest(raw) != PIN:
        raise ValueError('source_digest')
    cases = json.loads(raw)
    if not isinstance(cases, list) or len(cases) != 4 or not all(isinstance(c, dict) for c in cases):
        raise ValueError('source_shape')
    return [(dict(source=SOURCE, original_ordinal_zero_based=i,
                  source_id=f'{SOURCE}#{i}', source_sha256=PIN,
                  case_sha256=digest(json.dumps(case, sort_keys=True, separators=(',', ':'),
                                                ensure_ascii=True).encode('ascii'))), case)
            for i, case in enumerate(cases)]


def snapshot(source_root):
    """Read only the admitted source, rejecting changed bytes before replay."""
    result = dict(format='modsec-automake-snapshot-v1', sources=[dict(
        source=SOURCE, sha256=PIN,
        bytes_base64=base64.b64encode((source_root / SOURCE).read_bytes()).decode('ascii'))])
    bind(result)
    return result


def missing_registrations(bound, inventory):
    """Compare source/ordinal identity, never case text or labels."""
    seen = {(row['source'], row.get('original_ordinal_zero_based', row.get('ordinal')))
            for row in inventory}
    return [meta['source_id'] for meta, _ in bound
            if (meta['source'], meta['original_ordinal_zero_based']) not in seen]


def official_statuses(stdout, bound):
    """Restore original order from the public driver's map-by-name traversal."""
    lines = [line for line in stdout.split(b'\n') if line.startswith(b':test-result: ')]
    ordered = sorted(bound, key=lambda entry: entry[1]['name'])
    if len(lines) != len(ordered):
        raise ValueError('official_result_count')
    result = {}
    for line, (meta, case) in zip(lines, ordered):
        match = re.match(rb':test-result: (PASS|FAIL|SKIP) ([^ ]+) ', line)
        if not match or match[2] != case['name'].encode():
            raise ValueError('official_result_correlation')
        result[meta['source_id']] = match[1].decode()
    return result


def execute(bound, source_root, rust, official):
    """Use existing public drivers. Harness controls are not silently emulated."""
    # Authenticate again immediately before giving the original file to unit_tests.
    if bound != bind(snapshot(source_root)):
        raise ValueError('binding_changed')
    proc = subprocess.run([str(official), 'automake', str(source_root / SOURCE)],
                          capture_output=True, timeout=60, cwd=source_root / 'test')
    statuses = official_statuses(proc.stdout, bound)
    if proc.returncode != sum(s == 'FAIL' for s in statuses.values()):
        raise ValueError('official_exit_status')
    results = []
    for meta, case in bound:
        expected, error = replay.decode_expectation(case.get('ret'))
        if error:
            raise ValueError('invalid_original_expectation')
        status = statuses[meta['source_id']]
        # A passing upstream assertion proves its returned boolean. A failure
        # proves the inverse only when no output/capture predicate was applied.
        native_actual = expected if status == 'PASS' else (
            not expected if status == 'FAIL' and not case.get('capture') and not case.get('output') else None)
        request = ('paired-operator\t' + case['name'] + '\t' + json2bin(case.get('input', '')).hex()
                   + '\t' + replay.encode(case.get('param', '')) + '\t'
                   + str(int(bool(case.get('capture', 0)))) + '\n').encode()
        result = pair.invoke([str(rust)], request)
        rust_side = dict(actual=None, capture_sha256=None, boolean_assertion='unavailable', capture_assertion='unavailable')
        try:
            observation = pair.parse(result, 'rust', '', '', engine=True)
            expected_capture = json2bin(case.get('output', '')).hex()
            rust_side = dict(actual=observation['matched'],
                             capture_sha256=digest(bytes.fromhex(observation['captured_hex'])),
                             boolean_assertion='pass' if observation['matched'] == expected else 'fail',
                             capture_assertion=('pass' if observation['captured_hex'] == expected_capture else 'fail')
                             if case.get('capture') or expected_capture else 'not_declared')
        except (ValueError, KeyError, UnicodeError):
            rust_side['reason'] = 'component_observation_unavailable'
        results.append(dict(**meta, expected=expected,
                            official=dict(actual=native_actual, predicate=status,
                                          capture_assertion='pass' if status == 'PASS' and (case.get('capture') or case.get('output')) else 'not_observed',
                                          capture_sha256=digest(json2bin(case.get('output', ''))) if status == 'PASS' else None,
                                          actual_basis='upstream_predicate' if native_actual is not None else 'not_observable'),
                            rust=rust_side,
                            harness_controls='not_represented_by_rust_bridge' if case.get('libinjection_override') else 'none',
                            compatibility='not_assessed'))
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-root', type=Path, default=Path('/opt/modsecurity-3.0.17'))
    parser.add_argument('--rust', type=Path, required=True)
    parser.add_argument('--official', type=Path, default=Path('/opt/modsecurity-3.0.17/test/unit_tests'))
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    bound = bind(snapshot(args.source_root))
    inventory = [json.loads(line) for line in replay.INVENTORY.read_text().split('\n') if line]
    report = dict(format='modsec-automake-results-v1', inventory_count=len(inventory),
                  binaries={name: dict(path=str(path.resolve()), sha256=digest(path.read_bytes()))
                            for name, path in [('rust', args.rust), ('official', args.official)]},
                  missing_registrations=missing_registrations(bound, inventory),
                  results=execute(bound, args.source_root, args.rust.resolve(), args.official.resolve()))
    args.output.write_text(json.dumps(report, sort_keys=True, indent=2) + '\n')
    print(json.dumps(dict(total=len(bound), absent=len(report['missing_registrations']))))


if __name__ == '__main__':
    main()
