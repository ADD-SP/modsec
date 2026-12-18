#!/usr/bin/env python3
"""Reproduce the immutable original/source and previous-pair preservation audit."""
import copy
import hashlib
import json
from pathlib import Path
import sys
import tarfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
import adapt

FIELDS = ('case_id', 'source', 'ordinal', 'source_sha256', 'metadata', 'input',
          'expected', 'request_http_version_token')


def verify_records(originals, results):
    indexed = {r['case_id']: r for r in originals}
    assert len(indexed) == len(originals) == len(results)
    assert len({r['case_id'] for r in results}) == len(results)
    for result in results:
        for key in FIELDS:
            assert result.get(key) == indexed[result['case_id']].get(key), (result['case_id'], key)


def controls():
    original = [dict(case_id='control#1', metadata={'rules': ['SecRuleEngine Off']}, expected={'http_code': 200})]
    verify_records(original, copy.deepcopy(original))
    for bad in [[], [original[0], original[0]], [dict(original[0], expected={'http_code': 418})]]:
        try:
            verify_records(original, bad)
        except AssertionError:
            continue
        raise AssertionError('corrupt preservation control was accepted')


def archived(path, member):
    with tarfile.open(path) as archive:
        return [json.loads(line) for line in archive.extractfile(member)]


def main():
    controls()
    root = Path('/opt/modsecurity-3.0.17/test/test-cases/regression')
    originals = [r for p in sorted(root.glob('*.json')) for r in adapt.stage(p, root)[1]]
    new = archived(HERE / 'paired-evidence.tar.gz', 'T2809/pairs/results.jsonl')
    old = archived(HERE.parent / 'T2791/paired-evidence.tar.gz', 'T2791-paired/results.jsonl')
    verify_records(originals, new)
    assert len(new) == 780
    a = {r['case_id'] for r in old if r.get('sides')}
    b = {r['case_id'] for r in new if r.get('sides')}
    assert a <= b
    old_host = [r['case_id'] for r in old if r.get('sides', {}).get('rust', {}).get('actual', {}).get('kind') == 'stage_execution_error']
    indexed = {r['case_id']: r for r in new}
    for identifier in old_host:
        assert len(indexed[identifier]['sides']['rust']['actual']['stages']) == 5
    with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as archive:
        sources = {Path(m.name).name: m for m in archive.getmembers() if '/test/test-cases/regression/' in m.name and m.name.endswith('.json')}
        assert len(sources) == 198
        for path in root.glob('*.json'):
            assert path.read_bytes() == archive.extractfile(sources[path.name]).read(), path.name
    with tarfile.open(HERE / 'paired-evidence.tar.gz') as archive:
        for member in archive.getmembers():
            if member.isfile() and member.name.startswith('T2809/pairs/inputs/'):
                path = root / member.name.removeprefix('T2809/pairs/inputs/')
                assert path.read_bytes() == archive.extractfile(member).read()
        results_sha = hashlib.sha256(archive.extractfile('T2809/pairs/results.jsonl').read()).hexdigest()
    print(json.dumps(dict(measured_sha='b677081e37eb9f79ef260c55df365b8bb34bac01', inventory=780,
        identity_input_expectation_fields_verified=FIELDS, installed_sources_match_pristine_archive=True,
        pristine_files=198, previous_pairs=len(a), current_pairs=len(b), previous_pairs_lost=[],
        additional_original_ids=sorted(b-a), prior_host_incomplete_ids_now_five_phases=old_host,
        results_sha256=results_sha, selected_source_bytes_verified=True,
        controls='one positive and three deliberate corruption controls passed'), indent=2))


if __name__ == '__main__':
    main()
