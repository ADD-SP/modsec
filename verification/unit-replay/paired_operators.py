#!/usr/bin/env python3
"""Actual bounded, offline original UNIT operator observations; no traffic."""
import argparse
import base64
from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess

import replay
from transformation_execution import json2bin

ROOT = replay.ROOT
CHECKSUMS = {'verifyCC', 'verifyssn', 'verifycpf', 'verifysvnr'}
CONSTRUCTORS = {'pm', 'rx', 'rxGlobal', 'validateByteRange', 'pmFromFile'}
SAFE = replay.SUPPORTED | CHECKSUMS | {'pmFromFile', 'geoLookup'}
# Exact original UNIT positions explicitly authorized for this offline replay.
AUTHORIZED_POSITIONS = {(f'operators/{name}.json', i) for name in ('detectSQLi', 'detectXSS') for i in (0, 1, 2)} | {(f'operators/{name}.json', i) for name in ('rx', 'rxGlobal') for i in (8, 11, 12)}
DETECTORS = {'detectSQLi', 'detectXSS'}


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def bind(snapshot):
    expected = {x['path']: x['sha256'] for x in json.loads((ROOT / 'verification/unit-inventory/sources.json').read_bytes())
                if x['path'].startswith('operators/')}
    records = json.loads(snapshot.read_bytes())['sources']
    if len(records) != len(expected) or {x['source'] for x in records} != expected.keys():
        raise ValueError('incomplete_or_duplicate_sources')
    bound = {}
    for record in records:
        raw = base64.b64decode(record['bytes_base64'], validate=True)
        if digest(raw) != expected[record['source']] or record['sha256'] != expected[record['source']]:
            raise ValueError('source_digest_mismatch')
        bound[record['source']] = json.loads(raw)
    rows, seen = [], set()
    for meta, case in replay.inventory_rows():
        source, ordinal = meta['source'], meta['original_ordinal_zero_based']
        identity = source, ordinal
        if type(ordinal) is not int or ordinal < 0 or identity in seen or ordinal >= len(bound[source]) or bound[source][ordinal] != case:
            raise ValueError('inventory_binding_failed')
        seen.add(identity)
        rows.append(({**meta, 'source_sha256': expected[source]}, case, None))
    if len(rows) != 3955 or len(rows) != sum(len(cases) for cases in bound.values()):
        raise ValueError('inventory_binding_failed')
    return rows


def invoke(argv, request):
    try:
        proc = subprocess.run(argv, input=request, capture_output=True, timeout=30, cwd=ROOT)
        return dict(returncode=proc.returncode, stdout_base64=base64.b64encode(proc.stdout).decode(),
                    stderr_base64=base64.b64encode(proc.stderr).decode())
    except (OSError, subprocess.TimeoutExpired) as error:
        return dict(returncode=None, error=type(error).__name__,
                    stdout_base64=base64.b64encode(getattr(error, 'stdout', None) or b'').decode(),
                    stderr_base64=base64.b64encode(getattr(error, 'stderr', None) or b'').decode())


