#!/usr/bin/env python3
"""Execute explicit byte records locally; never infer an HTTP/upstream response."""
from __future__ import annotations

import argparse
import base64
import hashlib
import ipaddress
import json
import platform
from pathlib import Path
import re
import struct
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CRS = Path('/opt/owasp-crs-4.31.0')
RECOMMENDED = Path('/opt/modsecurity-3.0.17/modsecurity.conf-recommended')
PHASES = ['CONNECTION', 'REQUEST_HEADERS', 'REQUEST_BODY',
          'RESPONSE_HEADERS', 'RESPONSE_BODY', 'LOGGING']
FIELDS = {'method', 'uri', 'protocol', 'remote_addr', 'remote_port',
          'server_addr', 'server_port', 'headers', 'body', 'response_status',
          'response_protocol', 'response_headers', 'response_body'}


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def blob(raw):
    return {'sha256': digest(raw), 'size': len(raw),
            'base64': base64.b64encode(raw).decode('ascii')}


def decode(value):
    if not isinstance(value, str) or not re.fullmatch(r'(?:[0-9a-f]{2})*', value):
        raise ValueError('byte field must be lowercase even-length hex')
    raw = bytes.fromhex(value)
    if len(raw) > 16 * 1024 * 1024:
        raise ValueError('byte field exceeds client limit')
    return raw


def field(raw):
    return struct.pack('>I', len(raw)) + raw


def encode(record):
    """Encode without defaults. Unsupported/absent fields become held, not omitted."""
    if not isinstance(record, dict) or set(record) - {'identity', 'input', 'expectations', 'request_prefix'}:
        raise ValueError('record requires identity/input; unknown record fields')
    if not isinstance(record.get('identity'), dict) or not record['identity']:
        raise ValueError('explicit nonempty source identity required')
    values = record.get('input')
    request_prefix = record.get('request_prefix', False)
    if not isinstance(request_prefix, bool):
        raise ValueError('request_prefix must be boolean')
    required_fields = FIELDS - ({'response_status', 'response_protocol', 'response_headers', 'response_body'}
                                if request_prefix else set())
    if not isinstance(values, dict) or set(values) != required_fields:
        raise ValueError('input fields must be explicit, including response; missing/extra: ' +
                         str(sorted(required_fields.symmetric_difference(values if isinstance(values, dict) else {}))))
    decoded = {k: decode(values[k]) for k in required_fields - {'headers', 'response_headers', 'response_status'}}
    required_nul_fields = ('method', 'uri', 'protocol', 'remote_addr', 'server_addr', 'remote_port', 'server_port')
    if not request_prefix:
        required_nul_fields += ('response_protocol',)
    for key in required_nul_fields:
        if b'\0' in decoded[key]:
            raise ValueError(key + ' cannot be represented by native NUL-terminated API')
    for key in (('protocol',) if request_prefix else ('protocol', 'response_protocol')):
        if not re.fullmatch(rb'HTTP/[0-9]+\.[0-9]+', decoded[key]):
            raise ValueError(key + ' must be explicit HTTP/numeric-version')
    for key in ('remote_addr', 'server_addr'):
        try:
            if not ipaddress.ip_address(decoded[key].decode('ascii')).is_loopback:
                raise ValueError('only inert loopback connection metadata permitted')
        except (UnicodeError, ValueError) as error:
            raise ValueError(key + ': invalid/non-loopback address') from error
    for key in ('remote_port', 'server_port'):
        if not re.fullmatch(rb'[0-9]{1,5}', decoded[key]) or int(decoded[key]) > 65535:
            raise ValueError(key + ': invalid port')
    if not request_prefix:
        status = values['response_status']
        if isinstance(status, bool) or not isinstance(status, int) or not 100 <= status <= 599:
            raise ValueError('explicit integer response_status 100..599 required')
    def headers(key):
        pairs = values[key]
        if not isinstance(pairs, list) or len(pairs) > 10000:
            raise ValueError(key + ': ordered list required, max 10000')
        out = struct.pack('>I', len(pairs))
        for pair in pairs:
            if not isinstance(pair, list) or len(pair) != 2:
                raise ValueError(key + ': each pair must contain name/value hex')
            out += field(decode(pair[0])) + field(decode(pair[1]))
        return out
    request = (b''.join(field(decoded[k]) for k in
                    ('method', 'uri', 'protocol', 'remote_addr', 'remote_port', 'server_addr', 'server_port')) +
            headers('headers') + field(decoded['body']))
    if request_prefix:
        return request
    return request + struct.pack('>I', status) + field(decoded['response_protocol']) + headers('response_headers') + field(decoded['response_body'])


