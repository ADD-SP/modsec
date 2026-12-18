#!/usr/bin/env python3
"""Materialize conservative ordinary originals under a declared local-only host.

No upstream defaults, hooks, sockets, response reflection or assertion passes.
Only the exact small ordinary vocabulary below is eligible for local execution.
"""
from __future__ import annotations

import argparse
import copy
import hashlib
import json
from pathlib import Path
import sys

from reader import Held, inventory
from wire_adapter import bind, project

VERSION = 'crs-ordinary-local-host/1'


def hx(value):
    return value.encode('ascii').hex()


# These are explicit local configuration, never inferred FTW defaults. Response
# bytes are independent of the request and of every original output predicate.
PROFILE = {
    'method': hx('GET'), 'uri': hx('/'), 'protocol': hx('HTTP/1.1'),
    'remote_addr': hx('127.0.0.1'), 'remote_port': hx('12345'),
    'server_addr': hx('127.0.0.1'), 'server_port': hx('80'),
    'headers': [], 'body': '', 'response_status': 200,
    'response_protocol': hx('HTTP/1.1'),
    'response_headers': [[hx('Content-Type'), hx('text/plain')]],
    'response_body': hx('local ordinary response\n'),
}

# Eligibility is deliberately narrower than printable ASCII. This is not a
# detector or adversarial generator; unknown values are data only and HELD.
ORDINARY = {
    'method': {'GET', 'HEAD', 'POST', 'OPTIONS'},
    'uri': {'/', '/get', '/post', '/index.html'},
    'protocol': {'HTTP/1.0', 'HTTP/1.1'},
    'server_addr': {'127.0.0.1'}, 'server_port': {'80'},
    'body': {'', 'test=value', 'hello', 'hello world', 'Hello World'},
}
HEADERS = {
    'Host': {'localhost'},
    'User-Agent': {'OWASP CRS test agent'},
    'Accept': {'*/*', 'text/html', 'text/plain',
               'text/xml,application/xml,application/xhtml+xml,text/html;q=0.9,text/plain;q=0.8,image/png,*/*;q=0.5'},
    'Content-Type': {'text/plain', 'application/x-www-form-urlencoded'},
    'Connection': {'close', 'keep-alive'},
}


def materialize(stage):
    """Copy present supported source bytes exactly, filling only absent fields.

    Raises Held for every value outside the fixed ordinary vocabulary. The
    complete projected request is validated again by bind() and backend encode().
    """
    declared = project(stage)
    for key, value in declared.items():
        if key == 'headers':
            for name, content in value:
                name, content = bytes.fromhex(name).decode('ascii'), bytes.fromhex(content).decode('ascii')
                if name not in HEADERS or content not in HEADERS[name]:
                    raise Held('outside exact ordinary header vocabulary')
        elif bytes.fromhex(value).decode('ascii') not in ORDINARY[key]:
            raise Held('outside exact ordinary field vocabulary: ' + key)
    values = copy.deepcopy(PROFILE)
    values.update(declared)
    return {'identity': copy.deepcopy(stage['identity']), 'input': values,
            'evidence': VERSION + ': source-present bytes exact; absent fields use archived local profile only; '
                        'constant local response, not upstream defaults or reflect behavior'}


def prepare(record, validate):
    """Keep every original stage and failure; select only whole ordinary tests."""
    # Preflight metadata and field semantics without any candidate binding. In
    # particular, never consume hooks/disable/retry controls as ordinary requests.
    preflight, _ = bind(record, [], validate)
    bindings = []
    reasons = {}
    for test, checked in zip(record.get('tests', []), preflight['tests']):
        pending = []
        for stage, row in zip(test['stages'], checked['stages']):
            key = json.dumps(stage['identity'], sort_keys=True)
            try:
                if 'declared_projection' not in row:
                    raise Held(row.get('reason', 'source controls unresolved'))
                pending.append(materialize(stage))
            except ValueError as error:
                reasons[key] = str(error)
        if pending and len(pending) == len(test['stages']):
            bindings.extend(pending)
    report, records = bind(record, bindings, validate)
    report['local_profile'] = VERSION
    for test in report['tests']:
        for row in test['stages']:
            key = json.dumps(row['identity'], sort_keys=True)
            if key in reasons:
                row['reason'] = reasons[key]
    return report, records


def link(report, execution):
    """Join original stage identities to actual per-client transactions, not IDs guessed from logs."""
    by_identity = {json.dumps(row['identity'], sort_keys=True): row for row in execution['records']
                   if 'identity' in row}
    for test in report['tests']:
        for stage in test['stages']:
            row = by_identity.get(json.dumps(stage['identity'], sort_keys=True))
            if row is None:
                continue
            stage['execution'] = copy.deepcopy(row)
            stage['clients'] = {}
            for name, client in execution['clients'].items():
                index = row['execution_ordinal']
                transactions = client.get('transactions', [])
                stage['clients'][name] = {
                    'returncode': client.get('returncode'), 'dispatch': client['dispatch'],
                    'transaction': copy.deepcopy(transactions[index]) if index < len(transactions) else None,
                    'raw_stdout': 'execution/' + name + '.stdout',
                    'raw_stderr': 'execution/' + name + '.stderr',
                    'log_completeness': 'held: callback/retained channels are not complete error or audit sinks',
                }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('root', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--rust', type=Path)
    parser.add_argument('--native', type=Path)
    args = parser.parse_args()
    if bool(args.rust) != bool(args.native):
        parser.error('--rust and --native must be supplied together')
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'crs_offline'))
    from explicit_execution import encode, execute
    args.output.mkdir(parents=True, exist_ok=False)
    (args.output / 'profile.json').write_text(json.dumps(
        {'version': VERSION, 'input': PROFILE, 'ordinary': {k: sorted(v) for k, v in ORDINARY.items()},
         'headers': {k: sorted(v) for k, v in HEADERS.items()},
         'official_defaults': 'unresolved; this is a local experiment only'}, indent=2) + '\n')
    reports, records = [], []
    indexed = inventory(args.root)
    for original in indexed['files']:
        report, ready = prepare(original, encode)
        reports.append(report)
        records.extend(ready)
    raw = (json.dumps(records, indent=2) + '\n').encode()
    (args.output / 'records.json').write_bytes(raw)
    result = {'schema': VERSION, 'files': reports, 'local_ready_count': len(records),
              'source_file_count': indexed['file_count'], 'source_test_count': indexed['test_count'],
              'source_stage_count': indexed['stage_count'], 'records_sha256': hashlib.sha256(raw).hexdigest(),
              'official_execution': 'held', 'expectations': 'held', 'compatibility': 'held',
              'limitations': ['Source-silent values are deterministic local configuration only',
                              'Original expectations retained, never used for materialization or selection',
                              'Only whole tests selected; cross-test persistence with omitted tests unresolved',
                              'Backend runs six phases despite intervention; no upstream host termination claim']}
    # Preserve preparation evidence even if a producer/transport later fails.
    target = args.output / 'mapping.json'
    target.write_text(json.dumps(result, indent=2) + '\n')
    if args.rust and records:
        execution = execute(raw, args.output / 'execution', args.rust, args.native)
        for report in reports:
            link(report, execution)
        result['local_observed_count'] = sum(r['dispatch'] == 'observed' for r in execution['records'])
        target.write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps({k: v for k, v in result.items() if k != 'files'}))


if __name__ == '__main__':
    main()
