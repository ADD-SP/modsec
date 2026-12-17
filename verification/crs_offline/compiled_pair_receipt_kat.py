#!/usr/bin/env python3
"""Scratch-only fixed retained-fruit participating-design KAT.
Run from the authorized project checkout: python3 /tmp/compiled_pair_kat.py
No CLI, alternate engine inputs, inventory files, or official test data are read.
"""
import copy
import hashlib
import json
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile

ROOT = Path.cwd()
FIXTURE = ROOT / 'verification/crs_offline/fixtures/retained-fruit'
sys.path.insert(0, str(ROOT / 'verification/crs_offline'))
from producer_conversion import (convert_native, convert_rust,
                                 bind_measured_rust_receipts)
from paired_report import paired_report


def require(value, reason):
    if not value:
        raise ValueError(reason)


def run(argv, **kwargs):
    result = subprocess.run(argv, capture_output=True, **kwargs)
    require(result.returncode == 0, f'{argv[0]} failed: {result.stderr.decode()[-1500:]}')
    return result.stdout


def convert(nraw, rraw, receipt_stderr, source, rules):
    # Receipt is emitted on stderr, separate from the stdout stage grammar.
    records = rraw.splitlines(keepends=True)
    receipt_lines = receipt_stderr.splitlines(keepends=True)
    require(len(receipt_lines) == 1 and receipt_lines[0].startswith('RUST_RECEIPTS_V1\t')
            and receipt_lines[0].endswith('\n'), 'one complete stderr receipt required')
    bundle = json.loads(receipt_lines[0].split('\t', 1)[1])
    native = convert_native(nraw, source)
    rust = bind_measured_rust_receipts(convert_rust(rraw, source),
                                      bundle, rules)
    # The native adapter currently projects away request fields. Check them
    # directly against the two predeclared fixed inputs, not an inventory.
    tx = [r.split('\t') for r in nraw.splitlines() if r.startswith('TX\t')]
    require(len(tx) == 2, 'native transaction count')
    for i, uri in enumerate((b'/fruit', b'/vegetable')):
        require(tx[i][1:3] == [str(i), '0'] and
                tx[i][4:] == [uri.hex(), b'GET'.hex(), b'1.1'.hex()],
                'native fixed request/order/load mismatch')
    rt = [r.split('\t') for r in records if r.startswith('TX\t')]
    require(len(rt) == 2, 'Rust transaction count')
    for i, uri in enumerate((b'/fruit', b'/vegetable')):
        require(rt[i][1:3] == [str(i), 'rust.observer_transaction_id'] and
                rt[i][4].rstrip('\n') == uri.hex(), 'Rust fixed URI/order mismatch')
    validate(native, rust, source, rules)
    return native, rust, bundle


def validate(native, rust, source, rules):
    for producer, rows in (('native', native), ('rust', rust)):
        require(len(rows) == 2, 'two stage observations required')
        ids = [r.get('producer_transaction_id') for r in rows]
        require(all(isinstance(x, str) and x for x in ids) and len(set(ids)) == 2,
                'unique actual transaction IDs required')
        for i, row in enumerate(rows):
            require(all(row.get(k) == v for k, v in source.items()) and
                    row.get('stage_ordinal') == i and row.get('producer') == producer,
                    'source/stage/producer identity mismatch')
            require(row.get('logging_completed') is True and
                    row.get('stored_channel_observed') is True and
                    row.get('native_stage_boundary') is True, 'missing completion evidence')
            require(str(row.get('producer_load_instance')) == '0', 'wrong load ordinal')
            if producer == 'native':
                require(row.get('producer_load_input_hex') == rules.hex(), 'native load bytes mismatch')
                messages = row.get('stored_messages')
                txkey = 'transaction_id_hex'
            else:
                receipt = row.get('rust_receipt', {})
                require(receipt.get('association') == 'measured-observer-and-load-bytes' and
                        receipt.get('load_input_hex') == rules.hex() and
                        receipt.get('load_instance_id') == '0' and
                        receipt.get('transaction_id') == ids[i], 'detached Rust load/transaction')
                messages = row.get('retained_v1_observations')
                require(row.get('retained_v1_observations_available') is True,
                        'Rust retained evidence missing')
                txkey = 'transaction_id'
            require(isinstance(messages, list), 'retained evidence missing')
            require([m.get('position') for m in messages] == list(range(len(messages))) and
                    [m.get('rule_id') for m in messages] == row.get('actual_ordered_ids'),
                    'ordered retained ID/evidence mismatch')
            require(all(m.get(txkey) == ids[i] and m.get('phase') == 1 for m in messages),
                    'message sibling/phase association mismatch')
    # Narrow known-answer assertion, NOT an official inventory expectation.
    require([r['actual_ordered_ids'] for r in native] == [[73021, 73022], []] and
            [r['actual_ordered_ids'] for r in rust] == [[73021, 73022], []], 'fixed observed IDs changed')


def compare(native, rust):
    # Expose unavailable vs absent optional vs available empty without coercion.
    diffs = []
    for i, (nrow, rrow) in enumerate(zip(native, rust)):
        nm = nrow['stored_messages']; rm = rrow['retained_v1_observations']
        if nrow['actual_ordered_ids'] != rrow['actual_ordered_ids']:
            diffs.append([i, 'ordered_ids'])
        for pos, (n, r) in enumerate(zip(nm, rm)):
            for nk, rk in (('message_hex', 'message_hex'), ('data_hex', 'logdata_hex'),
                           ('tags_hex', 'tags_hex')):
                # A missing key is itself different from a present null/empty.
                if (nk in n, n.get(nk)) != (rk in r, r.get(rk)):
                    diffs.append([i, pos, nk, {'present': nk in n, 'value': n.get(nk)},
                                  {'present': rk in r, 'value': r.get(rk)}])
    return diffs


