#!/usr/bin/env python3
"""Authenticate UNIT source eligibility without invoking json2bin or fixtures."""
import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import tarfile

ARCHIVE_SHA256 = 'f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50'
PREFIX = 'modsecurity-v3.0.17/'
FIXTURES = 'test/test-cases/secrules-language-tests/'
AUDIT = ('test/common/modsecurity_test.cc', 'test/unit/unit.cc', 'test/unit/unit_test.cc')
ROOT = Path(__file__).resolve().parents[2]


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def sources(archive, manifest):
    """Require the pinned archive and exact complete inventory, not local edits."""
    if digest(archive.read_bytes()) != ARCHIVE_SHA256:
        raise ValueError('archive checksum mismatch')
    with tarfile.open(archive) as tar:
        members = tar.getmembers()
        names = [m.name for m in members]
        if len(names) != len(set(names)):
            raise ValueError('duplicate archive identity')
        found = {}
        for member in members:
            if member.isfile() and member.name.startswith(PREFIX + FIXTURES):
                relative = member.name[len(PREFIX + FIXTURES):]
                if relative.split('/')[0] in ('operators', 'transformations') and relative.endswith('.json'):
                    found[relative] = tar.extractfile(member).read()
        expected = {x['path']: x for x in manifest}
        if len(expected) != len(manifest) or set(found) != set(expected):
            raise ValueError('inventory file set mismatch')
        for name, raw in found.items():
            if digest(raw) != expected[name]['sha256'] or len(json.loads(raw)) != expected[name]['case_count']:
                raise ValueError('inventory content mismatch')
        audit = {p: digest(tar.extractfile(PREFIX + p).read()) for p in AUDIT}
    return found, audit


def assertion_contract(case):
    """Mirror checks, separating internal metadata from observable assertions.

    The output condition is retained as a condition, not resolved by running
    json2bin. Operator capture may expose TX.0; re_groups is never loaded.
    """
    if case.get('type') == 'op':
        return {'ret': 'matched_boolean_assertion',
                'output': 'asserted_if_capture_or_nonempty_converted_output',
                'capture_observation': 'TX.0_if_capture_enabled',
                're_groups': 'not_loaded_or_asserted'}
    if case.get('type') == 'tfn':
        return {'output': 'transformed_bytes_assertion',
                'ret': 'not_asserted_constant_result_ret_1_is_diagnostic_only'}
    return {'dispatch': 'unknown_type_no_component_assertion'}


def select(files, target='default'):
    """Model original nonrecursive load_tests and map<string,vector> iteration.

    Names use the YAJL C-string prefix. :N is parsed but unused by UNIT;
    countall likewise cannot suppress dispatch. No value conversion occurs.
    Map keys are relative to a common fixture-root prefix, preserving ordering.
    """
    path = target.split(':', 1)[0]
    if path == 'default':
        chosen = set(files)
        # Original defaults enumerate only immediate directory entries.
        chosen = {p for p in chosen if len(p.split('/')) == 2}
    elif path in files:
        chosen = {path}
    elif path in ('operators', 'transformations'):
        chosen = {p for p in files if p.startswith(path + '/') and len(p.split('/')) == 2}
    else:
        raise ValueError('target is not an authenticated file/category/default')
    groups = defaultdict(list)
    for name in sorted(chosen):
        raw = files[name]
        cases = json.loads(raw)
        if not isinstance(cases, list):
            raise ValueError('UNIT expects array')
        for ordinal, case in enumerate(cases):
            if not isinstance(case, dict) or not isinstance(case.get('name'), str):
                raise ValueError('invalid UNIT name')
            key = name + ':' + case['name'].split('\0', 1)[0]
            groups[key].append({'source': name, 'source_sha256': digest(raw),
                                'ordinal': ordinal, 'map_key': key,
                                'assertion_contract': assertion_contract(case),
                                'vector_index': len(groups[key]),
                                'eligibility': 'selected_by_pristine_loader_structure',
                                'registration_receipt': None, 'execution_receipt': None})
    rows = []
    for key in sorted(groups, key=lambda x: x.encode('utf-8')):
        rows.extend(groups[key])
    for index, row in enumerate(rows):
        row['iteration_index'] = index
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--archive', type=Path, default=Path('/opt/modsecurity-v3.0.17.tar.gz'))
    parser.add_argument('--target', default='default')
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    files, audit = sources(args.archive, json.loads((ROOT / 'verification/unit-inventory/sources.json').read_bytes()))
    rows = select(files, args.target)
    args.output.mkdir(parents=True, exist_ok=True)
    raw = ''.join(json.dumps(r, sort_keys=True) + '\n' for r in rows).encode()
    (args.output / 'selection.jsonl').write_bytes(raw)
    summary = {'archive_sha256': ARCHIVE_SHA256, 'target': args.target,
               'selected_source_occurrences': len(rows), 'categories': dict(Counter(r['source'].split('/')[0] for r in rows)),
               'selection_sha256': digest(raw), 'source_audit_sha256': audit,
               'actual_registration_receipts': 0, 'actual_execution_receipts': 0,
               'historical_headline': 4329, 'historical_headline_identity_evidence': None,
               'conversion_executed': False, 'fixtures_executed': False}
    (args.output / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(summary, sort_keys=True))


if __name__ == '__main__':
    main()
