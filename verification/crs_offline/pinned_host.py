#!/usr/bin/env python3
"""Execute a pinned, bounded LOCAL HTTP host contract without sockets.

This implementation is authoritative only for its declared local contract, not
for go-ftw, nginx, Apache or the CRS backend. Original assertions stay HELD.
"""
from __future__ import annotations

import argparse
import copy
import json
from pathlib import Path

from explicit_execution import blob, decode, digest, encode, execute

VERSION = 'ordinary-local-http-host/1'
CONTRACT = {
    'version': VERSION,
    'authority': 'repository implementation only; upstream harness equivalence held',
    'request': 'HTTP/1.0 or HTTP/1.1 origin-form ASCII; exact source header order then missing Host and Content-Length',
    'body': 'explicit ASCII bytes; no form/url encoding or implicit newline',
    'connection': '127.0.0.1:12345 -> 127.0.0.1:80; no sockets; no connection pooling',
    'response': 'explicit status 200 text/plain constant response; HEAD suppresses body but retains representation length',
    'lifecycle': 'one ruleset per client, distinct transactions, all six phases even after intervention',
    'persistence': 'only submitted ordered records; omitted source transactions and durable stores held',
    'association': 'source identity + execution ordinal + actual backend transaction token; not HTTP test markers',
    'sinks': 'raw stdout/stderr, public callbacks and retained messages only; error/audit sinks held',
    'reflect': 'unsupported: no trusted pinned upstream reflect generator available',
}
BODY = b'local ordinary response\n'


def text(raw, where):
    if any(b < 32 or b > 126 for b in raw):
        raise ValueError(where + ': printable ASCII required by bounded local host')
    return raw


def materialize(record):
    """Validate explicit input, then produce exact local wire/API views and receipt.

    No input is mutated. Expectations and source identity never select defaults.
    Unsupported framing is rejected rather than silently repaired or normalized.
    """
    encode(record)
    result = copy.deepcopy(record)
    v = result['input']
    expected = {'remote_addr': b'127.0.0.1',
                'remote_port': b'12345', 'server_addr': b'127.0.0.1', 'server_port': b'80',
                'response_protocol': b'HTTP/1.1', 'response_body': BODY}
    for key, value in expected.items():
        if decode(v[key]) != value:
            raise ValueError(key + ': outside pinned local contract')
    if v['response_status'] != 200 or v['response_headers'] != [[b'Content-Type'.hex(), b'text/plain'.hex()]]:
        raise ValueError('response: requires declared constant text/plain local representation')
    protocol = decode(v['protocol'])
    if protocol not in (b'HTTP/1.0', b'HTTP/1.1'):
        raise ValueError('protocol: outside pinned local contract')
    method, uri, body = [text(decode(v[k]), k) for k in ('method', 'uri', 'body')]
    if method not in (b'GET', b'HEAD', b'POST', b'OPTIONS'):
        raise ValueError('method: outside ordinary vocabulary')
    if uri not in (b'/', b'/get', b'/post', b'/index.html'):
        raise ValueError('uri: outside ordinary vocabulary; reflect/raw targets unresolved')
    if body not in (b'', b'test=value', b'hello', b'hello world', b'Hello World'):
        raise ValueError('body: outside ordinary vocabulary')
    headers = []
    special = {}
    for name, value in v['headers']:
        name, value = text(decode(name), 'header name'), text(decode(value), 'header value')
        if not name or not all(c in b"!#$%&'*+-.^_`|~0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ" for c in name):
            raise ValueError('invalid ordinary header name')
        lower = name.lower()
        if lower in (b'transfer-encoding', b'expect', b'upgrade', b'trailer'):
            raise ValueError('unsupported framing/control header')
        if lower in (b'host', b'content-length', b'connection'):
            if lower in special:
                raise ValueError('duplicate host/framing/control header')
            special[lower] = value
        headers.append([name, value])
    if special.get(b'host', b'localhost') != b'localhost':
        raise ValueError('Host: only localhost is declared')
    if special.get(b'content-length', str(len(body)).encode()) != str(len(body)).encode():
        raise ValueError('Content-Length: noncanonical or conflicts with exact body bytes')
    if special.get(b'connection', b'close') not in (b'close', b'keep-alive'):
        raise ValueError('Connection: outside ordinary vocabulary')
    inserted = []
    if b'host' not in special:
        inserted.append([b'Host', b'localhost'])
    if b'content-length' not in special:
        inserted.append([b'Content-Length', str(len(body)).encode()])
    headers.extend(inserted)
    v['headers'] = [[n.hex(), value.hex()] for n, value in headers]
    request = method + b' ' + uri + b' ' + protocol + b'\r\n'
    request += b''.join(n + b': ' + value + b'\r\n' for n, value in headers) + b'\r\n' + body
    response_headers = [[b'Content-Type', b'text/plain'], [b'Content-Length', str(len(BODY)).encode()]]
    response_body = b'' if method == b'HEAD' else BODY
    v['response_headers'] = [[n.hex(), value.hex()] for n, value in response_headers]
    v['response_body'] = response_body.hex()
    response = b'HTTP/1.1 200 OK\r\n' + b''.join(n + b': ' + value + b'\r\n' for n, value in response_headers) + b'\r\n' + response_body
    encode(result)
    return result, {'contract': VERSION, 'identity': copy.deepcopy(record['identity']),
                    'declared_input': copy.deepcopy(record['input']), 'effective_input': copy.deepcopy(v),
                    'inserted_request_headers': [[n.hex(), value.hex()] for n, value in inserted],
                    'request_wire': blob(request), 'response_wire': blob(response),
                    'host_status': 'declared local response 200, not observed server/intervention status',
                    'official_assertions': 'held', 'compatibility': 'held'}


