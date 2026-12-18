"""Ordinary, boundary, negative transport and source-binding controls."""
import base64
import copy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import subprocess

import transformation_execution as replay


class TransformationExecutionTests(unittest.TestCase):
    def test_conversion_known_answers(self):
        for text, expected in [('', b''), ('Pear', b'Pear'), (r'A\x42\u0043', b'ABC'),
                               (r'\u0100', b'\0'), (r'\x80', b'\x80'),
                               (r'\x4G', b'\x04'), (r'\x5cx41', b'A'),
                               ('é', 'é'.encode()), ('A\0B', b'A')]:
            self.assertEqual(replay.json2bin(text), expected)
        with self.assertRaisesRegex(ValueError, 'indeterminate'):
            replay.json2bin(r'\xGG')

    def fixture(self, case):
        raw = json.dumps([case]).encode()
        return {'source': 'transformations/local.json', 'ordinal': 0, 'case': case}, raw

    def result(self, stdout, code=0):
        return {'returncode': code, 'stdout_base64': base64.b64encode(stdout).decode(), 'stderr_base64': ''}

    def test_known_answer_actual_rust_and_native(self):
        # Real subprocesses, not mock native observations. Build paths are supplied
        # explicitly by the integration command; ordinary unit tests stay standalone.
        import os
        rust, native = os.environ.get('TRANSFORM_RUST'), os.environ.get('TRANSFORM_NATIVE')
        if not rust or not native:
            self.skipTest('set TRANSFORM_RUST and TRANSFORM_NATIVE for actual client KAT')
        for name, text, expected in [('lowercase', 'Pear', 'pear'), ('trim', '  Pear ', 'Pear'),
                                     ('hexEncode', 'Pear', '50656172'), ('base64Encode', 'Pear', 'UGVhcg=='),
                                     ('length', '', '0'), ('lowercase', '', ''),
                                     ('trimLeft', '\tPear \n', 'Pear \n'),
                                     ('hexDecode', '50656172', 'Pear'),
                                     ('compressWhitespace', 'Pear\t Apple', 'Pear Apple'),
                                     ('phpArgsNames', 'Pear.Apple', 'Pear.Apple'),
                                     ('unknown', 'Pear', 'Pear'),
                                     ('lowercase', r'P\x00E\x80R', r'p\x00e\x80r')]:
            case = {'type': 'tfn', 'name': name, 'input': text, 'output': expected, 'ret': 0}
            row, raw = self.fixture(case)
            result = replay.execute(row, raw, [rust], [native])
            self.assertEqual(result['execution_state'], 'executed')
            self.assertTrue(result['compatible'])
            for side in ('rust', 'native'):
                self.assertEqual(result[side]['output_assertion'], 'pass')
            self.assertIsNone(result['component_return'])

    def test_held_is_never_dispatched(self):
        for name, text in [('bad\tname', 'Pear'), ('bad\nname', 'Pear'), ('lowercase', r'\xGG')]:
            row, raw = self.fixture({'type': 'tfn', 'name': name, 'input': text, 'output': ''})
            result = replay.execute(row, raw, [], [], lambda *_: self.fail('held case dispatched'))
            self.assertEqual(result['execution_state'], 'held')
            self.assertIsNone(result['compatible'])

    def test_no_name_or_ascii_input_policy_and_exact_wire_bytes(self):
        for name in ('normalisePath', 'phpArgsNames', 'unknown'):
            row, raw = self.fixture({'type': 'tfn', 'name': name,
                                     'input': r'P\x00E\x80R', 'output': ''})
            requests = []
            def call(argv, request):
                requests.append(request)
                return self.result(b'invalid_hex\n')
            result = replay.execute(row, raw, ['rust'], ['native'], call)
            self.assertEqual(len(requests), 2)
            self.assertEqual(requests[0], f'factory-transform-{name}\t5000458052\n'.encode())
            self.assertEqual(result['input_hex'], '5000458052')
            self.assertIsNone(result['compatible'])

    def test_conversion_failure_keeps_both_field_classifications(self):
        row, raw = self.fixture({'type': 'tfn', 'name': 'lowercase',
                                 'input': r'\xGG', 'output': 'pear'})
        result = replay.execute(row, raw, [], [], lambda *_: self.fail('dispatched'))
        self.assertEqual(result['expected_output_hex'], b'pear'.hex())
        self.assertEqual(result['conversion_assertions']['output'], 'defined')
        self.assertIn('indeterminate', result['conversion_assertions']['input'])
        self.assertEqual(result['execution_state'], 'held')
        self.assertIsNone(result['compatible'])

    def test_original_indeterminate_conversion_retains_both_failures(self):
        path = Path(__file__).resolve().parents[1] / 'gaps/UNIT-RESIDUAL-ADAPTATION-001/indeterminate-original.json'
        original = json.loads(path.read_bytes())
        row = dict(source=original['source'], ordinal=original['position'], case=original['case'])
        raw = (Path('/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests') / original['source']).read_bytes()
        self.assertEqual(replay.digest(raw), original['source_sha256'])
        self.assertEqual(json.loads(raw)[original['position']], row['case'])
        observed = replay.execute(row, raw, [], [], lambda *_: self.fail('indeterminate original dispatched'))
        self.assertEqual(observed['execution_state'], 'held')
        self.assertIsNone(observed['input_hex'])
        self.assertIsNone(observed['expected_output_hex'])
        for field in ('input', 'output'):
            self.assertIn('indeterminate', observed['conversion_assertions'][field])
        self.assertIsNone(observed['native'])
        self.assertIsNone(observed['rust'])
        self.assertIsNone(observed['compatible'])
        self.assertEqual(observed['ret_assertion'], 'internal_not_asserted_by_upstream')
        with self.assertRaisesRegex(ValueError, 'indeterminate'):
            replay.json2bin(original['minimal_conversion_input'])

    def test_bad_transport_cannot_pass(self):
        row, raw = self.fixture({'type': 'tfn', 'name': 'lowercase', 'input': 'Pear', 'output': 'pear'})
        for stdout, code in [(b'70656172', 0), (b'70656172\nextra\n', 0), (b'70656172\n', 1),
                             (b'zz\n', 0), (b'\n', 0)]:
            result = replay.execute(row, raw, ['rust'], ['native'], lambda *_: self.result(stdout, code))
            self.assertEqual(result['execution_state'], 'held')
            self.assertIsNone(result['compatible'])
            self.assertEqual(result['native']['output_assertion'], 'held')
        with self.assertRaisesRegex(ValueError, 'correlation'):
            replay.parse_result(self.result(b'wrong\t50656172\tOK\t70656172\n'), True, 'expected', '50656172')

    def test_output_mismatch_is_not_adapter_error(self):
        row, raw = self.fixture({'type': 'tfn', 'name': 'lowercase', 'input': 'Pear', 'output': 'pear'})
        def call(argv, request):
            if argv == ['rust']:
                return self.result(b'50656172\n')  # Deterministic transport fault injection only.
            correlation = bytes.fromhex(request.decode().split('\t')[0]).decode()
            return self.result(f'{correlation}\t50656172\tOK\t70656172\n'.encode())
        result = replay.execute(row, raw, ['rust'], ['native'], call)
        self.assertFalse(result['compatible'])
        self.assertEqual(result['rust']['output_assertion'], 'fail')
        self.assertEqual(result['native']['output_assertion'], 'pass')
        self.assertEqual(result['ret_assertion'], 'internal_not_asserted_by_upstream')

    def test_both_wrong_is_compatible_but_not_passing(self):
        row, raw = self.fixture({'type': 'tfn', 'name': 'lowercase', 'input': 'Pear', 'output': 'apple'})
        def call(argv, request):
            if argv == ['rust']:
                return self.result(b'70656172\n')
            correlation = bytes.fromhex(request.decode().split('\t')[0]).decode()
            return self.result(f'{correlation}\t50656172\tOK\t70656172\n'.encode())
        result = replay.execute(row, raw, ['rust'], ['native'], call)
        self.assertTrue(result['compatible'])
        self.assertEqual([result[s]['output_assertion'] for s in ('rust', 'native')], ['fail', 'fail'])

    def test_launch_and_timeout_errors_are_preserved(self):
        result = replay.invoke(['/definitely/not/a/client'], b'')
        self.assertEqual(result['error'], 'FileNotFoundError')
        with patch.object(replay.subprocess, 'run', side_effect=subprocess.TimeoutExpired('client', 60, output=b'partial', stderr=b'late')):
            result = replay.invoke(['client'], b'')
        self.assertEqual(result['error'], 'TimeoutExpired')
        self.assertEqual(base64.b64decode(result['stdout_base64']), b'partial')
        self.assertEqual(base64.b64decode(result['stderr_base64']), b'late')

    def test_complete_original_snapshot_and_tamper_controls(self):
        snapshot = replay.build_snapshot(replay.SOURCE / 'test/test-cases/secrules-language-tests')
        bound = replay.bind_snapshot(snapshot)
        self.assertEqual(len(snapshot['sources']), 35)
        self.assertEqual(len(bound), 381)
        self.assertEqual(len({(x['source'], x['ordinal']) for x, _ in bound}), 381)
        for change in ('missing', 'duplicate', 'digest', 'bytes', 'category'):
            bad = copy.deepcopy(snapshot)
            if change == 'missing': bad['sources'].pop()
            if change == 'duplicate': bad['sources'].append(bad['sources'][0])
            if change == 'digest': bad['sources'][0]['sha256'] = '0' * 64
            if change == 'bytes': bad['sources'][0]['bytes_base64'] = base64.b64encode(b'[]').decode()
            if change == 'category': bad['sources'][0]['category'] = 'operators'
            with self.assertRaises(ValueError, msg=change):
                replay.bind_snapshot(bad)
        self.assertEqual(sum(replay.ordinary(row['case']) for row, _ in bound), 381)
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaises(OSError):
                replay.build_snapshot(Path(directory))


if __name__ == '__main__':
    unittest.main()
