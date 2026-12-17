"""Closed ordinary fruit protocol. No batch identities or corpus admission claims."""
import copy
import hashlib
import json
from pathlib import Path
from stage_projection import project_pair

ROOT = Path(__file__).resolve().parent
CLIENT = ROOT / 'ordinary-labels'
SCHEMA = 'ordinary-fixed-fruit/v1'
ORIGIN = 'd51f6b1e69ef31fa880991cc476f0ba2b0d32a51'
RULES = b'''SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:6501,phase:1,pass,log,msg:'fruit method',logdata:'method-data',tag:'fruit:synthetic',tag:'fruit:ordered'"
'''
TRANSACTIONS = [dict(ordinal=i, method=m, uri='/fruit/item', headers=[['X-Fruit', f]])
                for i, (m, f) in enumerate([('GET', 'pear'), ('POST', 'pear'), ('GET', 'pear'), ('GET', 'apple')])]
FIELDS = ['message_count', 'messages', 'native_phase_return', 'rust_result', 'outcome', 'host_effect', 'status']

def exact(a, b):
    """JSON-type-sensitive equality (bool is not an ordinal or message count)."""
    return json.dumps(a, sort_keys=True) == json.dumps(b, sort_keys=True)

def digest(data):
    return hashlib.sha256(data).hexdigest()

def file_digest(path):
    return digest(Path(path).read_bytes())

def source(side):
    return CLIENT / ('fixed_native.cpp' if side == 'native' else 'src/fixed.rs')

def inventory():
    return dict(schema=SCHEMA, origin=ORIGIN, rule_bytes_hex=RULES.hex(),
                rule_sha256=digest(RULES), transactions=copy.deepcopy(TRANSACTIONS),
                expected={'message_counts': [0, 1, 0, 0]})

def declarations():
    return dict(schema=SCHEMA, configuration={'rules_sha256': digest(RULES)},
                initial_state='one fresh ruleset; independent fresh transaction per ordinal',
                transaction_order=copy.deepcopy(TRANSACTIONS), phase_order=['request_headers'],
                producer_sources={s: file_digest(source(s)) for s in ('native', 'rust')})

def parse(side, stdout):
    """Parse raw output, including all observed messages, without expected labels."""
    lines = stdout.splitlines()
    if not lines or lines.pop(0) != 'READ\t' + RULES.hex():
        raise ValueError('read_binding_mismatch')
    version = None
    if side == 'native':
        if not lines or not lines[0].startswith('VERSION\t'):
            raise ValueError('runtime_version_missing')
        version = lines.pop(0).split('\t', 1)[1]
        # Bind the complete release token while permitting the platform suffix
        # returned by whoAmI (e.g. "ModSecurity v3.0.17 (Linux)").
        if not version.startswith('ModSecurity v3.0.17 (') or not version.endswith(')'):
            raise ValueError('runtime_version_mismatch')
    if not lines or lines.pop(0) != 'LOAD\taccepted':
        raise ValueError('load_not_observed')
    stages = []
    for tx in TRANSACTIONS:
        if not lines:
            raise ValueError('transaction_missing')
        fields = lines.pop(0).split('\t')
        i = tx['ordinal']
        if len(fields) != 6 or fields[:4] != ['TX', str(i), tx['method'], tx['headers'][0][1]]:
            raise ValueError('transaction_occurrence_mismatch')
        stage = dict(stage='request_headers', transaction=str(i), message_count=int(fields[5]), messages=[])
        if stage['message_count'] < 0:
            raise ValueError('negative_message_count')
        if side == 'native':
            tokens = fields[4].split(',')
            if not 1 <= len(tokens) <= 4:
                raise ValueError('native_call_record_malformed')
            calls = [int(x) for x in tokens]
            if min(calls) < 0:
                raise ValueError('native_call_failure')
            call_names = ('connection', 'uri', 'header', 'request_headers')
            observed = dict(zip(call_names, calls))
            stage['native_phase_return'] = observed.get('request_headers')
            stage['calls'] = observed
        else:
            stage['rust_result'] = None if fields[4] == '-' else fields[4]
            if fields[4] != '-' and not fields[4].startswith('Ok('):
                raise ValueError('rust_call_failure')
            # The only debug result interpreted in this closed consumer.
            if fields[4] == 'Ok(Continue)':
                stage['outcome'] = 'Continue'
        for _ in range(stage['message_count']):
            if not lines:
                raise ValueError('message_missing')
            msg = lines.pop(0).split('\t')
            if len(msg) != 6 or msg[:2] != ['MSG', str(i)]:
                raise ValueError('message_occurrence_mismatch')
            stage['messages'].append(dict(rule_id=int(msg[2]),
                message=bytes.fromhex(msg[3]).decode(), logdata=bytes.fromhex(msg[4]).decode(),
                tags=[bytes.fromhex(x).decode() for x in msg[5].split(',')] if msg[5] else []))
        stages.append(stage)
    if lines:
        raise ValueError('extra_output')
    return stages, version