def prepare(records):
    """Prepare an ordered batch atomically: no omission can change persistence."""
    if not isinstance(records, list) or not records:
        raise ValueError('nonempty ordered record array required')
    effective, receipts, errors = [], [], []
    identities = set()
    for ordinal, record in enumerate(records):
        try:
            key = json.dumps(record.get('identity'), sort_keys=True)
            if key in identities:
                raise ValueError('duplicate source identity')
            identities.add(key)
            value, receipt = materialize(record)
            receipt['execution_ordinal'] = ordinal
            effective.append(value)
            receipts.append(receipt)
        except (ValueError, TypeError, AttributeError) as error:
            errors.append({'source_ordinal': ordinal, 'reason': str(error)})
    return (effective if not errors else []), {'contract': CONTRACT, 'receipts': receipts,
            'errors': errors, 'dispatch': 'held' if errors else 'ready',
            'atomic_batch': True, 'official_assertions': 'held', 'compatibility': 'held'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('records', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--rust', required=True, type=Path)
    parser.add_argument('--native', required=True, type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    raw = args.records.read_bytes()
    (args.output / 'declared-records.json').write_bytes(raw)
    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise ValueError('duplicate JSON key: ' + key)
            result[key] = value
        return result
    try:
        effective, report = prepare(json.loads(raw, object_pairs_hook=unique))
    except (ValueError, TypeError) as error:
        effective, report = [], {'contract': CONTRACT, 'dispatch': 'held', 'errors': [str(error)]}
    report['source_records_sha256'] = digest(raw)
    report['implementation_sha256'] = digest(Path(__file__).read_bytes())
    target = args.output / 'host-report.json'
    target.write_text(json.dumps(report, indent=2) + '\n')
    if effective:
        framed = (json.dumps(effective, indent=2) + '\n').encode()
        (args.output / 'effective-records.json').write_bytes(framed)
        execution = execute(framed, args.output / 'execution', args.rust, args.native)
        report['execution'] = execution
        for receipt, row in zip(report['receipts'], execution['records']):
            receipt['dispatch'] = row['dispatch']
            index = receipt['execution_ordinal']
            receipt['clients'] = {name: copy.deepcopy(client.get('transactions', [])[index:index + 1])
                                  for name, client in execution['clients'].items()}
        report['dispatch'] = 'observed' if all(r['dispatch'] == 'observed' for r in execution['records']) else 'held'
        target.write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps({'dispatch': report['dispatch'], 'report': str(target)}))


if __name__ == '__main__':
    main()