def observe(raw, count):
    """Structural completeness only; neither successful behavior nor equivalence."""
    rows = raw.decode('utf-8', errors='replace').splitlines()
    result = []
    for ordinal in range(count):
        phase_rows = [line.split('\t') for line in rows
                      if line.startswith('PHASE\t' + str(ordinal) + '\t') and len(line.split('\t')) >= 5]
        phases = [row[3] for row in phase_rows]
        starts = [line.split('\t')[2] for line in rows if line.startswith('TX\t' + str(ordinal) + '\t')]
        ends = [line.split('\t')[2] for line in rows if line.startswith('END\t' + str(ordinal) + '\t')]
        complete = (phases == PHASES and len(starts) == 1 and ends == starts
                    and all(row[2] == starts[0] for row in phase_rows))
        result.append({'ordinal': ordinal, 'phases': phases,
                       'transaction_ids': starts, 'raw_lifecycle_complete': complete,
                       'compatibility': 'held', 'expectations': 'held'})
    return result


def recommended_profile(profile):
    """Recognize only the documented fixed recommended startup graph, not arbitrary includes."""
    from identity_manifest import DIRECTIVES
    from profile import RULES
    expected = [f'Include {RECOMMENDED}', f'Include {CRS}/crs-setup.conf.example']
    expected += [f'Include {CRS}/rules/{name}' for name in RULES]
    return profile.read_text().splitlines() == expected + list(DIRECTIVES)



CONFIG_KEYS = {'rule_engine_mode', 'request_body_access', 'response_body_access', 'request_body_limit',
               'request_body_no_files_limit', 'response_body_limit', 'json_depth_limit',
               'arguments_limit', 'pcre_match_limit'}
TX_KEYS = {'crs_setup_version', 'blocking_paranoia_level', 'detection_paranoia_level',
           'inbound_anomaly_score_threshold', 'outbound_anomaly_score_threshold',
           'sampling_percentage', 'inbound_anomaly_score', 'outbound_anomaly_score'}


def effective_readbacks(raw, transactions):
    """Validate finite public readbacks, not engine equality or complete effective scope."""
    config, values = {}, [{} for _ in transactions]
    try:
        for row in raw.decode('ascii').splitlines():
            fields = row.split('\t')
            if fields[0] == 'CONFIG':
                _, name, value = fields
                if name not in CONFIG_KEYS or name in config or not re.fullmatch(r'[0-9]+|unset', value):
                    raise ValueError('invalid or duplicate CONFIG')
                config[name] = value
            elif fields[0] == 'TX_VALUE':
                _, ordinal, token, name, value = fields
                if not re.fullmatch(r'0|[1-9][0-9]*', ordinal):
                    raise ValueError('invalid TX_VALUE ordinal')
                index = int(ordinal)
                if index >= len(values) or transactions[index]['transaction_ids'] != [token]:
                    raise ValueError('unassociated TX_VALUE')
                if name not in TX_KEYS or name in values[index] or not re.fullmatch(r'-|(?:[0-9a-f]{2})*', value):
                    raise ValueError('invalid or duplicate TX_VALUE')
                values[index][name] = None if value == '-' else value
        if set(config) != CONFIG_KEYS or any(set(value) != TX_KEYS for value in values):
            raise ValueError('incomplete effective readbacks')
        return {'status': 'observed', 'configuration': config, 'tx_hex': values,
                'scope': 'nine public settings and eight final TX members only; unset is not an effective default'}
    except (ValueError, UnicodeError) as error:
        return {'status': 'held', 'reason': str(error), 'configuration': config, 'tx_hex': values}


def sources(profile, full_crs, recommended=False, materialized_host=False):
    paths = [profile]
    if recommended:
        paths.append(RECOMMENDED)
    if full_crs:
        rules = sorted((CRS / 'rules').glob('*.conf'))
        if len(rules) != 27:
            raise ValueError('expected exactly 27 official CRS rule files')
        expected = ([f'Include {RECOMMENDED}'] if recommended else []) + [f'Include {CRS}/crs-setup.conf.example'] + [f'Include {p}' for p in rules]
        actual = [line for line in profile.read_text().splitlines() if line.startswith('Include ')]
        if actual != expected and not materialized_host:
            raise ValueError('profile does not include the complete unaltered ordered graph')
        paths += [CRS / 'crs-setup.conf.example', *rules, *sorted((CRS / 'rules').glob('*.data'))]
    if recommended:
        paths.append(RECOMMENDED.parent / 'unicode.mapping')
    return [{'path': str(p.resolve()), 'sha256': digest(p.read_bytes()), 'size': p.stat().st_size,
             'role': 'auxiliary' if p.suffix == '.data' or p.name == 'unicode.mapping' else 'configuration'}
            for p in paths]


