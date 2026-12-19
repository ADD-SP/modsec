"""Substantive local-only execution controls, no CRS suite traversal."""
import base64
import copy
import json
from pathlib import Path
import struct
import subprocess
import tempfile
import unittest

from explicit_execution import HERE, ROOT, PHASES, encode, execute, observe, rust_read_receipts, effective_readbacks, recommended_profile, CONFIG_KEYS, TX_KEYS

FIXTURE = HERE / 'fixtures/explicit-execution'


def ordinary():
    return json.loads((FIXTURE / 'ordinary.json').read_bytes())[0]


class EncodingTests(unittest.TestCase):
    def test_exact_octets_and_duplicate_headers(self):
        record = ordinary()
        record['input']['body'] = '00ff0d0a'
        record['input']['headers'] = [['78', '00ff'], ['78', '70656172']]
        frame = encode(record)
        self.assertIn(struct.pack('>I', 4) + b'\0\xff\r\n', frame)
        self.assertIn(struct.pack('>I', 2) + b'\0\xff', frame)
        self.assertIn(b'pear', frame)

    def test_no_guessed_response_or_unknown_fields(self):
        for field in ('response_status', 'response_protocol', 'response_headers', 'response_body'):
            record = ordinary()
            del record['input'][field]
            with self.assertRaises(ValueError):
                encode(record)
        for key, value in [('uri', '2f00'), ('protocol', b'guess'.hex()),
                           ('response_status', True), ('server_port', b'65536'.hex()),
                           ('server_addr', b'192.0.2.1'.hex()), ('body', 'f')]:
            record = ordinary()
            record['input'][key] = value
            with self.assertRaises(ValueError):
                encode(record)
        record = ordinary()
        record['input']['reflect'] = True
        with self.assertRaises(ValueError):
            encode(record)

    def test_partial_duplicate_or_unassociated_lifecycle_is_incomplete(self):
        phases = b''.join(f'PHASE\t0\tapple\t{p}\t1\n'.encode() for p in PHASES)
        raw = b'TX\t0\tapple\n' + phases + b'END\t0\tapple\n'
        self.assertTrue(observe(raw, 1)[0]['raw_lifecycle_complete'])
        for bad in [raw.replace(b'END\t0\tapple', b'END\t0\tpear'),
                    raw + phases, raw.replace(phases, b''), raw.replace(b'PHASE\t0\tapple', b'PHASE\t0\tpear')]:
            self.assertFalse(observe(bad, 1)[0]['raw_lifecycle_complete'])


    def test_effective_readback_fault_controls(self):
        config = b''.join(f'CONFIG\t{name}\t1\n'.encode() for name in sorted(CONFIG_KEYS))
        values = b''.join(f'TX_VALUE\t0\tapple\t{name}\t31\n'.encode() for name in sorted(TX_KEYS))
        transactions = [{'transaction_ids': ['apple']}]
        raw = config + values
        self.assertEqual(effective_readbacks(raw, transactions)['status'], 'observed')
        for bad in (config, values, raw + values, raw + config,
                    raw.replace(b'\tapple\t', b'\tpear\t'),
                    raw.replace(b'\t31\n', b'\t0z\n'), raw + b'CONFIG\tunknown\t1\n'):
            self.assertEqual(effective_readbacks(bad, transactions)['status'], 'held')
        empty = raw.replace(b'\t31\n', b'\t\n')
        absent = raw.replace(b'\t31\n', b'\t-\n')
        self.assertEqual(set(effective_readbacks(empty, transactions)['tx_hex'][0].values()), {''})
        self.assertEqual(set(effective_readbacks(absent, transactions)['tx_hex'][0].values()), {None})

    def test_recommended_profile_identity_order_and_tail(self):
        from identity_manifest import write_startup_profile
        from explicit_execution import CRS, RECOMMENDED, sources
        with tempfile.TemporaryDirectory() as directory:
            profile = Path(directory) / 'startup.conf'
            write_startup_profile(profile, CRS, RECOMMENDED)
            original = profile.read_text()
            self.assertTrue(recommended_profile(profile))
            inventory = sources(profile, True, True)
            self.assertEqual([r['path'] for r in inventory[:3]],
                             [str(profile.resolve()), str(RECOMMENDED), str(CRS / 'crs-setup.conf.example')])
            self.assertEqual(inventory[-1]['role'], 'auxiliary')
            rows = original.splitlines()
            rows[2], rows[3] = rows[3], rows[2]
            profile.write_text('\n'.join(rows) + '\n')
            self.assertFalse(recommended_profile(profile))
            with self.assertRaises(ValueError):
                sources(profile, True, True)
            profile.write_text(original + 'SecRuleEngine Off\n')
            self.assertFalse(recommended_profile(profile))


class ExecutionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory(prefix='explicit-execution-tests-')
        cls.native = Path(cls.tmp.name) / 'native'
        flags = subprocess.check_output(['pkg-config', '--cflags', '--libs', 'modsecurity'], text=True).split()
        subprocess.run(['c++', '-std=c++17', '-Wall', '-Wextra', '-Werror', str(HERE / 'explicit_native.cpp'),
                        *flags, '-o', str(cls.native)], check=True, capture_output=True)
        subprocess.run(['cargo', 'build', '--locked', '-p', 'modsec-unit-replay', '--bin',
                        'modsec-explicit-execution'], cwd=ROOT, check=True, capture_output=True)
        cls.rust = ROOT / 'target/debug/modsec-explicit-execution'

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def run_records(self, records, profile=None, suffix=''):
        out = Path(self.tmp.name) / (self.id().split('.')[-1] + suffix)
        raw = json.dumps(records).encode()
        result = execute(raw, out, self.rust, self.native, profile)
        self.assertEqual((out / 'records.json').read_bytes(), raw)
        return result, out

    def test_report_transport_is_exact_concatenation_and_empty_safe(self):
        first = copy.deepcopy(ordinary())
        second = copy.deepcopy(ordinary())
        second['identity'] = {'source': 'second'}
        second['request_prefix'] = True
        for field in ('response_status', 'response_protocol', 'response_headers', 'response_body'):
            second['input'].pop(field)
        result, out = self.run_records([first, second], FIXTURE / 'control.conf')
        expected = (b'MEX2' + struct.pack('>I', 1) + encode(second) +
                    b'MEX1' + struct.pack('>I', 1) + encode(first))
        self.assertEqual(base64.b64decode(result['transport']['base64']), expected)
        self.assertEqual((out / 'input.mex1').read_bytes(), expected)

        result, out = self.run_records([], FIXTURE / 'control.conf', '-empty')
        self.assertEqual(base64.b64decode(result['transport']['base64']), b'')
        self.assertEqual((out / 'input.mex1').read_bytes(), b'')

    def test_known_answer_reused_rules_independent_get_post_get(self):
        records = [copy.deepcopy(ordinary()) for _ in range(3)]
        records[1]['input']['method'] = b'POST'.hex()
        result, out = self.run_records(records, FIXTURE / 'control.conf')
        self.assertEqual([r['dispatch'] for r in result['records']], ['observed'] * 3)
        for name in ('rust', 'native'):
            client = result['clients'][name]
            self.assertEqual(client['returncode'], 0)
            self.assertEqual(len({r['transaction_ids'][0] for r in client['transactions']}), 3)
            raw = (out / (name + '.stdout')).read_bytes()
            phases = [line.split(b'\t') for line in raw.splitlines() if line.startswith(b'PHASE\t')]
            headers = [p for p in phases if p[3] == b'REQUEST_HEADERS']
            if name == 'rust':
                self.assertEqual([bytes.fromhex(p[4].decode()).decode() for p in headers],
                                 ['Ok(Continue)', 'Ok(Deny { status: 403, rule_id: 1001 })', 'Ok(Continue)'])
            else:
                self.assertEqual([(p[5], p[6]) for p in headers],
                                 [(b'0', b'200'), (b'1', b'403'), (b'0', b'200')])
            for ordinal in (0, 2):
                messages = [line.split(b'\t') for line in raw.splitlines()
                            if line.startswith(f'MESSAGE\t{ordinal}\t'.encode())]
                self.assertEqual([int(m[5]) for m in messages if m[3] == b'LOGGING'], [1002, 1003, 1004, 1005])
            self.assertIn(b'CALLBACK\t', raw)
            self.assertTrue(all(t['raw_lifecycle_complete'] for t in client['transactions']))

    def test_original_materializer_receipt_recognizes_full_profile_separately_from_reads(self):
        # Exercise the real pinned host materializer and its full ordered CRS
        # source graph, then pass its artifacts through the production consumer.
        from effective_host_profile import materialize_effective_profile
        with tempfile.TemporaryDirectory(prefix='original-host-profile-') as directory:
            root = Path(directory)
            profile_root = root / 'materialized'
            receipt = materialize_effective_profile(profile_root, Path('/opt/crs-reference'),
                                                    Path('/opt/owasp-crs-4.31.0'))
            profile = Path(receipt['effective_profile_path'])
            receipt_path = profile_root / 'effective-profile-receipt.json'
            self.assertEqual(receipt['status'], 'materialized')
            self.assertGreaterEqual(len(receipt['ordered_configuration_sources']), len(__import__('profile').RULES) + 3)
            record = ordinary()
            result = execute(json.dumps([record]).encode(), root / 'consumer',
                             self.rust, self.native, profile, receipt_path)
            recognition = result['host_profile_receipt']
            self.assertEqual(recognition['classification'], 'full_original_host_profile')
            self.assertTrue(recognition['full_original_profile_candidate'])
            self.assertTrue(recognition['provenance_only'])
            self.assertEqual(receipt['ordered_configuration_sources'][0]['path'],
                             '/opt/crs-reference/host/modsecurity/setup.conf')
            # Actual clients must produce their own observations. Provenance
            # recognition above is independent of this runtime receipt.
            self.assertEqual(result['rust_read_receipts']['status'], 'held')
            self.assertEqual(result['rust_read_receipts']['paths'],
                             [str(profile_root / 'etc/modsecurity.d/setup.conf')])
            self.assertTrue(any('complete ordered CRS graph' in error
                                for error in result['rust_read_receipts']['errors']))
            self.assertEqual(result['records'][0]['dispatch'], 'held_incomplete_execution')
            self.assertTrue(result['comparison'].startswith('held:'),
                            'raw observations are not a compatibility verdict')

    def test_actual_full_graph_ordinary_explicit_response(self):
        result, out = self.run_records([ordinary()])
        self.assertTrue(result['full_crs_graph_selected'])
        self.assertTrue(result['source_snapshot_unchanged'])
        self.assertEqual(result['rust_read_receipts']['status'], 'observed')
        self.assertEqual(rust_read_receipts(b'SOURCE\t0\t00\t0\t0', result['sources_before'], True)['status'], 'held')
        self.assertEqual(result['records'][0]['dispatch'], 'observed')
        rust = (out / 'rust.stdout').read_bytes()
        source_rows = [line for line in rust.splitlines() if line.startswith(b'SOURCE\t')]
        self.assertGreaterEqual(len(source_rows), 29)
        self.assertIn(b'LOAD\t854\t', (out / 'native.stdout').read_bytes())
        self.assertEqual(result['comparison'], 'held: raw observation is not compatibility')

    def test_recommended_full_graph_effective_startup(self):
        from identity_manifest import write_startup_profile
        from explicit_execution import CRS, RECOMMENDED
        profile = Path(self.tmp.name) / 'recommended.conf'
        write_startup_profile(profile, CRS, RECOMMENDED)
        records = [copy.deepcopy(ordinary()) for _ in range(3)]
        records[1]['input']['method'] = b'HEAD'.hex()
        result, out = self.run_records(records, profile)
        self.assertEqual(result['profile_scope'], 'recommended-plus-crs')
        self.assertTrue(result['full_crs_graph_selected'])
        self.assertEqual(result['rust_read_receipts']['status'], 'observed')
        self.assertEqual([r['dispatch'] for r in result['records']], ['observed'] * 3)
        expected = dict(rule_engine_mode='1', request_body_access='1', response_body_access='1', request_body_limit='13107200',
                        request_body_no_files_limit='131072', response_body_limit='524288',
                        json_depth_limit='512', arguments_limit='1000', pcre_match_limit='1000')
        expected_tx = dict(crs_setup_version=b'4310'.hex(), blocking_paranoia_level=b'1'.hex(),
                           detection_paranoia_level=b'1'.hex(), inbound_anomaly_score_threshold=b'5'.hex(),
                           outbound_anomaly_score_threshold=b'4'.hex(), sampling_percentage=b'100'.hex(),
                           inbound_anomaly_score=None, outbound_anomaly_score=None)
        for name in ('rust', 'native'):
            readback = result['clients'][name]['effective_readbacks']
            self.assertEqual(readback['status'], 'observed')
            self.assertEqual(readback['configuration'], expected)
            self.assertEqual(readback['tx_hex'], [expected_tx] * 3)
        self.assertIn(b'LOAD\t861\t', (out / 'native.stdout').read_bytes())

    def test_effective_readbacks_are_actual_and_preserve_empty_missing(self):
        profile = Path(self.tmp.name) / 'readback-control.conf'
        profile.write_text('SecRuleEngine On\nSecRequestBodyAccess Off\nSecResponseBodyAccess Off\n'
                           'SecRequestBodyLimit 9\nSecRequestBodyNoFilesLimit 8\nSecResponseBodyLimit 7\n'
                           'SecRequestBodyJsonDepthLimit 6\nSecArgumentsLimit 5\nSecPcreMatchLimit 4\n'
                           'SecAction "id:78901,phase:1,pass,nolog,setvar:tx.crs_setup_version=pear"\n'
                           'SecAction "id:78902,phase:1,pass,nolog,setvar:tx.sampling_percentage=%{tx.ordinary_missing}"\n')
        result, _ = self.run_records([ordinary()], profile)
        for name in ('rust', 'native'):
            readback = result['clients'][name]['effective_readbacks']
            self.assertEqual(readback['status'], 'observed')
            self.assertEqual(readback['configuration'], dict(rule_engine_mode='1', request_body_access='0', response_body_access='0',
                request_body_limit='9', request_body_no_files_limit='8', response_body_limit='7',
                json_depth_limit='6', arguments_limit='5', pcre_match_limit='4'))
            tx = readback['tx_hex'][0]
            self.assertEqual(tx['crs_setup_version'], b'pear'.hex())
            self.assertEqual(tx['sampling_percentage'], '')
            self.assertIsNone(tx['blocking_paranoia_level'])

    def test_held_record_not_silently_dropped(self):
        record = ordinary()
        del record['input']['response_status']
        result, _ = self.run_records([record, ordinary()], FIXTURE / 'control.conf')
        self.assertEqual([r['dispatch'] for r in result['records']], ['held', 'observed'])
        self.assertEqual(result['records'][1]['execution_ordinal'], 0)

    def test_mixed_response_and_prefix_batches_keep_both_source_indices(self):
        complete = copy.deepcopy(ordinary())
        prefix = copy.deepcopy(ordinary())
        prefix['identity'] = {'fixture': 'synthetic-prefix-negative-control'}
        prefix['request_prefix'] = True
        for key in ('response_status', 'response_protocol', 'response_headers', 'response_body'):
            del prefix['input'][key]
        middle_prefix = copy.deepcopy(prefix)
        middle_prefix['identity'] = {'fixture': 'interleaved-prefix-control'}
        records = [copy.deepcopy(complete), middle_prefix, copy.deepcopy(complete)]
        result, out = self.run_records(records, FIXTURE / 'control.conf')
        self.assertEqual([r['source_ordinal'] for r in result['records']], [0, 1, 2])
        self.assertEqual([r['execution_ordinal'] for r in result['records']], [0, 1, 2])
        self.assertTrue(all(r['dispatch'] in {'observed', 'held_incomplete_execution'}
                            for r in result['records']))
        for name in ('rust', 'native'):
            self.assertEqual(result['clients'][name]['returncode'], 0)
            transactions = result['clients'][name]['transactions']
            self.assertEqual([row['ordinal'] for row in transactions], [0, 1, 2])
            self.assertTrue(transactions[0]['raw_lifecycle_complete'])
            self.assertFalse(transactions[1]['raw_lifecycle_complete'])
            self.assertTrue(transactions[2]['raw_lifecycle_complete'])
            raw = (out / (name + '.stdout')).read_bytes()
            self.assertIn(b'PHASE\t0\t', raw)
            self.assertIn(b'PHASE\t1\t', raw)
            self.assertIn(b'PHASE\t2\t', raw)
        self.assertEqual(result['comparison'], 'held: raw observation is not compatibility')

    def test_launch_failure_remains_held_with_input_preserved(self):
        out = Path(self.tmp.name) / 'launch-failure'
        raw = json.dumps([ordinary()]).encode()
        result = execute(raw, out, Path(self.tmp.name) / 'absent', self.native, FIXTURE / 'control.conf')
        self.assertEqual(result['records'][0]['dispatch'], 'held_incomplete_execution')
        self.assertEqual(result['clients']['rust']['dispatch'], 'held_launch_error')
        self.assertEqual(result['rust_read_receipts']['status'], 'held')
        self.assertEqual((out / 'records.json').read_bytes(), raw)

    def test_load_failure_retains_raw_error_and_held_execution(self):
        profile = Path(self.tmp.name) / 'invalid.conf'
        profile.write_text('OrdinaryUnsupportedDirective apple\n')
        result, out = self.run_records([ordinary()], profile)
        self.assertEqual(result['records'][0]['dispatch'], 'held_incomplete_execution')
        for name in ('native', 'rust'):
            self.assertNotEqual(result['clients'][name]['returncode'], 0)
            self.assertIn(b'LOAD\t', (out / (name + '.stdout')).read_bytes())
            self.assertEqual(base64.b64decode(result['clients'][name]['stdout']['base64']),
                             (out / (name + '.stdout')).read_bytes())

    def test_native_and_rust_refuse_truncated_transport(self):
        for client in (self.native, self.rust):
            run = subprocess.run([str(client), str(FIXTURE / 'control.conf')],
                                 input=b'MEX1' + struct.pack('>I', 1), capture_output=True)
            self.assertNotEqual(run.returncode, 0)
            self.assertIn(b'ERROR', run.stderr)


if __name__ == '__main__':
    unittest.main()
