#!/usr/bin/env python3
"""Bind original CRS ID predicates to a measured, explicitly configured local sink.

The connector contract is explicit: deliver each public callback's bytes once,
without decoration, between unique local markers. This is not an Apache/nginx
connector, HTTP host, go-ftw matcher or an upstream-default implementation.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path

from original_predicates import canonical, evaluate, score, unique, unpack, verdict

SCRIPT = Path('/opt/owasp-crs-4.31.0/tests/regression/CRS_Tests.py')
SCRIPT_SHA256 = 'c497edc764cb6e2613724d34b1b61b2325b0acb77b7af436095884ec0cc60fe6'


def source_receipt():
    """Require the installed pristine window implementation used for this port."""
    raw = SCRIPT.read_bytes()
    if hashlib.sha256(raw).hexdigest() != SCRIPT_SHA256:
        raise ValueError('installed CRS marker-window implementation changed')
    return {'path': str(SCRIPT), 'sha256': SCRIPT_SHA256,
            'methods': ['FooLogChecker.get_logs', 'BackwardsReader']}


def marker_window(raw, start, end):
    """Return reverse-ordered UTF-8 lines, as pristine FooLogChecker.get_logs.

    Additional preconditions fail closed where the original would scan to EOF:
    unique, complete marker lines in chronological order and a flushed final
    end marker. Markers are local sink delimiters, not claimed marker traffic.
    """
    if not all(isinstance(v, bytes) for v in (raw, start, end)):
        raise ValueError('sink and markers must be bytes')
    for marker in (start, end):
        if (not marker.endswith(b'\n') or marker.count(b'\n') != 1 or
                b'\r' in marker or b'X-CRS-Test' not in marker):
            raise ValueError('complete X-CRS-Test marker line required')
    if start == end or not raw.endswith(end):
        raise ValueError('distinct markers and flushed final end marker required')
    lines = raw.splitlines(keepends=True)
    if (any(not line.endswith(b'\n') or b'\r' in line for line in lines) or
            lines.count(start) != 1 or lines.count(end) != 1):
        raise ValueError('ambiguous, unflushed or noncanonical sink lines')
    first, last = lines.index(start), lines.index(end)
    if first >= last:
        raise ValueError('reordered markers')
    return [line.decode('utf-8', errors='strict') for line in reversed(lines[first + 1:last])]


def callback_payloads(observation, producer):
    """Use raw, already-associated public callback records, not retained messages."""
    records = observation['callback_records']
    payloads = []
    for record in records:
        fields = record.split('\t')
        if (len(fields) != (5 if producer == 'native' else 6) or
                fields[0] != 'CALLBACK' or fields[1] != observation['transaction_id']):
            raise ValueError('callback association changed')
        payload = bytes.fromhex(fields[-1])
        if not payload or b'\r' in payload or not payload.decode('utf-8', errors='strict'):
            raise ValueError('callback cannot use the line-preserving sink contract')
        payloads.append(payload + b'\n')
    return payloads


def bind_sink(observation, producer, sink):
    """Validate a complete sink against its exact transaction and callback bytes."""
    if sink.get('transaction_id') != observation['transaction_id']:
        raise ValueError('sink transaction differs from public observation')
    raw, start, end = (unpack(sink[name]) for name in ('raw', 'start', 'end'))
    lines = marker_window(raw, start, end)
    expected = b''.join(callback_payloads(observation, producer))
    if ''.join(reversed(lines)).encode('utf-8') != expected:
        raise ValueError('sink missing, extra, reordered or altered callback bytes')
    return {'lines_newest_first': lines, 'raw': sink['raw'], 'start': sink['start'],
            'end': sink['end'], 'transaction_id': observation['transaction_id'],
            'ids': list(observation['callback_ids'])}


def bind_report(scored, sinks):
    """Score every original predicate only after source and complete sink binding.

    `scored` must be freshly produced by original_predicates.score on the same
    immutable source/bindings/execution, not a caller's unvalidated score file.
    Non-ID families remain withheld: no HTTP result or matcher is fabricated.
    """
    receipt = source_receipt()
    if not isinstance(sinks, list):
        raise ValueError('sink records must be a list')
    used = set()
    for row in scored['rows']:
        for producer, value in row['producers'].items():
            matches = [(i, sink) for i, sink in enumerate(sinks)
                       if isinstance(sink, dict) and sink.get('producer') == producer and
                       canonical(sink.get('identity')) == canonical(row['identity'])]
            observation, error, binding = value.get('observation'), None, None
            try:
                if len(matches) != 1:
                    raise ValueError('missing/duplicate stage sink')
                index, sink = matches[0]
                used.add(index)
                if row['association'] != 'bound_local_execution' or observation is None:
                    raise ValueError('paired public execution association unavailable')
                binding = bind_sink(observation, producer, sink)
            except (ValueError, KeyError, TypeError, UnicodeError) as fault:
                error = str(fault)
            assertions = evaluate(row['original_expectation_present'], row['original_expectation'],
                                  log_ids=binding['ids'] if binding else None)
            value['local_sink'] = {'binding': binding, 'fault': error,
                                   'assertions': assertions, 'result': verdict(assertions)}
    if used != set(range(len(sinks))):
        raise ValueError('unbound/extra sink records')
    scored['schema'] = 'original-crs-sink-predicates-v1'
    scored['marker_source'] = receipt
    scored['required_host_assumptions'] = [
        'Explicit local connector delivers every public callback byte once, unchanged, to its sink.',
        'Unique local marker lines delimit a synchronous, isolated, flushed transaction window.',
        'ID predicates use associated public rule IDs; no text/regex matcher equivalence is claimed.']
    scored['withheld_assertions'] = [
        'Official ftw/go-ftw matcher and full harness assertion outcomes (not installed).',
        'HTTP status, upstream marker requests, defaults, serialization and external connector equivalence.',
        'Plural-positive AND/OR semantics, regex and other unsupported original predicates.']
    return scored


def main():
    """Read inert artifacts only. No command, hook, socket or HTTP execution."""
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('source', 'bindings', 'execution', 'sinks'):
        parser.add_argument(name, type=Path)
    parser.add_argument('--source-path', required=True)
    args = parser.parse_args()
    def document(path):
        return json.loads(path.read_bytes(), object_pairs_hook=unique)
    result = bind_report(score(args.source.read_bytes(), args.source_path,
                               document(args.bindings), document(args.execution)), document(args.sinks))
    print(json.dumps(result, indent=2))


if __name__ == '__main__':
    main()
