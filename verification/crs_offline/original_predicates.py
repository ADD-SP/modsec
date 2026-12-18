#!/usr/bin/env python3
"""Score original tagged CRS predicates on explicitly named stored channels only.

No runner, socket, hook, regular-expression engine or target tooling is invoked.
Local callback scores are not official error-log/HTTP assertion passes.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
from pathlib import Path
import re
import struct
import sys

PREFIX = 'tag:yaml.org,2002:'
PHASES = ['CONNECTION', 'REQUEST_HEADERS', 'REQUEST_BODY',
          'RESPONSE_HEADERS', 'RESPONSE_BODY', 'LOGGING']


def mapping(node):
    """Decode only a unique string-keyed tagged mapping; never coerce scalars."""
    if not isinstance(node, dict) or node.get('kind') != 'mapping' or node.get('tag') != PREFIX + 'map':
        raise ValueError('expected tagged mapping')
    result = {}
    for key, value in node['entries']:
        if not isinstance(key, dict) or key.get('tag') != PREFIX + 'str' or key.get('kind') != 'scalar' or key['value'] in result:
            raise ValueError('invalid/duplicate mapping key')
        result[key['value']] = value
    return result


def integer(node):
    """Accept canonical nonnegative YAML integers only; ambiguous forms stay held."""
    if (not isinstance(node, dict) or node.get('kind') != 'scalar' or
            node.get('tag') != PREFIX + 'int' or
            not re.fullmatch(r'0|[1-9][0-9]*', node.get('value', ''))):
        raise ValueError('noncanonical integer semantics unresolved')
    return int(node['value'])


def evaluate(present, original, *, log_ids=None, host_status=None):
    """Return every predicate, preserving unavailable versus observed-empty channels.

    `log_ids` is a complete transaction-local named channel supplied by a caller,
    not inferred from a status or expectation. `host_status` must be an observed
    host HTTP result, never an intervention or an input response status. This
    module's stored-execution bridge supplies None for that unavailable channel.
    Plural ID predicates use the pinned go-ftw 2.3.0 semantics: positives
    require all IDs, negatives require none. Empty plural lists impose no
    requirement. This is established by runner/check_logs.go and its tests.
    """
    assertions = []
    def add(path, state, reason, **values):
        assertions.append(dict(predicate=path, result=state, reason=reason, **values))
    if not present:
        add('$output', 'held', 'output absent; no assertion')
        return assertions
    try:
        fields = mapping(original)
    except (ValueError, KeyError, TypeError):
        add('$output', 'held', 'output null, malformed or non-mapping')
        return assertions
    for family, node in fields.items():
        if family == 'log':
            try:
                logs = mapping(node)
            except (ValueError, KeyError, TypeError):
                add('log', 'held', 'log is not a unique mapping')
                continue
            if not logs:
                add('log', 'held', 'empty log expectation')
            for name, value in logs.items():
                path = 'log.' + name
                if name not in {'expect_id', 'expect_ids', 'no_expect_id', 'no_expect_ids'}:
                    add(path, 'held', 'upstream matcher semantics unavailable; no regex/text guesses')
                    continue
                try:
                    if name.endswith('_ids'):
                        if not isinstance(value, dict) or value.get('kind') != 'sequence' or value.get('tag') != PREFIX + 'seq':
                            raise ValueError('plural predicate requires a sequence')
                        ids = [integer(v) for v in value['items']]
                    else:
                        ids = [integer(value)]
                    # go-ftw's AssertLogContains/AssertNoLogContains only call
                    # the ID matcher when the corresponding slice is nonempty.
                    # An empty plural list is therefore a successful no-op and
                    # does not require observing the log channel.
                    if name.endswith('_ids') and not ids:
                        add(path, 'pass', 'empty ID list is ignored by go-ftw',
                            expected=[], observed=list(log_ids) if isinstance(log_ids, list) else None,
                            per_id=[])
                        continue
                    if name.endswith('_ids'):
                        if log_ids is None:
                            raise ValueError('complete associated log channel unobserved')
                        if not isinstance(log_ids, list) or any(type(v) is not int or v < 0 for v in log_ids):
                            raise ValueError('malformed log channel')
                        if name == 'expect_ids':
                            passed = all(v in log_ids for v in ids)
                        else:
                            passed = not any(v in log_ids for v in ids)
                        add(path, 'pass' if passed else 'fail',
                            'go-ftw 2.3.0 all-members ID predicate' if name == 'expect_ids'
                            else 'go-ftw 2.3.0 no-members ID predicate',
                            expected=ids, observed=list(log_ids))
                        continue
                    if log_ids is None:
                        raise ValueError('complete associated log channel unobserved')
                    if not isinstance(log_ids, list) or any(type(v) is not int or v < 0 for v in log_ids):
                        raise ValueError('malformed log channel')
                    positive = name.startswith('expect')
                    checks = [((v in log_ids) == positive) for v in ids]
                    add(path, 'pass' if all(checks) else 'fail',
                        'ID presence' if positive else 'ID absence', expected=ids,
                        observed=list(log_ids), per_id=checks)
                except (ValueError, KeyError, TypeError) as error:
                    add(path, 'held', str(error))
        elif family == 'status':
            try:
                expected = integer(node)
                if not 100 <= expected <= 599:
                    raise ValueError('HTTP expectation outside 100..599')
                if host_status is None:
                    raise ValueError('host HTTP result unobserved; input/intervention is not a host result')
                if type(host_status) is not int or not 100 <= host_status <= 599:
                    raise ValueError('malformed observed host HTTP status')
                add('status', 'pass' if expected == host_status else 'fail', 'HTTP status equality',
                    expected=expected, observed=host_status)
            except (ValueError, KeyError, TypeError) as error:
                add('status', 'held', str(error))
        else:
            add(family, 'held', 'upstream predicate semantics unavailable')
    if not fields:
        add('$output', 'held', 'empty output; no assertion')
    return assertions


def verdict(assertions):
    """A held condition cannot be hidden by a passing or failing sibling."""
    states = [a['result'] for a in assertions]
    if not states or 'held' in states:
        return 'held'
    return 'fail' if 'fail' in states else 'pass'


def unpack(blob):
    """Verify stored blob length and digest before using any decoded bytes."""
    if not isinstance(blob, dict):
        raise ValueError('stored blob must be a mapping')
    raw = base64.b64decode(blob['base64'], validate=True)
    if type(blob.get('size')) is not int or blob['size'] != len(raw) or blob.get('sha256') != hashlib.sha256(raw).hexdigest():
        raise ValueError('stored blob size/hash mismatch')
    return raw


def unique(pairs):
    """Reject duplicate JSON keys rather than resolving evidence by order."""
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError('duplicate JSON key: ' + key)
        result[key] = value
    return result


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':'))


def transcript(raw, producer, count):
    """Validate ordered complete lifecycle and transaction-local callback IDs.

    This is the explicit-execution-v1 client protocol only, not a generic log
    parser. Retained messages and callbacks stay separate; no message snapshot
    is promoted into an error-log channel. Raw bytes remain in the input report.
    """
    text = raw.decode('utf-8', errors='strict')
    if not text.endswith('\n') or '\r' in text:
        raise ValueError('truncated/noncanonical transcript framing')
    rows, active, tokens, loaded = [], None, set(), False
    version_seen = False
    for line in text.splitlines():
        f = line.split('\t')
        tag = f[0]
        if tag == 'LOAD':
            if loaded or active is not None or rows:
                raise ValueError('duplicate/out-of-order load')
            if producer == 'native':
                if len(f) != 3 or int(f[1]) < 0:
                    raise ValueError('native load failed')
            elif f != ['LOAD', 'ok']:
                raise ValueError('Rust load failed')
            loaded = True
        elif tag == 'TX':
            if not loaded or active is not None or len(f) != 3 or f[1] != str(len(rows)) or not f[2] or f[2] in tokens:
                raise ValueError('missing, duplicate, collapsed or reordered transaction')
            tokens.add(f[2])
            active = {'ordinal': len(rows), 'transaction_id': f[2], 'phases': [],
                      'callback_ids': [], 'callback_records': [], 'message_positions': {}}
        elif tag == 'PHASE':
            if active is None or len(f) != (11 if producer == 'native' else 5):
                raise ValueError('malformed/unbound phase')
            i = len(active['phases'])
            if f[1:3] != [str(active['ordinal']), active['transaction_id']] or i >= len(PHASES) or f[3] != PHASES[i]:
                raise ValueError('phase association/order mismatch')
            if producer == 'native':
                if int(f[4]) < 0:
                    raise ValueError('native phase error')
            elif not bytes.fromhex(f[4]).startswith(b'Ok('):
                raise ValueError('Rust phase error')
            active['phases'].append(f[3])
        elif tag == 'CALLBACK':
            if active is None or len(f) != (5 if producer == 'native' else 6) or f[1] != active['transaction_id']:
                raise ValueError('callback transaction association mismatch')
            phase, rid = int(f[2]), int(f[3])
            if not 1 <= phase <= 5 or rid < 0:
                raise ValueError('invalid callback ID/phase')
            payload = bytes.fromhex(f[-1])
            if not payload:
                raise ValueError('callback bytes absent')
            if producer == 'native':
                if (b'[unique_id "' + f[1].encode() + b'"]' not in payload or
                        b'[id "' + f[3].encode() + b'"]' not in payload):
                    raise ValueError('callback raw log conflicts with association')
            else:
                if int(f[4]) < 0:
                    raise ValueError('invalid callback occurrence')
                for key, value in [('transaction_id', f[1]), ('rule_id', f[3]), ('phase', f[2]), ('occurrence', f[4])]:
                    if f'{key}: {value},'.encode() not in payload:
                        raise ValueError('callback raw observation conflicts with association')
            active['callback_ids'].append(rid)
            active['callback_records'].append(line)
        elif tag == 'MESSAGE':
            if (active is None or len(f) != 8 or
                    f[1:3] != [str(active['ordinal']), active['transaction_id']] or
                    not active['phases'] or f[3] != active['phases'][-1]):
                raise ValueError('retained message association mismatch')
            positions = active['message_positions'].setdefault(f[3], [])
            if int(f[4]) != len(positions) or int(f[5]) < 0 or not bytes.fromhex(f[7]):
                raise ValueError('malformed retained snapshot')
            positions.append(int(f[5]))
        elif tag == 'END':
            if active is None or f != ['END', str(active['ordinal']), active['transaction_id']] or active['phases'] != PHASES:
                raise ValueError('missing or mismatched completed boundary')
            rows.append(active)
            active = None
        elif tag in {'VERSION', 'SOURCE'}:
            if active is not None or rows:
                raise ValueError('out-of-order version/source receipt')
            if tag == 'VERSION':
                if version_seen or len(f) != 2 or producer != 'native' or b'v3.0.17' not in bytes.fromhex(f[1]):
                    raise ValueError('wrong/missing native reference version')
                version_seen = True
        elif tag in {'URI', 'ADD_REQUEST_HEADER', 'APPEND_REQUEST_BODY', 'ADD_RESPONSE_HEADER',
                     'APPEND_RESPONSE_BODY', 'SUBMIT_REQUEST_BODY', 'SUBMIT_RESPONSE_BODY',
                     'MESSAGE_BYTES', 'RETAINED', 'ATTACH'}:
            if active is None or len(f) < 3 or f[1] != str(active['ordinal']):
                raise ValueError('auxiliary observation outside transaction')
            if tag in {'URI', 'ADD_REQUEST_HEADER', 'APPEND_REQUEST_BODY', 'ADD_RESPONSE_HEADER', 'APPEND_RESPONSE_BODY'}:
                if len(f) != 3 or int(f[2]) < 0:
                    raise ValueError('native input API error')
            if tag in {'SUBMIT_REQUEST_BODY', 'SUBMIT_RESPONSE_BODY', 'ATTACH'}:
                if not bytes.fromhex(f[-1]).startswith(b'Ok('):
                    raise ValueError('Rust input API error')
            if tag == 'RETAINED' and f[2] != active['transaction_id']:
                raise ValueError('retained channel transaction mismatch')
        else:
            raise ValueError('unknown transcript record: ' + tag)
    if not loaded or (producer == 'native' and not version_seen) or active is not None or len(rows) != count:
        raise ValueError('missing/truncated/extra transactions')
    return rows


def score(source, source_path, bindings, execution):
    """Rebind immutable originals to a stored paired execution, without executing.

    Every original stage is reported. Only complete ordered tests with explicit
    matching local host inputs can receive conditional callback-ID scores.
    Official harness assertions and compatibility remain held in all cases.
    """
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'crs-source-reader'))
    from reader import ingest
    from wire_adapter import bind
    from explicit_execution import encode
    original = ingest(source, source_path)
    mapping_report, records = bind(original, bindings, encode)
    fault = None
    observed = {}
    try:
        if not isinstance(execution, dict) or execution.get('schema') != 'explicit-execution-v1':
            raise ValueError('unsupported stored execution schema')
        inputs = json.loads(unpack(execution['input']), object_pairs_hook=unique)
        if canonical(inputs) != canonical(records) or not records:
            raise ValueError('stored input differs from independently rebound original stages')
        frames = [encode(record) for record in records]
        transport = b'MEX1' + struct.pack('>I', len(frames)) + b''.join(frames)
        if unpack(execution['transport']) != transport:
            raise ValueError('stored transport differs from exact local inputs')
        if (execution.get('source_snapshot_unchanged') is not True or
                not execution.get('sources_before') or
                execution['sources_before'] != execution.get('sources_after')):
            raise ValueError('load source snapshots missing/changed')
        receipts = execution.get('records')
        if not isinstance(receipts, list) or len(receipts) != len(records):
            raise ValueError('source-to-execution mapping missing/extra')
        for i, (receipt, record) in enumerate(zip(receipts, records)):
            if (not isinstance(receipt, dict) or type(receipt.get('source_ordinal')) is not int or receipt['source_ordinal'] != i or
                    type(receipt.get('execution_ordinal')) is not int or receipt['execution_ordinal'] != i or
                    canonical(receipt.get('identity')) != canonical(record['identity']) or
                    receipt.get('dispatch') != 'observed'):
                raise ValueError('source-to-execution association incomplete/reordered')
        for producer in ('native', 'rust'):
            if not isinstance(execution.get('clients'), dict):
                raise ValueError('stored clients must be a mapping')
            client = execution['clients'][producer]
            if not isinstance(client, dict):
                raise ValueError('stored client must be a mapping')
            if type(client.get('returncode')) is not int or client['returncode'] != 0 or client.get('dispatch') != 'observed':
                raise ValueError(producer + ' process incomplete/failed')
            unpack(client['stderr'])
            observed[producer] = transcript(unpack(client['stdout']), producer, len(records))
    except (ValueError, KeyError, TypeError, UnicodeError) as error:
        fault = str(error)
    by_identity = {canonical(r['identity']): i for i, r in enumerate(records)}
    dispatch = {canonical(s['identity']): s for t in mapping_report['tests'] for s in t['stages']}
    rows = []
    for test in original['tests']:
        for stage in test['stages']:
            identity = stage['identity']
            index = by_identity.get(canonical(identity))
            row = {'identity': identity, 'original_expectation_present': stage['expectation_present'],
                   'original_expectation': stage.get('expectation'), 'official_assertions': 'held',
                   'official_reason': 'upstream error-log/HTTP harness mapping not established',
                   'association': 'held', 'producers': {}}
            reason = fault or dispatch[canonical(identity)].get('reason')
            if index is None:
                reason = reason or 'whole ordered test lacks explicit local host inputs'
            for producer in ('native', 'rust'):
                obs = observed[producer][index] if not reason and index is not None else None
                assertions = evaluate(stage['expectation_present'], stage.get('expectation'),
                                      log_ids=obs['callback_ids'] if obs else None)
                row['producers'][producer] = {'channel': 'public_log_delivery_callback',
                    'assertions': assertions, 'result': verdict(assertions),
                    'observation': obs, 'association_reason': reason}
            if not reason:
                row['association'] = 'bound_local_execution'
            row['local_callback_agreement'] = ('equal' if observed['native'][index]['callback_ids'] == observed['rust'][index]['callback_ids']
                                                else 'different') if not reason else 'held'
            rows.append(row)
    return {'schema': 'original-crs-predicates-v1', 'mode': 'stored_offline_only',
            'official_assertions': 'held', 'compatibility': 'held', 'association_fault': fault,
            'source_status': original['status'], 'source_reason': original.get('reason'), 'rows': rows,
            'limits': ['Conditional ID scores concern complete public callback channels, not an error-log sink.',
                       'No host HTTP result is present; status inputs and interventions are never substituted.',
                       'Native loader read receipts and upstream defaults/reflect behavior remain unverified.',
                       'Pinned go-ftw 2.3.0 ID-list semantics are used; regex/text matcher and unknown predicates remain held.']}


def main():
    """Read inert local evidence and print JSON; never launch the stored commands."""
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument('source', type=Path)
    args.add_argument('bindings', type=Path)
    args.add_argument('execution', type=Path)
    args.add_argument('--source-path', required=True)
    options = args.parse_args()
    try:
        result = score(options.source.read_bytes(), options.source_path,
                       json.loads(options.bindings.read_bytes(), object_pairs_hook=unique),
                       json.loads(options.execution.read_bytes(), object_pairs_hook=unique))
    except (ValueError, KeyError, TypeError) as error:
        result = {'official_assertions': 'held', 'compatibility': 'held', 'input_fault': str(error)}
    print(json.dumps(result, indent=2))


if __name__ == '__main__':
    main()
