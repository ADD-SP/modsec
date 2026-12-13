#!/usr/bin/env python3
"""Ingest official v3.0.17 JSON fixtures; emit case-v1 and separate source metadata."""
import argparse
import json
import re
from pathlib import Path


def pairs_object(pairs):
    # Preserve duplicate keys as ordered pair lists; accessors below never collapse headers.
    return pairs


def get(obj, key, default=None):
    for k, v in obj:
        if k == key:
            return v
    return default


def hx(value):
    data = value if isinstance(value, bytes) else str(value).encode('utf-8')
    return data.hex() or '-'


def headers(value):
    if value is None:
        return []
    if isinstance(value, list):
        return [(str(k), str(v)) for k, v in value]
    return [(k, v) for k, v in value]


def split_lines(v):
    if isinstance(v, list):
        return '\n'.join(str(x) for x in v)
    return '' if v is None else str(v)


def harness_bytes(value):
    """Apply unit_test.cc json2bin substitutions after JSON decoding."""
    value = str(value)
    pattern = re.compile(r'\\\\x([0-9a-fA-F]{2})|\\\\u([0-9a-fA-F]{4})')
    output, offset = bytearray(), 0
    for match in pattern.finditer(value):
        output.extend(value[offset:match.start()].encode('utf-8'))
        # The C++ harness replaces each escape with one char in std::string.
        digits = match.group(1) or match.group(2)
        output.append(int(digits, 16) & 0xff)
        offset = match.end()
    output.extend(value[offset:].encode('utf-8'))
    return bytes(output)


def case_line(rules, test):
    fields = ['v1', hx(rules), '1']
    cli, srv = get(test, 'client', []), get(test, 'server', [])
    req, resp = get(test, 'request', []), get(test, 'response', [])
    fields += [hx(get(cli, 'ip', '127.0.0.1')), str(get(cli, 'port', 12345)), hx(get(srv, 'ip', '127.0.0.1')), str(get(srv, 'port', 80))]
    fields += [hx(get(req, 'method', 'GET')), hx(get(req, 'uri', '/')), hx(get(req, 'http_version', '1.1')), str(len(headers(get(req, 'headers'))))]
    for k, v in headers(get(req, 'headers')):
        fields += [hx(k), hx(v)]
    fields += [hx(split_lines(get(req, 'body'))), str(get(get(test, 'expected', []), 'http_code', 200)), hx(get(resp, 'protocol', 'HTTP/1.1')), str(len(headers(get(resp, 'headers'))))]
    for k, v in headers(get(resp, 'headers')):
        fields += [hx(k), hx(v)]
    fields += [hx(split_lines(get(resp, 'body')))]
    return '\t'.join(fields)