def rust_read_receipts(raw, snapshots, full_crs):
    """Validate loader-provided byte receipts; snapshots alone are not read proof."""
    expected = {row['path']: row for row in snapshots}
    observed = []
    errors = []
    for line in raw.splitlines():
        if not line.startswith(b'SOURCE\t'):
            continue
        try:
            _, index, path, size, fnv = line.split(b'\t')
            path = bytes.fromhex(path.decode('ascii')).decode('utf-8')
            row = expected[path]
            content = Path(path).read_bytes()
            checksum = 0xcbf29ce484222325
            for byte in content:
                checksum = ((checksum ^ byte) * 0x100000001b3) & ((1 << 64) - 1)
            if (int(index) != len(observed) or int(size) != len(content) or
                    int(fnv, 16) != checksum or digest(content) != row['sha256']):
                raise ValueError('receipt/content mismatch')
            observed.append(path)
        except (ValueError, KeyError, OSError, UnicodeError) as error:
            errors.append(str(error))
    required = [row['path'] for row in snapshots if row.get('role', 'configuration') == 'configuration' and not row['path'].endswith('.data')]
    if full_crs and observed[:len(required)] != required:
        # Data-file reads may occur between rule-file reads; preserve their order
        # while checking the official declaration sequence separately.
        if [path for path in observed if path in required] != required:
            errors.append('complete ordered CRS graph read receipts missing')
    if not observed:
        errors.append('no loader read receipts')
    return {'status': 'observed' if not errors else 'held', 'paths': observed, 'errors': errors}


