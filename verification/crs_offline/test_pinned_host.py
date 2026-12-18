"""Known-answer normal, boundary and fail-closed local host controls."""
import base64
import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from pinned_host import BODY, materialize, prepare


def record(method='GET'):
    hx = lambda s: s.encode('ascii').hex()
    return {'identity': {'source': 'local-control', 'stage_ordinal': 0},
            'expectations': {'original': {'status': 599}, 'evaluation': 'held'},
            'input': {'method': hx(method), 'uri': hx('/get'), 'protocol': hx('HTTP/1.1'),
                      'remote_addr': hx('127.0.0.1'), 'remote_port': hx('12345'),
                      'server_addr': hx('127.0.0.1'), 'server_port': hx('80'),
                      'headers': [], 'body': '', 'response_status': 200,
                      'response_protocol': hx('HTTP/1.1'),
                      'response_headers': [[hx('Content-Type'), hx('text/plain')]],
                      'response_body': BODY.hex()}}


class PinnedHostTests(unittest.TestCase):
    def test_get_exact_wire_and_inserted_order(self):
        original = record()
        before = copy.deepcopy(original)
        value, receipt = materialize(original)
        self.assertEqual(original, before)
        self.assertEqual(value['expectations'], original['expectations'])
        self.assertEqual(base64.b64decode(receipt['request_wire']['base64']),
                         b'GET /get HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\n\r\n')
        self.assertEqual(base64.b64decode(receipt['response_wire']['base64']),
                         b'HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 24\r\n\r\n' + BODY)
        self.assertEqual(receipt['declared_input'], before['input'])
        self.assertEqual(receipt['effective_input'], value['input'])
        self.assertEqual(receipt['official_assertions'], 'held')

    def test_http10_keeps_original_protocol_and_connection(self):
        original = record()
        original['input']['protocol'] = b'HTTP/1.0'.hex()
        original['input']['headers'] = [[b'Connection'.hex(), b'keep-alive'.hex()]]
        effective, receipt = materialize(original)
        self.assertEqual(effective['input']['protocol'], original['input']['protocol'])
        self.assertEqual(effective['input']['headers'][0], original['input']['headers'][0])
        self.assertTrue(base64.b64decode(receipt['request_wire']['base64']).startswith(b'GET /get HTTP/1.0\r\n'))

    def test_post_no_body_recoding_and_existing_headers_preserved(self):
        original = record('POST')
        headers = [[b'host'.hex(), b'localhost'.hex()], [b'X-Local'.hex(), b'one'.hex()],
                   [b'X-Local'.hex(), b'two'.hex()], [b'Content-Length'.hex(), b'10'.hex()]]
        original['input'].update(body=b'test=value'.hex(), headers=headers)
        effective, receipt = materialize(original)
        self.assertEqual(effective['input']['headers'], headers)
        self.assertEqual(receipt['inserted_request_headers'], [])
        self.assertTrue(base64.b64decode(receipt['request_wire']['base64']).endswith(b'\r\n\r\ntest=value'))
        self.assertEqual(effective['input']['body'], original['input']['body'])

    def test_head_suppresses_body_not_representation_length(self):
        effective, receipt = materialize(record('HEAD'))
        self.assertEqual(effective['input']['response_body'], '')
        self.assertEqual(effective['input']['response_headers'][-1], [b'Content-Length'.hex(), b'24'.hex()])
        self.assertTrue(base64.b64decode(receipt['response_wire']['base64']).endswith(b'24\r\n\r\n'))

    def test_expectations_do_not_select_effective_input(self):
        original = record()
        changed = copy.deepcopy(original)
        changed['expectations'] = {'original': {'log': {'expect_ids': [999]}}}
        self.assertEqual(materialize(original)[0]['input'], materialize(changed)[0]['input'])

    def test_wrong_connection_response_and_unsupported_bytes_held(self):
        for key, value in [('remote_port', b'1'.hex()), ('protocol', b'HTTP/2.0'.hex()),
                           ('uri', b'/reflect'.hex()), ('body', b'\x00'.hex()),
                           ('response_body', b'different'.hex()), ('response_status', 201)]:
            original = record()
            original['input'][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                materialize(original)

    def test_conflicting_duplicate_and_control_headers_held(self):
        cases = [[(b'Host', b'elsewhere')], [(b'Content-Length', b'00')],
                 [(b'Host', b'localhost'), (b'host', b'localhost')],
                 [(b'Content-Length', b'0'), (b'Content-Length', b'0')],
                 [(b'Transfer-Encoding', b'chunked')], [(b'Expect', b'100-continue')],
                 [(b'Bad Name', b'ordinary')], [(b'X-Local', b'one\r\ntwo')]]
        for headers in cases:
            original = record()
            original['input']['headers'] = [[n.hex(), v.hex()] for n, v in headers]
            with self.subTest(headers=headers), self.assertRaises(ValueError):
                materialize(original)

    def test_batch_atomicity_order_and_duplicate_identity(self):
        first, second = record(), record('HEAD')
        second['identity']['stage_ordinal'] = 1
        ready, report = prepare([first, second])
        self.assertEqual([r['input']['method'] for r in ready], [b'GET'.hex(), b'HEAD'.hex()])
        self.assertEqual([r['execution_ordinal'] for r in report['receipts']], [0, 1])
        second['input']['uri'] = b'/reflect'.hex()
        ready, report = prepare([first, second])
        self.assertEqual(ready, [])
        self.assertEqual(report['dispatch'], 'held')
        self.assertEqual(report['errors'][0]['source_ordinal'], 1)
        self.assertEqual(prepare([first, first])[0], [])
        for bad in [[], {}, None]:
            with self.assertRaises(ValueError):
                prepare(bad)

    def test_cli_archives_malformed_input_without_launch(self):
        for raw in [b'[', b'[{"identity":{},"identity":{}}]', b'NaN']:
            with self.subTest(raw=raw), tempfile.TemporaryDirectory() as temp:
                root = Path(temp)
                (root / 'records.json').write_bytes(raw)
                process = subprocess.run([sys.executable, str(Path(__file__).with_name('pinned_host.py')),
                                          str(root / 'records.json'), str(root / 'out'),
                                          '--rust', '/missing-rust', '--native', '/missing-native'], capture_output=True)
                self.assertEqual(process.returncode, 0, process.stderr)
                report = json.loads((root / 'out/host-report.json').read_text())
                self.assertEqual(report['dispatch'], 'held')
                self.assertEqual((root / 'out/declared-records.json').read_bytes(), raw)
                self.assertFalse((root / 'out/execution').exists())


class PinnedHostExecutionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory(prefix='pinned-host-tests-')
        cls.native = Path(cls.tmp.name) / 'native'
        here = Path(__file__).resolve().parent
        cls.root = here.parents[1]
        flags = subprocess.check_output(['pkg-config', '--cflags', '--libs', 'modsecurity'], text=True).split()
        subprocess.run(['c++', '-std=c++17', '-Wall', '-Wextra', '-Werror', str(here / 'explicit_native.cpp'),
                        *flags, '-o', str(cls.native)], check=True, capture_output=True)
        subprocess.run(['cargo', 'build', '--locked', '-p', 'modsec-unit-replay', '--bin',
                        'modsec-explicit-execution'], cwd=cls.root, check=True, capture_output=True)
        cls.rust = cls.root / 'target/debug/modsec-explicit-execution'

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_actual_complete_graph_head_and_ordered_identity_join(self):
        originals = [record(), record('HEAD'), record('POST')]
        for i, row in enumerate(originals):
            row['identity']['stage_ordinal'] = i
        originals[2]['input']['protocol'] = b'HTTP/1.0'.hex()
        root = Path(self.tmp.name)
        source, output = root / 'ordinary.json', root / 'paired'
        source.write_text(json.dumps(originals))
        process = subprocess.run([sys.executable, str(Path(__file__).with_name('pinned_host.py')),
                                  str(source), str(output), '--rust', str(self.rust), '--native', str(self.native)],
                                 capture_output=True)
        self.assertEqual(process.returncode, 0, process.stderr)
        report = json.loads((output / 'host-report.json').read_text())
        self.assertEqual(report['dispatch'], 'observed')
        self.assertEqual(report['execution']['sources_before'], report['execution']['sources_after'])
        for receipt, original in zip(report['receipts'], originals):
            self.assertEqual(receipt['identity'], original['identity'])
            self.assertEqual(receipt['official_assertions'], 'held')
            for name in ('native', 'rust'):
                transaction = receipt['clients'][name][0]
                self.assertTrue(transaction['raw_lifecycle_complete'])
                self.assertEqual(len(transaction['transaction_ids']), 1)
        for name in ('native', 'rust'):
            self.assertEqual(len({r['clients'][name][0]['transaction_ids'][0] for r in report['receipts']}), 3)
        self.assertEqual(report['receipts'][1]['effective_input']['response_body'], '')

    def test_missing_clients_cannot_produce_observed_host_receipt(self):
        root = Path(self.tmp.name)
        source, output = root / 'failed.json', root / 'failed'
        source.write_text(json.dumps([record()]))
        process = subprocess.run([sys.executable, str(Path(__file__).with_name('pinned_host.py')),
                                  str(source), str(output), '--rust', '/missing', '--native', '/missing'], capture_output=True)
        self.assertEqual(process.returncode, 0, process.stderr)
        report = json.loads((output / 'host-report.json').read_text())
        self.assertEqual(report['dispatch'], 'held')
        self.assertNotEqual(report['receipts'][0]['dispatch'], 'observed')
        for name in ('rust', 'native'):
            transaction = report['receipts'][0]['clients'][name][0]
            self.assertEqual(transaction['transaction_ids'], [])
            self.assertFalse(transaction['raw_lifecycle_complete'])


if __name__ == '__main__':
    unittest.main()
