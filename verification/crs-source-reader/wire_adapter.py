#!/usr/bin/env python3
"""Bind inert originals to explicitly supplied local host records, without defaults.

This is a conditional local replay, NOT reconstruction of go-ftw HTTP traffic.
Original expectations and official execution remain held even after dispatch.
"""
from __future__ import annotations

import argparse
import copy
import hashlib
import json
from pathlib import Path

from reader import Held, PREFIX, ingest, mapping

VERSION = 'crs-local-wire-binding/2'
DIRECT = {'method': 'method', 'uri': 'uri', 'version': 'protocol',
          'data': 'body', 'dest_addr': 'server_addr', 'port': 'server_port'}
SUPPORTED = set(DIRECT) | {'headers'}


def ascii_scalar(node, where, integer=False):
    """Only unambiguous ordinary ASCII text; no binary/Unicode codec guesses."""
    tags = {PREFIX + 'str'} | ({PREFIX + 'int'} if integer else set())
    if node['kind'] != 'scalar' or node['tag'] not in tags:
        raise Held(where + ': unsupported scalar type')
    value = node['value']
    if integer and (not value.isascii() or not value.isdecimal() or
                    (len(value) > 1 and value.startswith('0'))):
        raise Held(where + ': noncanonical decimal')
    if any(ord(c) < 32 or ord(c) > 126 for c in value):
        raise Held(where + ': only printable ASCII text is mapped')
    return value.encode('ascii').hex()


def project(stage):
    """Project declared fields only; absence never means an empty/default value."""
    fields = mapping(stage['input'], 'input')
    if set(fields) - SUPPORTED:
        raise Held('unsupported input semantics: ' + ', '.join(sorted(set(fields) - SUPPORTED)))
    result = {}
    for source, target in DIRECT.items():
        if source in fields:
            result[target] = ascii_scalar(fields[source], source, source == 'port')
    if 'headers' in fields:
        pairs = mapping(fields['headers'], 'headers')
        result['headers'] = [[ascii_scalar({'kind': 'scalar', 'tag': PREFIX + 'str', 'value': k}, 'header name'),
                              ascii_scalar(v, 'header value')] for k, v in pairs.items()]
    return result


def field_provenance(stage):
    """Describe declarations before projection, including held/null/empty fields.

    Spans refer to the retained original YAML, not HTTP serialization. A declared
    value is not proof of effective harness bytes. No defaults are inferred.
    """
    fields = mapping(stage['input'], 'input')
    result = {}
    for source in sorted(SUPPORTED):
        target = DIRECT.get(source, source)
        node = fields.get(source)
        row = {'source_field': source, 'presence': 'absent',
               'upstream_serialization': 'held'}
        if node is not None:
            row.update(presence='present', tag=node['tag'], kind=node['kind'],
                       span=copy.deepcopy(node['span']))
            if node['kind'] == 'scalar':
                row['scalar_state'] = ('null' if node['tag'] == PREFIX + 'null'
                                       else 'empty' if node['value'] == '' else 'nonempty')
        result[target] = row
    # No source input field in this adapter supplies connection source or an
    # upstream response. Explicit local bindings must supply these independently.
    for target in ('remote_addr', 'remote_port', 'response_status',
                   'response_protocol', 'response_headers', 'response_body'):
        result[target] = {'presence': 'not_declared_by_input_schema',
                          'upstream_serialization': 'held'}
    return result