def execute(raw, output, rust, native, profile=None, host_receipt=None):
    """Run both fixed public clients on identical explicit records, preserving raw I/O."""
    output = Path(output)
    output.mkdir(parents=True, exist_ok=False)
    (output / 'records.json').write_bytes(raw)
    profile = Path(profile) if profile else HERE / 'fixed-startup-profile.conf'
    recommended = recommended_profile(profile)
    full_crs = recommended or profile.resolve() == (HERE / 'fixed-startup-profile.conf').resolve()
    # Host materialization provenance is not evidence that this invocation
    # read those files. Keep it as a separate, byte-bound recognition fact.
    host_profile = {'status': 'held', 'reason': 'no materialization receipt'}
    materialized_host_profile = False
    if host_receipt is not None:
        receipt_raw = Path(host_receipt).read_bytes()
        receipt = json.loads(receipt_raw)
        effective_sha = digest(profile.read_bytes())
        if (not isinstance(receipt, dict) or receipt.get('status') != 'materialized'
                or receipt.get('effective_profile_path') != str(profile.resolve())
                or receipt.get('effective_profile_sha256') != effective_sha):
            raise ValueError('host receipt does not bind the supplied effective profile')
        sources_in_receipt = receipt.get('ordered_configuration_sources')
        materialization = receipt.get('materialization_receipt', {})
        if (not isinstance(sources_in_receipt, list) or not sources_in_receipt
                or materialization.get('status') != 'materialized'
                or materialization.get('errors') != []):
            raise ValueError('host receipt lacks successful ordered source materialization')
        host_profile = {'status': 'observed', 'effective_profile_sha256': effective_sha,
                        'source_count': len(sources_in_receipt),
                        'tree_fingerprint': receipt.get('tree_fingerprint'),
                        'provenance_only': True}
        # Recognize only the actual complete original CRS graph, with identity
        # matching the receipt. This does not assert those bytes were read.
        # A host profile is identified by the pinned producer's actual entry
        # point, not by a suggestive Include basename in arbitrary input.
        # The receipt's ordered source identities are verified below.
        try:
            candidate = (sources_in_receipt[0].get('path') ==
                         '/opt/crs-reference/host/modsecurity/setup.conf')
        except (AttributeError, IndexError):
            candidate = False
        if candidate:
            source_paths = []
            identities_match = True
            for row in sources_in_receipt:
                if not isinstance(row, dict):
                    identities_match = False
                    break
                name, size, sha = row.get('path'), row.get('size'), row.get('sha256')
                if (not isinstance(name, str) or not isinstance(size, int) or isinstance(size, bool)
                        or not isinstance(sha, str) or not re.fullmatch(r'[0-9a-f]{64}', sha)):
                    identities_match = False
                    break
                source = Path(name)
                try:
                    content = source.read_bytes()
                except OSError:
                    identities_match = False
                    break
                if len(content) != size or digest(content) != sha:
                    identities_match = False
                    break
                source_paths.append(source.resolve())
            # Materialization provenance must identify the actual full graph;
            # it remains distinct from the runtime loader's SOURCE receipts.
            expected_rules = [(CRS / 'rules' / name).resolve()
                              for name in __import__('profile').RULES]
            expected_sources = [profile.resolve(), RECOMMENDED.resolve(),
                                (CRS / 'crs-setup.conf.example').resolve(), *expected_rules]
            # The original host materializer expands the captured host entry
            # point, so its effective profile is not the generated direct-
            # Include profile above. Recognize it from the verified ordered
            # materialization graph: all CRS rules, exactly in canonical order.
            materialized_rule_paths = [path for path in source_paths
                                       if path.parent == (CRS / 'rules').resolve()]
            host_graph = (source_paths and source_paths[0] ==
                          Path('/opt/crs-reference/host/modsecurity/setup.conf').resolve()
                          and materialized_rule_paths == expected_rules)
            if identities_match and (source_paths == expected_sources or host_graph):
                host_profile['full_original_profile_candidate'] = True
                host_profile['classification'] = 'full_original_host_profile'
                full_crs = True
                materialized_host_profile = host_graph
            else:
                host_profile['reason'] = 'receipt source identity/order is not the full original graph'
    before = sources(profile, full_crs, recommended, materialized_host_profile)
    (output / 'profile.conf').write_bytes(profile.read_bytes())
    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise ValueError('duplicate JSON key: ' + key)
            result[key] = value
        return result
    document = json.loads(raw, object_pairs_hook=unique)
    if not isinstance(document, list) or len(document) > 10000:
        raise ValueError('record document must be a list, max 10000')
    frames, records = [], []
    prefix_frames, response_frames = [], []
    for ordinal, record in enumerate(document):
        try:
            frame = encode(record)
            prefix = record.get('request_prefix', False)
            records.append({'source_ordinal': ordinal, 'identity': record['identity'],
                            'execution_ordinal': None, 'dispatch': 'ready',
                            'request_prefix': prefix, 'expectations': 'held', 'compatibility': 'held'})
            (prefix_frames if prefix else response_frames).append((ordinal, frame))
        except ValueError as error:
            records.append({'source_ordinal': ordinal, 'dispatch': 'held', 'reason': str(error),
                            'expectations': 'held', 'compatibility': 'held'})
    execution_frames = sorted(prefix_frames + response_frames)
    frames = [item[1] for item in execution_frames]
    for execution_ordinal, (source_ordinal, _) in enumerate(execution_frames):
        records[source_ordinal]['execution_ordinal'] = execution_ordinal
    # Public wire protocols are batch-wide. Run each representability class
    # separately, then restore observations to stable source/execution indices.
    batches = [('request_prefix', prefix_frames, b'MEX2'),
               ('full_response', response_frames, b'MEX1')]
    transport = b''.join(
        magic + struct.pack('>I', len(items)) + b''.join(item[1] for item in items)
        for _, items, magic in batches if items)
    (output / 'input.mex1').write_bytes(transport)
    clients = {}
    for name, client in [('rust', rust), ('native', native)]:
        argv = [str(Path(client).resolve()), str(profile.resolve())]
        if not frames:
            clients[name] = {'dispatch': 'held', 'reason': 'no representable explicit records'}
            continue
        stdout_parts, stderr_parts, code, state = [], [], 0, 'observed'
        offsets = {}
        for mode, items, magic in batches:
            if not items:
                continue
            batch_frame = magic + struct.pack('>I', len(items)) + b''.join(item[1] for item in items)
            offsets[mode] = [source for source, _ in items]
            try:
                process = subprocess.run(argv, input=batch_frame, capture_output=True, timeout=180, cwd=ROOT, check=False)
                stdout_parts.append((mode, process.stdout)); stderr_parts.append(process.stderr)
                code = max(code, process.returncode)
            except subprocess.TimeoutExpired as error:
                stdout_parts.append((mode, error.stdout or b'')); stderr_parts.append(error.stderr or b'')
                code, state = None, 'held_timeout'
            except OSError as error:
                stdout_parts.append((mode, b'')); stderr_parts.append(str(error).encode())
                code, state = None, 'held_launch_error'
        stdout_lines = []
        for mode, data in stdout_parts:
            source_rows = offsets.get(mode, [])
            for line in data.splitlines(keepends=True):
                fields = line.split(b'\t')
                if len(fields) > 1 and fields[1].isdigit():
                    local = int(fields[1])
                    if local < len(source_rows):
                        # Client output indices are local to each protocol
                        # batch. Rebase through source identity, not by
                        # assuming prefix and full-response groups align.
                        source = source_rows[local]
                        fields[1] = str(records[source]['execution_ordinal']).encode()
                        line = b'\t'.join(fields)
                stdout_lines.append(line)
        stdout = b''.join(stdout_lines)
        stderr = b''.join(stderr_parts)
        (output / (name + '.stdout')).write_bytes(stdout)
        (output / (name + '.stderr')).write_bytes(stderr)
        clients[name] = {'dispatch': state, 'argv': argv, 'returncode': code,
                         'stdout': blob(stdout), 'stderr': blob(stderr),
                         'transactions': observe(stdout, len(frames))}
        clients[name]['effective_readbacks'] = effective_readbacks(stdout, clients[name]['transactions'])
    after = sources(profile, full_crs, recommended, materialized_host_profile)
    unchanged = before == after
    receipts = rust_read_receipts((output / 'rust.stdout').read_bytes(), before, full_crs) if frames else {'status': 'held', 'errors': ['no execution']}
    def tool(argv):
        try:
            p = subprocess.run(argv, cwd=ROOT, capture_output=True, timeout=15, check=False)
            return {'argv': argv, 'returncode': p.returncode, 'stdout': p.stdout.decode(errors='replace'),
                    'stderr': p.stderr.decode(errors='replace')}
        except (OSError, subprocess.TimeoutExpired) as error:
            return {'argv': argv, 'held': str(error)}
    environment = {'python': platform.python_version(), 'system': platform.system(),
                   'machine': platform.machine(),
                   'tools': [tool(a) for a in [['rustc', '-Vv'], ['cargo', '-V'], ['c++', '--version'],
                        ['pkg-config', '--modversion', 'modsecurity'],
                        ['pkg-config', '--cflags', '--libs', 'modsecurity']]],
                   'build_configuration': 'Inherited Cargo configuration; no flag override, no environment dump'}
    report = {'schema': 'explicit-execution-v1', 'records': records, 'clients': clients,
              'environment': environment,
              'binaries': [{'producer': name, 'sha256': digest(Path(client).read_bytes()) if Path(client).is_file() else None}
                           for name, client in [('rust', rust), ('native', native)]],
              'input': blob(raw), 'transport': blob(transport), 'sources_before': before,
              'sources_after': after, 'source_snapshot_unchanged': unchanged,
              'full_crs_graph_selected': full_crs,
              'host_profile_receipt': host_profile,
              'profile_scope': 'recommended-plus-crs' if recommended else ('minimal-crs' if full_crs else 'custom'),
              'rust_read_receipts': receipts,
              'observation_limits': [
                  'Rust messages use public Debug and indexed byte projections, not native formatted log bytes',
                  'Retained Rust messages outside legacy message/context view lack public per-entry transaction/phase association',
                  'Request URI/headers are preattached in Rust; native processURI/addRequestHeader occur after connection',
                  'Host runs every phase once despite earlier interventions/errors; supplied response is never rewritten',
                  'Native intervention() is called after every phase and may consume pending intervention; raw fields retained'], 'native_read_receipts': 'held: public loader supplies no read receipts',
              'upstream_semantics': 'held: no HTTP server, reflect mapping or status feedback inferred',
              'comparison': 'held: raw observation is not compatibility',
              'audit_sink': 'held: callback and retained messages only, no audit sink equivalence',
              'source_sha': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
              'client_sources': [ {'path': str(p.relative_to(ROOT)), 'sha256': digest(p.read_bytes())}
                  for p in [HERE / 'explicit_native.cpp', ROOT / 'verification/unit-replay/src/bin/modsec-explicit-execution.rs', Path(__file__).resolve()]]}
    for record in records:
        if record['dispatch'] == 'ready':
            index = record['execution_ordinal']
            complete = unchanged and receipts['status'] == 'observed' and all(
                c.get('returncode') == 0 and c.get('transactions', [{}] * (index+1))[index].get('raw_lifecycle_complete')
                for c in clients.values())
            record['dispatch'] = 'observed' if complete else 'held_incomplete_execution'
    (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('records', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--rust', required=True, type=Path)
    parser.add_argument('--native', required=True, type=Path)
    parser.add_argument('--profile', type=Path)
    parser.add_argument('--host-receipt', type=Path)
    args = parser.parse_args()
    report = execute(args.records.read_bytes(), args.output, args.rust, args.native, args.profile, args.host_receipt)
    print(json.dumps({'report': str(args.output / 'report.json'), 'records': report['records']}))


if __name__ == '__main__':
    main()
