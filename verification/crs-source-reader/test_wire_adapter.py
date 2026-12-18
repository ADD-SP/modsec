"""Ordinary local mapping KATs and fail-closed controls; no upstream traffic."""
import copy
import json
import subprocess
import tempfile
import sys
from pathlib import Path
import unittest

from reader import ingest
from wire_adapter import bind, project
from explicit_execution import encode, execute, HERE, ROOT

SOURCE = b'''rule_id: 42
tests:
  - test_id: 1
    stages:
      - input:
          dest_addr: 127.0.0.1
          port: 80
          method: POST
          uri: /garden
          version: HTTP/1.1
          headers: {Host: localhost, Content-Type: text/plain}
          data: pear
        output: {log: {no_expect_ids: [42]}}
'''


def host(stage):
    values = project(stage)
    values.update(remote_addr=b'127.0.0.1'.hex(), remote_port=b'12345'.hex(),
                  response_status=200, response_protocol=b'HTTP/1.1'.hex(),
                  response_headers=[[b'Content-Type'.hex(), b'text/plain'.hex()]],
                  response_body=b'local ordinary response\n'.hex())
    return {'identity': copy.deepcopy(stage['identity']), 'input': values,
            'evidence': 'Explicit local host experiment, not go-ftw or /reflect semantics'}


class MappingTests(unittest.TestCase):
    def setUp(self):
        self.original = ingest(SOURCE, 'ordinary.yaml')
        self.stage = self.original['tests'][0]['stages'][0]

    def test_exact_known_answer(self):
        bindings = [host(self.stage)]
        before = copy.deepcopy((self.original, bindings))
        report, records = bind(self.original, bindings, encode)
        self.assertEqual((self.original, bindings), before)
        self.assertEqual(records[0]['input']['body'], '70656172')
        self.assertEqual(records[0]['input']['headers'],
                         [['486f7374', '6c6f63616c686f7374'],
                          ['436f6e74656e742d54797065', '746578742f706c61696e']])
        self.assertEqual(report['local_ready_count'], 1)
        self.assertEqual(report['official_execution'], 'held')
        self.assertEqual(records[0]['expectations']['original'], self.stage['expectation'])
        self.assertEqual(report['original'], self.original)
        self.assertIn(b'pear', encode(records[0]))

    def test_no_binding_or_defaults(self):
        report, records = bind(self.original, [], encode)
        self.assertEqual(records, [])
        row = report['tests'][0]['stages'][0]
        self.assertEqual(row['local_dispatch'], 'held')
        self.assertIn('host input absent', row['reason'])
        stage = ingest(SOURCE.replace(b'          data: pear\n', b''), 'empty.yaml')['tests'][0]['stages'][0]
        self.assertNotIn('body', project(stage))

    def test_conflicting_missing_malformed_backend_fields(self):
        for field, value in [('method', '474554'), ('headers', []),
                             ('remote_addr', b'192.0.2.1'.hex()), ('response_status', True),
                             ('response_body', 'f')]:
            binding = host(self.stage)
            binding['input'][field] = value
            report, records = bind(self.original, [binding], encode)
            self.assertEqual(records, [], field)
            self.assertIn('reason', report['tests'][0]['stages'][0])
        binding = host(self.stage)
        del binding['input']['response_body']
        self.assertEqual(bind(self.original, [binding], encode)[1], [])

    def test_stale_duplicate_unknown_binding_rejected(self):
        binding = host(self.stage)
        with self.assertRaisesRegex(ValueError, 'duplicate'):
            bind(self.original, [binding, binding], encode)
        binding['identity']['sha256'] = '0' * 64
        with self.assertRaisesRegex(ValueError, 'unconsumed'):
            bind(self.original, [binding], encode)
        binding = host(self.stage)
        binding['evidence'] = ''
        with self.assertRaisesRegex(ValueError, 'evidence'):
            bind(self.original, [binding], encode)

    def test_unsupported_type_unicode_hooks_not_interpreted(self):
        for replacement in [b'data: !!binary cGVhcg==', b'data: 42', 'data: caf\u00e9'.encode(),
                            b'data: "pear\\n"', b'data: pear\n          encoded_request: abc',
                            b'data: pear\n          stop_magic: true', b'data: pear\n          pre_request: echo']:
            record = ingest(SOURCE.replace(b'data: pear', replacement), 'held.yaml')
            report, records = bind(record, [], encode)
            self.assertEqual(records, [])
            self.assertEqual(report['original'], record)
            self.assertIn('reason', report['tests'][0]['stages'][0])

    def test_source_control_metadata_is_held(self):
        for raw in [SOURCE.replace(b'    stages:', b'    enabled: false\n    stages:'),
                    SOURCE.replace(b'      - input:', b'      - sleep: 1\n        input:'),
                    b'pre_request: inert\n' + SOURCE]:
            record = ingest(raw, 'controls.yaml')
            report, records = bind(record, [], encode)
            self.assertEqual(records, [])
            self.assertIn('control metadata', report['tests'][0]['stages'][0]['reason'])

    def test_ordered_test_is_atomic(self):
        raw = SOURCE + b'      - input: {method: GET}\n'
        original = ingest(raw, 'two.yaml')
        stages = original['tests'][0]['stages']
        binding = host(stages[0])
        report, records = bind(original, [binding], encode)
        self.assertEqual(records, [])
        self.assertEqual([r['local_dispatch'] for r in report['tests'][0]['stages']], ['held', 'held'])
        second = copy.deepcopy(binding)
        second['identity'] = stages[1]['identity']
        second['input']['method'] = b'GET'.hex()
        report, records = bind(original, [second, binding], encode)
        self.assertEqual([r['identity']['stage_ordinal'] for r in records], [0, 1])
        self.assertFalse(records[1]['expectations']['present'])

    def test_original_ordinary_post_request_projection(self):
        path = Path('/opt/owasp-crs-4.31.0/tests/regression/tests/REQUEST-911-METHOD-ENFORCEMENT/911100.yaml')
        original = ingest(path.read_bytes(), 'REQUEST-911-METHOD-ENFORCEMENT/911100.yaml')
        # Only the ordinary POST stage is projected. No corpus payload execution.
        stage = original['tests'][3]['stages'][0]
        self.assertEqual(project(stage)['body'], b'test=value'.hex())
        self.assertEqual(project(stage)['method'], b'POST'.hex())
        binding = host(stage)
        # Keep all originals; other tests remain held, never silently disappear.
        report, records = bind(original, [binding], encode)
        self.assertEqual(len(report['tests']), len(original['tests']))
        self.assertEqual(len(records), 1)
        self.assertEqual(records[0]['identity'], stage['identity'])
        self.assertEqual(report['official_execution'], 'held')


class PairedMappingTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory(prefix='source-wire-kat-')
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

    def test_original_post_maps_to_actual_complete_crs_transactions(self):
        path = Path('/opt/owasp-crs-4.31.0/tests/regression/tests/REQUEST-911-METHOD-ENFORCEMENT/911100.yaml')
        raw = path.read_bytes()
        original = ingest(raw, 'REQUEST-911-METHOD-ENFORCEMENT/911100.yaml')
        stage = original['tests'][3]['stages'][0]
        bindings = json.loads((Path(__file__).parent / 'fixtures/local-original-bindings.json').read_bytes())
        mapping, records = bind(original, bindings, encode)
        self.assertEqual([r['identity']['test_ordinal'] for r in records], [0, 3])
        self.assertEqual(records[0]['input']['body'], '')
        self.assertEqual(records[1]['input']['body'], b'test=value'.hex())
        out = Path(self.tmp.name) / 'original-post'
        result = execute(json.dumps(records).encode(), out, self.rust, self.native)
        self.assertEqual([r['dispatch'] for r in result['records']], ['observed', 'observed'])
        self.assertTrue(result['full_crs_graph_selected'])
        self.assertTrue(result['source_snapshot_unchanged'])
        self.assertEqual(result['rust_read_receipts']['status'], 'observed')
        for client in result['clients'].values():
            self.assertEqual(client['returncode'], 0)
            self.assertEqual(len(client['transactions']), 2)
            self.assertTrue(all(t['raw_lifecycle_complete'] for t in client['transactions']))
            self.assertEqual(len({t['transaction_ids'][0] for t in client['transactions']}), 2)
        self.assertEqual(path.read_bytes(), raw)
        self.assertEqual(mapping['official_execution'], 'held')
        self.assertEqual(result['records'][0]['expectations'], 'held')

    def test_additional_original_ordinary_methods_preserve_provenance(self):
        path = Path('/opt/owasp-crs-4.31.0/tests/regression/tests/REQUEST-911-METHOD-ENFORCEMENT/911100.yaml')
        raw = path.read_bytes()
        original = ingest(raw, 'REQUEST-911-METHOD-ENFORCEMENT/911100.yaml')
        bindings = json.loads((Path(__file__).parent / 'fixtures/local-method-provenance-bindings.json').read_bytes())
        mapping, records = bind(original, bindings, encode)
        self.assertEqual([r['identity']['test_ordinal'] for r in records], [1, 2])
        self.assertEqual([r['input']['method'] for r in records], [b'OPTIONS'.hex(), b'HEAD'.hex()])
        self.assertEqual(len(mapping['tests']), len(original['tests']))
        for ordinal in (1, 2):
            row = mapping['tests'][ordinal]['stages'][0]
            self.assertEqual(row['field_provenance']['body']['presence'], 'absent')
            self.assertEqual(row['field_provenance']['body']['local_value_origin'], 'explicit_local_binding')
            self.assertEqual(row['field_provenance']['method']['local_value_origin'], 'declared_projection')
        result = execute(json.dumps(records).encode(), Path(self.tmp.name) / 'additional-methods',
                         self.rust, self.native)
        self.assertTrue(result['source_snapshot_unchanged'])
        self.assertEqual(result['rust_read_receipts']['status'], 'observed')
        for client in result['clients'].values():
            self.assertEqual(client['returncode'], 0)
            self.assertEqual(len(client['transactions']), 2)
            self.assertTrue(all(t['raw_lifecycle_complete'] for t in client['transactions']))
        self.assertEqual(path.read_bytes(), raw)
        self.assertEqual(mapping['official_execution'], 'held')

    def test_cli_failure_archives_original_and_exact_bad_bindings(self):
        source = Path(self.tmp.name) / 'ordinary.yaml'
        bindings = Path(self.tmp.name) / 'bad.json'
        out = Path(self.tmp.name) / 'bad-output'
        source.write_bytes(SOURCE)
        bad = b'[ {"identity": 1, "identity": 2} ]'
        bindings.write_bytes(bad)
        process = subprocess.run([sys.executable, str(Path(__file__).with_name('wire_adapter.py')),
                        str(source), str(bindings), str(out), '--source-path', 'ordinary.yaml'],
                       check=False, capture_output=True)
        self.assertEqual(process.returncode, 2)
        self.assertEqual((out / 'source.yaml').read_bytes(), SOURCE)
        self.assertEqual((out / 'bindings.json').read_bytes(), bad)
        report = json.loads((out / 'mapping.json').read_bytes())
        self.assertIn('duplicate', report['reason'])
        self.assertEqual(report['local_ready_count'], 0)
        self.assertEqual(json.loads((out / 'records.json').read_bytes()), [])


if __name__ == '__main__':
    unittest.main()
