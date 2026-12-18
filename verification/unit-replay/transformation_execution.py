#!/usr/bin/env python3
"""Authenticated offline UNIT transformation execution (verification only)."""
import argparse
import base64
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = ROOT / 'verification/unit-inventory/sources.json'
INVENTORY = ROOT / 'verification/unit-inventory/cases.jsonl'
SOURCE = Path('/opt/modsecurity-3.0.17')
# Names are passed unchanged to the upstream factory and the reviewed Rust
# factory binding model. No fixture output or name list grants execution credit.


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def json2bin(value):
    """Upstream unit_test.cc's repeated replaceAll, x pass then u pass.

    Preserve UTF-8 literals; each textual escape produces the low native byte.
    Undefined sscanf conversions and pathological expansion are held, not guessed.
    """
    # YAJL_GET_STRING is assigned to std::string through a C-string pointer.
    # A JSON-decoded NUL truncates here; escape-produced NULs below do not.
    raw = value.encode('utf-8').split(b'\0', 1)[0]
    for token, width in ((b'x', 2), (b'u', 4)):
        pattern = re.compile(rb'\\' + token + rb'([a-zA-Z0-9]{' + str(width).encode() + rb'})')
        while True:
            match = pattern.search(raw)
            if match is None:
                break
            prefix = re.match(rb'[0-9a-fA-F]+', match[1])
            if prefix is None:
                raise ValueError('indeterminate_upstream_sscanf')
            raw = raw.replace(match[0], bytes([int(prefix[0], 16) & 255]))
    return raw


def build_snapshot(source_root):
    records = []
    for entry in json.loads(MANIFEST.read_bytes()):
        name = entry['path']
        if not name.startswith('transformations/'):
            continue
        raw = (source_root / name).read_bytes()
        if digest(raw) != entry['sha256'] or len(json.loads(raw)) != entry['case_count']:
            raise ValueError(f'original source mismatch: {name}')
        records.append({'category': 'transformations', 'source': name,
                        'sha256': digest(raw), 'bytes_base64': base64.b64encode(raw).decode()})
    return {'format': 'modsec-unit-source-snapshot-v1', 'sources': records}


def bind_snapshot(snapshot):
    """Require the complete pinned category, exact source bytes and ordinal binding."""
    if snapshot.get('format') != 'modsec-unit-source-snapshot-v1':
        raise ValueError('invalid snapshot format')
    expected = {x['path']: x for x in json.loads(MANIFEST.read_bytes())
                if x['path'].startswith('transformations/')}
    records = snapshot.get('sources')
    if not isinstance(records, list):
        raise ValueError('missing sources')
    bound = {}
    for record in records:
        name = record.get('source')
        if name not in expected or name in bound or record.get('category') != 'transformations':
            raise ValueError('unexpected or duplicate source')
        raw = base64.b64decode(record['bytes_base64'], validate=True)
        if digest(raw) != record['sha256'] or digest(raw) != expected[name]['sha256']:
            raise ValueError('source digest mismatch')
        cases = json.loads(raw)
        if not isinstance(cases, list) or len(cases) != expected[name]['case_count']:
            raise ValueError('source count mismatch')
        bound[name] = (raw, cases)
    if bound.keys() != expected.keys():
        raise ValueError('incomplete source snapshot')
    inventory = [json.loads(line) for line in INVENTORY.read_text().split('\n') if line]
    rows = [x for x in inventory if x['category'] == 'transformations']
    seen = set()
    for row in rows:
        name, position = row['source'], row['ordinal']
        if type(position) is not int or position < 0 or (name, position) in seen:
            raise ValueError('invalid source occurrence')
        seen.add((name, position))
        cases = bound[name][1]
        if position >= len(cases) or json.dumps(cases[position], sort_keys=True) != json.dumps(row['case'], sort_keys=True):
            raise ValueError('inventory differs from original occurrence')
    if len(seen) != sum(len(x[1]) for x in bound.values()):
        raise ValueError('inventory omits original occurrences')
    return [(row, bound[row['source']][0]) for row in rows]


def ordinary(case):
    """All original byte fixtures with a representable factory protocol name.

    This validates the request shape, not transformation support or compatibility.
    Unknown factory names must actually execute the native generic-base path.
    """
    return (case.get('type') == 'tfn' and isinstance(case.get('name'), str)
            and bool(case['name']) and not any(c in case['name'] for c in '\t\r\n\0')
            and isinstance(case.get('input'), str)
            and isinstance(case.get('output', ''), str))


def invoke(argv, request):
    try:
        proc = subprocess.run(argv, input=request, capture_output=True, timeout=60, cwd=ROOT)
        return {'returncode': proc.returncode, 'stdout_base64': base64.b64encode(proc.stdout).decode(),
                'stderr_base64': base64.b64encode(proc.stderr).decode()}
    except (OSError, subprocess.TimeoutExpired) as error:
        return {'returncode': None, 'error': type(error).__name__,
                'stdout_base64': base64.b64encode(getattr(error, 'stdout', None) or b'').decode(),
                'stderr_base64': base64.b64encode(getattr(error, 'stderr', None) or b'').decode()}