def bind(record, bindings, validate):
    """Validate exact source identity, all-stage order, projection and backend input.

    `bindings` is a list of {identity, input, evidence}. `evidence` is an explicit
    nonempty description of the local host materialization, not proof of upstream
    semantics. `validate` is the integrated backend's encode function. Each test
    is atomic: a missing/invalid stage holds the entire ordered test.
    """
    result = {'adapter': VERSION, 'original': copy.deepcopy(record), 'tests': [],
              'official_execution': 'held', 'compatibility': 'held'}
    if record.get('status') != 'ingested':
        result['reason'] = record.get('reason', 'source not ingested')
        return result, []
    if not isinstance(bindings, list):
        raise ValueError('bindings must be an ordered list')
    index = {}
    for binding in bindings:
        if not isinstance(binding, dict) or set(binding) != {'identity', 'input', 'evidence'}:
            raise ValueError('binding requires exactly identity/input/evidence')
        key = json.dumps(binding['identity'], sort_keys=True)
        if key in index:
            raise ValueError('duplicate binding identity')
        if not isinstance(binding['evidence'], str) or not binding['evidence'].strip():
            raise ValueError('nonempty local materialization evidence required')
        index[key] = binding
    consumed = set()
    executable = []
    root = mapping(record['document'], 'document')
    root_unknown = set(root) - {'meta', 'rule_id', 'tests'}
    for test in record['tests']:
        test_node = root['tests']['items'][test['identity']['test_ordinal']]
        test_fields = mapping(test_node, 'test')
        test_unknown = set(test_fields) - {'test_id', 'desc', 'stages'}
        rows, pending = [], []
        for stage in test['stages']:
            row = {'identity': stage['identity'], 'official_execution': 'held',
                   'expectations': 'held', 'local_dispatch': 'held'}
            rows.append(row)
            try:
                stage_node = test_fields['stages']['items'][stage['identity']['stage_ordinal']]
                stage_unknown = set(mapping(stage_node, 'stage')) - {'input', 'output'}
                unknown = root_unknown | test_unknown | stage_unknown
                if unknown:
                    raise Held('unsupported source control metadata: ' + ', '.join(sorted(unknown)))
                row['field_provenance'] = field_provenance(stage)
                projection = project(stage)
                row['declared_projection'] = projection
                key = json.dumps(stage['identity'], sort_keys=True)
                if key not in index:
                    raise Held('explicit identity-bound complete local host input absent; harness defaults/response unresolved')
                consumed.add(key)
                binding = index[key]
                values = binding['input']
                if not isinstance(values, dict):
                    raise Held('binding input must be a mapping')
                for field, value in projection.items():
                    if values.get(field) != value:
                        raise Held('local host input conflicts with declared field: ' + field)
                explicit = {'identity': copy.deepcopy(stage['identity']), 'input': copy.deepcopy(values),
                            'expectations': {'present': stage['expectation_present'],
                                             'original': stage.get('expectation'),
                                             'evaluation': 'held'}}
                validate(explicit)
                row['local_materialization_evidence'] = binding['evidence']
                for field, provenance in row['field_provenance'].items():
                    provenance['local_value_origin'] = ('declared_projection' if field in projection
                                                        else 'explicit_local_binding')
                row['wire_serialization'] = 'not_reconstructed_public_api_inputs_only'
                pending.append(explicit)
                row['local_dispatch'] = 'ready'
            except ValueError as error:
                row['reason'] = str(error)
        complete = len(pending) == len(rows) and bool(rows)
        if complete:
            executable.extend(pending)
        else:
            for row in rows:
                row['local_dispatch'] = 'held'
                row.setdefault('reason', 'whole ordered test held because another stage is unavailable')
        result['tests'].append({'identity': test['identity'], 'stages': rows})
    if set(index) - consumed:
        raise ValueError('unconsumed binding: stale/wrong source identity or unsupported stage')
    result['local_ready_count'] = len(executable)
    return result, executable


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', type=Path)
    parser.add_argument('bindings', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--source-path', required=True, help='exact original relative source identity')
    parser.add_argument('--rust', type=Path)
    parser.add_argument('--native', type=Path)
    args = parser.parse_args()
    # Only the integrated backend is imported; never execute a task checkout.
    import sys
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'crs_offline'))
    from explicit_execution import encode, execute
    if bool(args.rust) != bool(args.native):
        parser.error('--rust and --native must be supplied together')
    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise ValueError('duplicate binding JSON key: ' + key)
            result[key] = value
        return result
    raw = args.source.read_bytes()
    bindings_raw = args.bindings.read_bytes()
    original = ingest(raw, args.source_path)
    args.output.mkdir(parents=True, exist_ok=False)
    (args.output / 'source.yaml').write_bytes(raw)
    (args.output / 'bindings.json').write_bytes(bindings_raw)
    invalid_bindings = False
    try:
        report, records = bind(original, json.loads(bindings_raw, object_pairs_hook=unique), encode)
    except ValueError as error:
        invalid_bindings = True
        report = {'adapter': VERSION, 'original': original, 'official_execution': 'held',
                  'compatibility': 'held', 'local_ready_count': 0, 'reason': str(error)}
        records = []
    report['bindings_sha256'] = hashlib.sha256(bindings_raw).hexdigest()
    (args.output / 'mapping.json').write_text(json.dumps(report, indent=2) + '\n')
    (args.output / 'records.json').write_text(json.dumps(records, indent=2) + '\n')
    if invalid_bindings:
        raise SystemExit(2)
    if args.rust and records:
        execute(json.dumps(records).encode(), args.output / 'execution', args.rust, args.native)


if __name__ == '__main__':
    main()