def parse(result, side, correlation, inp, engine=False):
    if result.get('error') or result['returncode'] != 0:
        raise ValueError('process_error')
    raw = base64.b64decode(result['stdout_base64'], validate=True)
    if not raw.endswith(b'\n') or raw.count(b'\n') != 1 or b'\r' in raw:
        raise ValueError('output_framing')
    fields = raw[:-1].decode('ascii').split('\t')
    if side == 'native':
        if len(fields) != 6 or fields[:2] != [correlation, inp] or fields[2] not in ('0', '1') or fields[3] not in ('MATCH', 'NO_MATCH'):
            raise ValueError('native_correlation_or_status')
        initialized, matched, captured = fields[2] == '1', fields[3] == 'MATCH', fields[4]
    elif engine:
        if len(fields) != 4 or fields[0] != 'result' or fields[1] not in ('0', '1') or fields[2] not in ('0', '1'):
            raise ValueError('rust_engine_status')
        initialized, matched, captured = fields[1] == '1', fields[2] == '1', fields[3]
    elif len(fields) == 4 and fields[0] == 'initialized' and fields[1] in ('0', '1') and fields[2] == 'observed' and fields[3] in ('0', '1'):
        initialized, matched, captured = fields[1] == '1', fields[3] == '1', ''
    elif len(fields) == 2 and fields[0] == 'observed' and fields[1] in ('0', '1'):
        initialized, matched, captured = None, fields[1] == '1', ''
    else:
        raise ValueError('rust_component_error:' + raw[:-1].decode('ascii'))
    if len(captured) % 2 or any(x not in '0123456789abcdef' for x in captured):
        raise ValueError('capture_hex')
    error_hex = fields[5] if side == 'native' else None
    if error_hex is not None and (len(error_hex) % 2 or any(x not in '0123456789abcdef' for x in error_hex)):
        raise ValueError('initialization_error_hex')
    return dict(initialized=initialized, matched=matched, captured_hex=captured, initialization_error_hex=error_hex)


def local_resource(parameter):
    """Authenticate an admitted original local resource before either execution."""
    root = Path('/opt/modsecurity-3.0.17/test').resolve()
    manifest = json.loads((Path(__file__).with_name('local-resources.json')).read_bytes())
    if parameter not in manifest:
        raise ValueError('resource_not_admitted')
    path = (root / parameter).resolve()
    if not path.is_relative_to(root) or digest(path.read_bytes()) != manifest[parameter]:
        raise ValueError('resource_digest_mismatch')
    return dict(path=parameter, sha256=manifest[parameter], root=str(root))