def envelope(side, completed, binary, library=None):
    stages, version = parse(side, completed.stdout)
    row = dict(schema=SCHEMA, side=side, declaration=declarations(), input=inventory(),
        source_sha256=file_digest(source(side)), lock_sha256=file_digest(ROOT.parents[1] / 'Cargo.lock'),
        binary_path=str(Path(binary).resolve()), binary_sha256=file_digest(binary),
        stdout=completed.stdout, stderr=completed.stderr, returncode=completed.returncode,
        stages=stages, runtime_version=version,
        assertions={'expected_message_counts': [0, 1, 0, 0]})
    if library:
        row['library_path'] = str(Path(library).resolve())
        row['library_sha256'] = file_digest(library)
    return row

def validate(side, row, inv, decl):
    if row.get('schema') != SCHEMA or row.get('side') != side or row.get('returncode') != 0:
        raise ValueError('missing_or_failed_envelope')
    if not exact(row.get('declaration'), decl) or row.get('source_sha256') != file_digest(source(side)):
        raise ValueError('producer_source_or_declaration_mismatch')
    measured_input = {k: v for k, v in row.get('input', {}).items() if k != 'expected'}
    source_input = {k: v for k, v in inv.items() if k != 'expected'}
    if not exact(measured_input, source_input):
        raise ValueError('input_detached')
    if row.get('lock_sha256') != file_digest(ROOT.parents[1] / 'Cargo.lock'):
        raise ValueError('lock_mismatch')
    path = Path(row.get('binary_path', ''))
    if not path.is_file() or row.get('binary_sha256') != file_digest(path):
        raise ValueError('binary_mismatch')
    if side == 'native':
        # Resolve only the installed reference library, not a caller-selected library.
        lib = Path('/usr/local/lib/libmodsecurity.so.3.0.17').resolve()
        if row.get('library_path') != str(lib) or row.get('library_sha256') != file_digest(lib):
            raise ValueError('library_mismatch')
    stages, version = parse(side, row['stdout'])
    if not exact(stages, row.get('stages')) or version != row.get('runtime_version'):
        raise ValueError('raw_detached')
    return stages

def report_fixed(inv, native_rows, rust_rows, decl, *, strict):
    result = dict(mode='reporting_only', schema=SCHEMA, inventory=inv, declarations=decl,
                  native_raw=native_rows, rust_raw=rust_rows, paired_comparisons=[],
                  limitations=['fixed synthetic component only; no suite or stage credit',
                    'no native outcome, host effect, intervention or status measured',
                    'only request headers and public rule messages observed; no audit/error log equivalence',
                    'artifact hashes bind local source/runtime files, not a cryptographic execution attestation'])
    try:
        if not strict:
            raise ValueError('strict_flag_required')
        if not exact({k: v for k, v in inv.items() if k != 'expected'}, {k: v for k, v in inventory().items() if k != 'expected'}):
            raise ValueError('immutable_source_mismatch')
        if (CLIENT / 'fixtures.rules').read_bytes() != RULES or not exact(decl, declarations()):
            raise ValueError('immutable_declaration_mismatch')
        if len(native_rows) != 1 or len(rust_rows) != 1:
            raise ValueError('missing_or_duplicate_envelope')
        ns = validate('native', native_rows[0], inv, decl)
        rs = validate('rust', rust_rows[0], inv, decl)
        common = dict(suite='ordinary-fixed-fruit', revision=ORIGIN, root=str(CLIENT),
            relative_path='fixtures.rules', source_sha256=digest(RULES), ordinal=0, base='native-rust')
        native = dict(common, reliability='reliable', observation={'stages': ns}, original=native_rows[0])
        rust = dict(common, reliability='reliable', actual={'stages': rs}, original=rust_rows[0])
        for i in range(4):
            binding = dict(ordinal=0, stage='request_headers', transaction=str(i), source_index=i)
            declaration = dict(common, stage='request_headers', transaction=str(i), bindings={'native': binding, 'rust': binding})
            pair = project_pair(native, rust, declaration, FIELDS)
            # These public APIs return different kinds of values: ModSecurity's
            # integer says whether the phase call completed; Rust's Result
            # carries either an API error or a typed engine continuation. Keep
            # both observations visible, but never equate them or infer either
            # from messages, assertions, intervention, or status.
            nphase, rphase = ns[i].get('native_phase_return'), rs[i].get('rust_result')
            pair['phase_observations'] = {
                'native': {'availability': 'available' if type(nphase) is int else 'unavailable',
                           'value': nphase},
                'rust': {'availability': 'available' if type(rphase) is str else 'unavailable',
                         'value': rphase},
                'semantic_alignment': 'not_comparable_different_api_contracts'}
            result['paired_comparisons'].append(pair)
        result['assertions'] = {}
        counts = inv.get('expected', {}).get('message_counts')
        for side, stages in (('native', ns), ('rust', rs)):
            actual = [s['message_count'] for s in stages]
            result['assertions'][side] = dict(expected=counts, actual=actual,
                disposition='unavailable' if counts is None else 'pass' if counts == actual else 'fail')
        result['disposition'] = 'compared'
    except (ValueError, KeyError, TypeError, OSError) as error:
        result['disposition'] = 'invalid_binding_or_evidence'
        result['reason'] = str(error)
    return result