def walk(root):
    # Automake's test-suite.in is the authoritative make check inventory; do
    # not approximate it by scanning just unit/ and regression/.
    suite = root / 'test/test-suite.in'
    paths = []
    for line in suite.read_text(encoding='utf-8').splitlines():
        prefix = 'TESTS+='
        if line.startswith(prefix) and line.endswith('.json'):
            paths.append(root / line[len(prefix):])
    for path in sorted(paths):
        category = 'regression' if '/regression/' in path.as_posix() else 'unit'
        raw = path.read_bytes()
        docs = json.loads(raw, object_pairs_hook=pairs_object)
        # The official unit harness treats each array member as an independent
        # test case (not each JSON file). Regression fixtures use the same
        # representation. Keep the source ordinal stable for metadata joins.
        if isinstance(docs, list):
            for index, doc in enumerate(docs):
                yield path, raw, index, doc
        else:
            raise ValueError(f'expected top-level case array: {path}')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('source', type=Path, help='local ModSecurity source tree')
    ap.add_argument('--out', type=Path, required=True, help='output directory')
    args = ap.parse_args()
    records, metadata = [], []
    for path, raw, index, doc in walk(args.source):
        category = 'regression' if '/regression/' in path.as_posix() else 'unit'
        ident = get(doc, 'name', get(doc, 'title', f'{path.stem}[{index}]'))
        if category == 'regression':
            rule_value = get(doc, 'rules', [])
            rules = '\n'.join(map(str, rule_value)).encode()
            line = case_line(rules, doc)
            assessment = 'case-v1'
        else:
            # Unit cases target raw native components; they are retained but not fabricated as HTTP.
            rules, line, assessment = b'', None, 'unassessable: raw component invocation required'
        expected = get(doc, 'expected', {k: v for k, v in doc if k in ('ret','output','capture')})
        if category == 'regression':
            # Keep each harness gate and assertion explicit; never treat disabled or
            # environment-gated cases as successful. External resources are not fetched.
            includes = [str(rule).split(None, 1)[1] for rule in get(doc, 'rules', [])
                        if str(rule).lstrip().lower().startswith('include ')]
            resources = []
            for include in includes:
                # Include directives are resolved only against the checked-out suite;
                # absolute paths and traversal are never opened.
                candidate = (args.source / 'test' / include).resolve()
                allowed = (args.source / 'test').resolve()
                if candidate.is_relative_to(allowed) and candidate.is_file():
                    resources.append({'path': include, 'bytes_hex': candidate.read_bytes().hex(),
                                      'status': 'local fixture captured'})
                else:
                    resources.append({'path': include,
                                      'status': 'unassessable: unavailable local fixture'})
            gates = {key: get(doc, key) for key in
                     ('enabled', 'version_min', 'version_max', 'config', 'resource')
                     if get(doc, key) is not None}
            assertion = {'expected': expected,
                'checks': sorted(k for k, _ in expected) if isinstance(expected, list) and
                          all(isinstance(x, (list, tuple)) and len(x) == 2 for x in expected) else [],
                'status': 'pending reference and candidate observations'}
            if get(doc, 'enabled', 1) == 0:
                assertion['status'] = 'unassessable: disabled by official harness'
            elif includes:
                assertion['status'] = 'unassessable: local include/resource materialization required'
        else:
            includes, resources, gates = [], [], {}
            # This is the exact component-level contract consumed by unit.cc:
            # type/name/param/input and ret/output/capture. The harness applies
            # json2bin to input and output, not to param.
            assertion = {
                'expected': expected,
                'expected_ret': get(doc, 'ret'),
                'expected_output_hex': (harness_bytes(get(doc, 'output', '')).hex()
                                        if get(doc, 'output') is not None else None),
                'capture': bool(get(doc, 'capture', False)),
                'resource': get(doc, 'resource'),
                'status': 'pending native component invocation',
            }
            invocation = {
                'component_type': get(doc, 'type'),
                'component_name': get(doc, 'name'),
                'parameter': get(doc, 'param', ''),
                'input_hex': harness_bytes(get(doc, 'input', '')).hex(),
                'expected_ret': get(doc, 'ret'),
                'expected_output_hex': assertion['expected_output_hex'],
                'capture': assertion['capture'],
                'resource': assertion['resource'],
                'invocation': 'official unit_tests harness semantics; one batch record per source case',
            }
        metadata.append({'fixture': path.relative_to(args.source).as_posix(), 'index': index,
            'id': ident, 'category': category, 'raw_fixture_hex': raw.hex(),
            'raw_case_hex': json.dumps(doc, ensure_ascii=False, separators=(',', ':')).encode().hex(),
            'expectation': expected, 'harness_gates': gates, 'local_includes': includes,
            'resources': resources,
            'assertion': assertion, 'assessment': assessment})
        if category == 'unit':
            metadata[-1]['native_invocation'] = invocation
        if line is not None:
            records.append(line)
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / 'cases.case-v1').write_text(''.join(x+'\n' for x in records), encoding='ascii')
    (args.out / 'metadata.jsonl').write_text(''.join(json.dumps(x, ensure_ascii=False)+'\n' for x in metadata), encoding='utf-8')
    print(f'preserved {len(metadata)} source cases; emitted {len(records)} regression transactions')


if __name__ == '__main__':
    main()