def reject(label, fn):
    try:
        fn()
    except ValueError:
        return label
    raise AssertionError(f'negative control accepted: {label}')


def main():
    rules = (FIXTURE / 'fruit.conf').read_bytes()
    stdin = (FIXTURE / 'rust-input.txt').read_bytes()
    # This checks the existing fixed input, never constructs modified input.
    expected = (b'RULES\t' + rules.hex().encode() + b'\n'
                b'STAGE\t0\t474554\t2f6672756974\t485454502f312e31\n'
                b'STAGE\t1\t474554\t2f766567657461626c65\t485454502f312e31\n')
    require(stdin == expected, 'fixed checked-in stdin differs')
    source = {'path': 'fruit.conf', 'sha256': hashlib.sha256(rules).hexdigest(), 'ordinal': 0}
    revision = run(['git', 'rev-parse', 'HEAD']).decode().strip()
    flags = shlex.split(run(['pkg-config', '--cflags', '--libs', 'modsecurity']).decode())
    with tempfile.TemporaryDirectory(prefix='fixed-fruit-kat-') as temp:
        binary = str(Path(temp) / 'native')
        run(['c++', '-std=c++17', str(FIXTURE / 'client.cpp'), '-o', binary, *flags])
        nraw = run([binary], cwd=FIXTURE).decode()
        run(['cargo', 'build', '-p', 'modsec-unit-replay', '--locked'])
        result = subprocess.run([str(ROOT / 'target/debug/modsec-unit-replay'), '--stage',
                    '--retain-v1', '--load-receipts-v1'], input=stdin, capture_output=True)
        require(result.returncode == 0, 'fixed Rust producer failed')
        rraw, receipt_stderr = result.stdout.decode(), result.stderr.decode()
    n, r, bundle = convert(nraw, rraw, receipt_stderr, source, rules)
    require(n[0]['stored_messages'][0]['tags_hex'] == [b'fruit'.hex()] * 2 and
            r[0]['retained_v1_observations'][0]['tags_hex'] == [b'fruit'.hex()] * 2,
            'repeated tag observation')
    require(n[0]['stored_messages'][1]['message_hex'] == '' and
            r[0]['retained_v1_observations'][1]['message_hex'] is None,
            'empty native vs absent Rust must remain distinct')
    negatives = []
    for name, edit in [
        ('swap observed Rust TX identities', lambda a,b: [b[i].update(producer_transaction_id=b[1-i]['rust_receipt']['transaction_id']) for i in range(2)]),
        ('duplicate native TX', lambda a,b: a[1].update(producer_transaction_id=a[0]['producer_transaction_id'])),
        ('wrong source digest', lambda a,b: a[0].update(sha256='0'*64)),
        ('wrong load ordinal', lambda a,b: a[0].update(producer_load_instance='1')),
        ('changed native load bytes', lambda a,b: a[0].update(producer_load_input_hex='')),
        ('missing logging evidence', lambda a,b: b[1].pop('logging_completed')),
        ('missing message evidence', lambda a,b: a[0]['stored_messages'].pop()),
        ('changed retained ID', lambda a,b: b[0]['retained_v1_observations'][0].update(rule_id=73022)),
        ('detached sibling message', lambda a,b: a[0]['stored_messages'][0].update(transaction_id_hex=a[1]['producer_transaction_id'])),
    ]:
        a, b = copy.deepcopy(n), copy.deepcopy(r)
        edit(a,b)
        negatives.append(reject(name, lambda: validate(a,b,source,rules)))
    swapped = copy.deepcopy(bundle)
    swapped['transactions'][0]['transaction_id'], swapped['transactions'][1]['transaction_id'] = (
        swapped['transactions'][1]['transaction_id'], swapped['transactions'][0]['transaction_id'])
    negatives.append(reject('swapped receipt identities', lambda:
        bind_measured_rust_receipts(r, swapped, rules)))
    original = compare(n,r)
    for name, field, value in [('changed tag order/value', 'tags_hex', [b'fruit'.hex(), b'apple'.hex()]),
                               ('empty vs absent message', 'message_hex', ''),
                               ('absent vs empty logdata', 'logdata_hex', '')]:
        b = copy.deepcopy(r)
        b[0]['retained_v1_observations'][1 if field == 'message_hex' else 0][field] = value
        require(compare(n,b) != original, f'comparison failed to detect {name}')
        negatives.append(name)
    # No independently supplied inventory/startup/profile/expectation evidence.
    official = paired_report({}, n, r)
    require(official['run_status'] == 'incomplete' and not official['rows'], 'official gate weakened')
    print(json.dumps({'revision': revision, 'scope': 'fixed synthetic participating-design only',
        'build': ['c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity)',
                  'cargo build -p modsec-unit-replay --locked'],
        'ordered_ids_each': [[73021,73022], []], 'strict_negative_controls_passed': negatives,
        'raw_field_differences': original, 'official_run_status': official['run_status'],
        'limits': ['No independent inventory/startup/profile/expectation links',
                   'No authentication, official suite, engine compatibility or acceptance claim',
                   'Native strings do not establish optional action presence',
                   'No formatting, Clippy, workspace or independent validation run']}, indent=2))

if __name__ == '__main__':
    main()