def execute(meta, case, rust, native, call=invoke):
    identity = (meta['source'], meta['original_ordinal_zero_based'])
    row = dict(source=identity[0], position=identity[1], source_sha256=meta['source_sha256'], case=case,
               state='held', reason=None, effective_input_hex=None, effective_param_hex=None,
               native=None, rust=None, boolean_compatible=None, capture_compatible=None,
               initialization_compatible=None, compatible=None, resource=None,
               initialization_scope='not_observed',
               re_groups='internal_metadata_not_read_or_asserted_by_upstream_unit_cc' if 're_groups' in case else 'not_declared')
    try:
        row['effective_input_hex'] = json2bin(case.get('input', '')).hex()
        row['effective_param_hex'] = bytes.fromhex(replay.encode(case.get('param', ''))).hex()
        expected_capture = json2bin(case.get('output', '')).hex()
    except (KeyError, ValueError, TypeError, AttributeError, UnicodeError) as error:
        row['reason'] = 'unsupported_effective_bytes:' + str(error)
        return row
    name = case['name']
    if name in DETECTORS and identity in AUTHORIZED_POSITIONS:
        pass
    elif name not in SAFE:
        row['reason'] = ('held_no_component_api_or_safe_resource' if name == 'geoLookup' else
                         'held_security_language_not_authorized' if name in ('detectSQLi', 'detectXSS') else
                         'held_unsupported_operator')
        return row
    if max(len(row['effective_input_hex']), len(row['effective_param_hex'])) > 16384:
        row['reason'] = 'held_outside_bounded_ordinary_policy'
        return row
    if name == 'pmFromFile':
        try:
            row['resource'] = local_resource(bytes.fromhex(row['effective_param_hex']).decode('utf-8'))
        except (ValueError, OSError, UnicodeError) as error:
            row['reason'] = 'held_local_resource:' + str(error)
            return row
    inp, param = row['effective_input_hex'], row['effective_param_hex']
    capture = str(int(bool(case.get('capture', 0))))
    engine = name in CHECKSUMS or name == 'geoLookup' or name in DETECTORS or capture == '1'
    row['initialization_scope'] = ('public_engine_load' if engine else
                                   'public_component_constructor' if name in CONSTRUCTORS or name == 'ipMatch' else
                                   'not_applicable_stateless_public_component')
    operand = case.get('param', '')
    if engine and ((not operand and name not in ('geoLookup', *DETECTORS)) or any(x in operand for x in ('"', '\n', '\r', '\0', '%{'))):
        row['reason'] = 'held_operand_not_representable_by_engine_bridge'
        return row
    row['state'] = 'executed'
    correlation = 'operator-' + digest(f'{identity[0]}#{identity[1]}'.encode())
    for side, argv in (('native', native), ('rust', rust)):
        if side == 'native':
            values = [correlation.encode(), b'op', name.encode(), bytes.fromhex(param), bytes.fromhex(inp), capture.encode(), bytes.fromhex(inp)]
            request = ('\t'.join(x.hex() for x in values) + '\n').encode()
        elif engine:
            request = f'paired-operator\t{name}\t{inp}\t{param}\t{capture}\n'.encode()
        else:
            op = ('component-ipMatch' if name == 'ipMatch' else
                  'initialized-' + name if name in CONSTRUCTORS else name)
            request = f'{op}\t{inp}\t{param}\n'.encode()
        result = call(argv, request)
        result.update(request_base64=base64.b64encode(request).decode(), boolean_assertion='held', capture_assertion='held')
        try:
            observation = parse(result, side, correlation, inp, engine)
            result['observation'] = observation
            expected, error = replay.decode_expectation(case.get('ret'))
            result['boolean_assertion'] = ('invalid_expectation' if error else 'pass' if expected == observation['matched'] else 'fail')
            result['capture_assertion'] = ('pass' if observation['captured_hex'] == expected_capture else 'fail') if capture == '1' or expected_capture else 'not_declared'
        except (ValueError, KeyError, UnicodeError) as error:
            result['adapter_error'] = str(error)
            row.update(state='held', reason=('rust_public_constructor_rejected_no_post_error_component'
                                            if side == 'rust' and name == 'validateByteRange'
                                            else 'rust_public_engine_rejected_original_geo_operand'
                                            if side == 'rust' and name == 'geoLookup'
                                            else 'adapter_or_initialization_error'))
        row[side] = result
    if row['state'] == 'executed':
        a, b = (row[side]['observation'] for side in ('native', 'rust'))
        row['boolean_compatible'] = a['matched'] == b['matched']
        row['capture_compatible'] = a['captured_hex'] == b['captured_hex']
        row['initialization_compatible'] = a['initialized'] == b['initialized'] if b['initialized'] is not None else None
        row['compatible'] = row['boolean_compatible'] and row['capture_compatible'] and row['initialization_compatible'] is not False
    return row


def summary(rows):
    return dict(total=len(rows), states=dict(Counter(x['state'] for x in rows)),
                reasons=dict(Counter(x['reason'] for x in rows if x['reason'])),
                initialization_scopes=dict(Counter(x['initialization_scope'] for x in rows)),
                compatible=sum(x['compatible'] is True for x in rows),
                incompatible=sum(x['compatible'] is False for x in rows),
                initialization_compared=sum(x['initialization_compatible'] is not None for x in rows),
                assertions={side: {kind: dict(Counter(x[side][kind] if x[side] else 'held' for x in rows))
                                   for kind in ('boolean_assertion', 'capture_assertion')} for side in ('native', 'rust')})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-snapshot', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--rust', type=Path, required=True)
    parser.add_argument('--native', type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    rows = [execute(meta, case, [str(args.rust.resolve())], [str(args.native.resolve())]) for meta, case, _ in bind(args.source_snapshot)]
    raw = ''.join(json.dumps(row, sort_keys=True) + '\n' for row in rows).encode()
    (args.output / 'results.jsonl').write_bytes(raw)
    report = summary(rows)
    report.update(results_sha256=digest(raw), source_snapshot_sha256=digest(args.source_snapshot.read_bytes()))
    (args.output / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(report))


if __name__ == '__main__':
    main()
