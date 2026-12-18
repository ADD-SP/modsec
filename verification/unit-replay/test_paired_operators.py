import base64
import copy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import subprocess

import paired_operators as pair


def result(raw, code=0):
    return dict(returncode=code, stdout_base64=base64.b64encode(raw).decode(), stderr_base64='')


class PairedOperators(unittest.TestCase):
    def test_framing_and_status_faults(self):
        for raw in (b'observed\t1', b'observed\t1\n\n', b'observed\t1\r\n', b'observed\t2\n', b'not_supported_operator\n'):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                pair.parse(result(raw), 'rust', 'a', '')
        with self.assertRaises(ValueError):
            pair.parse(result(b'observed\t1\n', 1), 'rust', 'a', '')
        for raw in (b'wrong\t\t1\tMATCH\t\n', b'a\t00\t1\tMATCH\t\n', b'a\t\t1\tMATCH\t0\n'):
            with self.assertRaises(ValueError):
                pair.parse(result(raw), 'native', 'a', '')
        self.assertEqual(pair.parse(result(b'a\t\t0\tNO_MATCH\t\t\n'), 'native', 'a', '')['initialized'], False)

    def test_no_expectations_cross_boundary_and_disagreement_is_retained(self):
        meta = dict(source='operators/local-kat.json', original_ordinal_zero_based=0, source_sha256='kat')
        case = dict(name='streq', type='op', input='pear', param='pear', ret=1)
        requests = []
        def call(argv, request):
            requests.append(request)
            if argv == ['native']:
                correlation = bytes.fromhex(request.decode().split('\t')[0]).decode()
                return result(f'{correlation}\t70656172\t1\tMATCH\t\t\n'.encode())
            return result(b'observed\t0\n')
        row = pair.execute(meta, case, ['rust'], ['native'], call)
        changed = pair.execute(meta, {**case, 'ret': 0}, ['rust'], ['native'], call)
        self.assertEqual(requests[:2], requests[2:])
        self.assertFalse(row['compatible'])
        self.assertEqual(row['native']['boolean_assertion'], 'pass')
        self.assertEqual(row['rust']['boolean_assertion'], 'fail')
        self.assertEqual(changed['rust']['boolean_assertion'], 'pass')

    def test_policy_never_invokes_held_cases(self):
        meta = dict(source='operators/rx.json', original_ordinal_zero_based=7, source_sha256='kat')
        def forbidden(*args):
            self.fail('held input was executed')
        for name in ('detectSQLi', 'detectXSS', 'unknown'):
            row = pair.execute(meta, dict(name=name, input='ordinary', param='ordinary', ret=0), [], [], forbidden)
            self.assertEqual(row['state'], 'held')
            self.assertIsNone(row['compatible'])

    def test_only_explicit_detector_fixture_positions_are_admitted(self):
        for name in ('detectSQLi', 'detectXSS'):
            for ordinal in (0, 1, 2):
                self.assertIn((f'operators/{name}.json', ordinal), pair.AUTHORIZED_POSITIONS)
            self.assertNotIn((f'operators/{name}.json', 3), pair.AUTHORIZED_POSITIONS)
        self.assertEqual(len(pair.AUTHORIZED_POSITIONS), 12)

    def test_authorized_slice_is_selected_from_authenticated_official_sources(self):
        import build_source_snapshot
        import replay_authorized_slice as slice_runner
        source_root = Path('/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests')
        with tempfile.TemporaryDirectory() as directory:
            snapshot = Path(directory) / 'sources.json'
            snapshot.write_text(json.dumps(build_source_snapshot.build(source_root)))
            selected = slice_runner.selected(snapshot)
        self.assertEqual(len(selected), 12)
        self.assertEqual({(meta['source'], meta['original_ordinal_zero_based']) for meta, _ in selected},
                         pair.AUTHORIZED_POSITIONS)

    def test_constructor_initialization_and_resource_faults(self):
        self.assertTrue(pair.parse(result(b'initialized\t1\tobserved\t0\n'), 'rust', 'id', '')['initialized'])
        for parameter in ('../outside', 'https://local', '/absolute', 'missing'):
            with self.assertRaises(ValueError): pair.local_resource(parameter)
        with patch.object(pair, 'digest', return_value='tampered'):
            with self.assertRaises(ValueError):
                pair.local_resource('test-cases/secrules-language-tests/operators/op/pmFromFile-01.dat')
        for name in ('rx', 'rxGlobal', 'pm', 'validateByteRange'):
            with self.subTest(name=name):
                self.assertIn(name, pair.CONSTRUCTORS)
        self.assertNotIn('streq', pair.CONSTRUCTORS)

    def test_original_bound_snapshot_and_tamper_controls(self):
        import build_source_snapshot
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'snapshot.json'
            # Builder is tested independently; use its CLI to preserve entry point.
            import subprocess
            subprocess.run(['python3', str(Path(pair.__file__).with_name('build_source_snapshot.py')),
                            '/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests', str(path)], check=True, capture_output=True)
            self.assertEqual(len(pair.bind(path)), 3955)
            original = json.loads(path.read_bytes())
            for mutate in ('missing', 'duplicate', 'digest', 'bytes'):
                snapshot = copy.deepcopy(original)
                if mutate == 'missing': snapshot['sources'].pop()
                if mutate == 'duplicate': snapshot['sources'].append(snapshot['sources'][0])
                if mutate == 'digest': snapshot['sources'][0]['sha256'] = '0' * 64
                if mutate == 'bytes': snapshot['sources'][0]['bytes_base64'] = base64.b64encode(b'[]').decode()
                path.write_text(json.dumps(snapshot))
                with self.assertRaises(ValueError): pair.bind(path)

    def test_process_faults_are_held_with_raw_partial_output(self):
        for error in (OSError('local missing executable'), subprocess.TimeoutExpired(['local'], 1, output=b'partial')):
            with patch.object(pair.subprocess, 'run', side_effect=error):
                value = pair.invoke(['local'], b'ordinary')
            self.assertIsNone(value['returncode'])
            self.assertIn('error', value)
            with self.assertRaises(ValueError):
                pair.parse(value, 'rust', 'id', '')

    def test_recursive_conversion_known_answers(self):
        self.assertEqual(pair.json2bin(r'\x5cx41'), b'A')
        self.assertEqual(pair.json2bin(r'\u005cx41'), br'\x41')
        self.assertEqual(pair.json2bin('a\0b'), b'a')
        self.assertEqual(pair.json2bin(r'a\x00b'), b'a\0b')
        with self.assertRaises(ValueError): pair.json2bin(r'\xGG')


if __name__ == '__main__':
    unittest.main()