def parse_result(result, native, correlation, input_hex):
    if result.get('error') or result['returncode'] != 0:
        raise ValueError('process_error')
    raw = base64.b64decode(result['stdout_base64'], validate=True)
    if raw.count(b'\n') != 1 or not raw.endswith(b'\n') or b'\r' in raw:
        raise ValueError('invalid_output_framing')
    text = raw[:-1].decode('ascii')
    if native:
        fields = text.split('\t')
        if len(fields) != 4 or fields[:3] != [correlation, input_hex, 'OK']:
            raise ValueError('invalid_native_correlation_or_status')
        text = fields[3]
    if re.fullmatch(r'(?:[0-9a-fA-F]{2})*', text) is None:
        raise ValueError('invalid_output_hex')
    return bytes.fromhex(text)


def execute(row, raw, rust, native, call=invoke):
    case = row['case']
    identity = f"transformations:{row['source']}#{row['ordinal']}"
    out = {'id': identity, 'source': row['source'], 'source_position': row['ordinal'],
           'legacy_ordinal': row['ordinal'] + 1, 'source_sha256': digest(raw),
           'source_case': case, 'execution_state': 'held', 'reason': 'unsupported_fixture_shape',
           'conversion': 'unit_test.cc repeated replaceAll: x then u; low byte',
           'input_hex': None, 'expected_output_hex': None,
           'fixture_ret': case.get('ret'), 'ret_assertion': 'internal_not_asserted_by_upstream',
           'upstream_harness_result_ret': 1,
           'output_assertion_kind': 'observable_bytes',
           'component_return': None, 'component_return_state': 'not_observed_by_client_or_UNIT',
           'rust': None, 'native': None, 'compatible': None}
    # Conversion is metadata processing, not engine execution. Retain each
    # conversion independently, even when another field is indeterminate.
    conversion_errors = []
    out['conversion_assertions'] = {}
    for field, target in (('input', 'input_hex'), ('output', 'expected_output_hex')):
        try:
            out[target] = json2bin(case.get(field, '')).hex()
            out['conversion_assertions'][field] = 'defined'
        except (ValueError, TypeError, AttributeError, UnicodeError) as error:
            reason = f'unsupported_conversion:{error}'
            out['conversion_assertions'][field] = reason
            conversion_errors.append(reason)
    if conversion_errors:
        out['reason'] = conversion_errors[0]
        return out
    if not ordinary(case):
        if case.get('type') != 'tfn':
            out['reason'] = 'unsupported_fixture_type'
        else:
            out['reason'] = 'unsupported_fixture_shape'
        return out
    out.update(execution_state='executed', reason=None)
    correlation = 'transform-' + digest(identity.encode())
    for side, argv in (('rust', rust), ('native', native)):
        if side == 'rust':
            request = f"factory-transform-{case['name']}\t{out['input_hex']}\n".encode()
        else:
            fields = [correlation.encode(), b'tfn', case['name'].encode(), b'',
                      bytes.fromhex(out['input_hex']), b'0', bytes.fromhex(out['input_hex'])]
            request = ('\t'.join(x.hex() for x in fields) + '\n').encode()
        result = call(argv, request)
        result['request_base64'] = base64.b64encode(request).decode()
        result.update(actual_output_hex=None, output_assertion='held', execution_state='held')
        try:
            observed = parse_result(result, side == 'native', correlation, out['input_hex'])
            result.update(actual_output_hex=observed.hex(), execution_state='observed',
                          output_assertion='pass' if observed.hex() == out['expected_output_hex'] else 'fail')
        except (ValueError, UnicodeError, KeyError) as error:
            result['adapter_error'] = str(error)
            out.update(execution_state='held', reason='adapter_or_environment_error')
        out[side] = result
    if out['execution_state'] == 'executed':
        out['compatible'] = out['rust']['actual_output_hex'] == out['native']['actual_output_hex']
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-root', type=Path, default=SOURCE / 'test/test-cases/secrules-language-tests')
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--rust', type=Path, required=True, help='built modsec-unit-replay executable')
    parser.add_argument('--native', type=Path, required=True, help='unchanged reference_runner executable')
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    snapshot = build_snapshot(args.source_root)
    (args.output / 'sources.json').write_text(json.dumps(snapshot, sort_keys=True) + '\n')
    rows = [execute(row, raw, [str(args.rust.resolve())], [str(args.native.resolve())])
            for row, raw in bind_snapshot(snapshot)]
    (args.output / 'results.jsonl').write_text(''.join(json.dumps(row, sort_keys=True) + '\n' for row in rows))
    summary = {'total': len(rows), 'sources': len(snapshot['sources']),
               'states': dict(Counter(x['execution_state'] for x in rows)),
               'compatible': sum(x['compatible'] is True for x in rows),
               'inventory_sha256': digest(INVENTORY.read_bytes()),
               'snapshot_sha256': digest((args.output / 'sources.json').read_bytes()),
               'results_sha256': digest((args.output / 'results.jsonl').read_bytes()),
               'commands': {'rust': str(args.rust.resolve()), 'native': str(args.native.resolve())}}
    (args.output / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(summary))


if __name__ == '__main__':
    main()
