from pathlib import Path
import sys
import tempfile
import json
from collections import Counter
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).parent))
import operator_slice as slice


class SliceTests(unittest.TestCase):
    def test_original_residual_denominator_and_binding_without_execution(self):
        import build_source_snapshot
        root = Path('/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests')
        if not root.is_dir():
            self.skipTest('official local source tree unavailable; source replay held')
        with tempfile.TemporaryDirectory() as directory:
            snapshot = Path(directory) / 'sources.json'
            snapshot.write_text(json.dumps(build_source_snapshot.build(root)))
            with patch.object(slice.subprocess, 'run') as worker:
                rows = slice.collect(snapshot)
        worker.assert_not_called()
        self.assertEqual(len(rows), 126)
        self.assertEqual(Counter(r['case']['name'] for r in rows),
                         dict(verifyCC=69, rxGlobal=21, noMatch=3, pmFromFile=6,
                              geoLookup=5, verifyssn=5, verifysvnr=4, verifycpf=3,
                              detectSQLi=3, detectXSS=3, ipMatch=1, validateByteRange=3))
        self.assertTrue(all(r['source_sha256'] and r['adapter_error'] is None for r in rows))
        self.assertFalse(any(r['disposition'] == 'held_unclassified' for r in rows))
        self.assertEqual(sum((r['source'], r['original_ordinal_zero_based']) in
                             slice.ORDINARY_ROWS for r in rows), 25)

    def test_input_decoder_does_not_decode_parameter_backslash_text(self):
        self.assertEqual(slice.replay.upstream_input(r'\x41\u0042'), '4142')
        self.assertEqual(slice.replay.encode(r'\x41\u0042'), '5c7834315c7530303432')
        self.assertEqual(slice.replay.upstream_input(r'\0\xe4'), '5c30e4')
        self.assertEqual(slice.replay.upstream_input(r'\xGG'), None)
        self.assertEqual(slice.replay.upstream_input('\0pear'), '')
        self.assertEqual(slice.replay.upstream_input(r'\x00pear'), '0070656172')
        self.assertEqual(slice.replay.encode('pear\0plum'), '70656172')

    def test_all_residual_capabilities_are_classified(self):
        self.assertEqual(slice.disposition('verifyCC', ('operators/verifyCC.json', 0)),
                         'held_engine_operator_not_implemented')
        self.assertIn('resource', slice.disposition('pmFromFile', ('operators/pmFromFile.json', 0)))
        self.assertIn('transaction_available', slice.disposition('detectSQLi', ('operators/detectSQLi.json', 0)))
        self.assertIn('component_api_available', slice.disposition('ipMatch', ('operators/ipMatch.json', 16)))

    def test_held_is_default_and_keeps_exact_case(self):
        case = {'name': 'rxGlobal', 'input': 'pear', 'param': 'pear', 'ret': 0,
                're_groups': ['pear']}
        meta = {'source': 'operators/rxGlobal.json', 'original_ordinal_zero_based': 0,
                'source_sha256': 'source-digest'}
        with patch.object(slice.replay, 'snapshot_rows', return_value=[(meta, case, None)]), \
             patch.object(slice.subprocess, 'run') as worker:
            rows = slice.collect(Path('unused'))
        worker.assert_not_called()
        self.assertEqual(rows[0]['case'], case)
        self.assertEqual(rows[0]['execution'], 'held')
        self.assertEqual(rows[0]['supplemental_assertions'], 'held')
        self.assertEqual(rows[0]['native_comparison'], 'held_not_executed')

    def test_real_ordinary_worker_preserves_failure_and_strict_errors(self):
        cases = [('rxGlobal', 'pear', 'pear', 0, 'operators/rxGlobal.json', 0),
                 ('noMatch', '', '', 0, 'operators/noMatch.json', 0),
                 ('validateByteRange', 'TestCase', 'xxx', 1, 'operators/validateByteRange.json', 2)]
        entries = [({'source': source, 'original_ordinal_zero_based': ordinal, 'source_sha256': 'synthetic'},
                    dict(name=name, input=inp, param=param, ret=ret), None)
                   for name, inp, param, ret, source, ordinal in cases]
        with patch.object(slice.replay, 'snapshot_rows', return_value=entries):
            rows = slice.collect(Path('unused'), True)
        self.assertEqual([r['boolean_assertion'] for r in rows], ['fail', 'pass', 'not_asserted'])
        self.assertEqual([r['observation'] for r in rows], [True, False, None])
        self.assertEqual(rows[2]['execution'], 'strict_public_initialization_rejected_unit_evaluation_held')
        self.assertEqual(rows[2]['adapter_error'], 'invalid_byte_range_parameter')

    def test_real_ipmatch_component_keeps_failed_initialization_and_false_evaluation(self):
        meta = dict(source='operators/ipMatch.json', original_ordinal_zero_based=16)
        case = dict(name='ipMatch', input='10.10.10.11', param='10.0.0.0/100', ret=0)
        with patch.object(slice.replay, 'snapshot_rows', return_value=[(meta, case, None)]):
            rows = slice.collect(Path('unused'), True)
        self.assertIs(rows[0]['component_initialization'], False)
        self.assertIs(rows[0]['observation'], False)
        self.assertEqual(rows[0]['boolean_assertion'], 'pass')
        self.assertEqual(rows[0]['execution'], 'component_evaluated_after_initialization_rejection')

    def test_component_protocol_requires_exact_records(self):
        self.assertEqual(slice.parse_outputs(b'initialized\t0\tobserved\t0\n', 1),
                         [dict(component_initialization=False, observation=False, adapter_error=None)])
        for raw in [b'initialized\t0\tobserved\t0', b'initialized\t0\tobserved\t0\n\n']:
            with self.assertRaises(RuntimeError):
                slice.parse_outputs(raw, 1)
        for raw in [b'initialized\t2\tobserved\t0\n', b'initialized\t0\tobserved\t2\n']:
            self.assertEqual(slice.parse_outputs(raw, 1)[0]['adapter_error'], 'malformed_adapter_output')

    def test_source_binding_failure_never_executes(self):
        meta = {'source': 'operators/noMatch.json', 'original_ordinal_zero_based': 0}
        with patch.object(slice.replay, 'snapshot_rows', return_value=[(meta, {'name': 'noMatch'}, 'bad_source')]), \
             patch.object(slice.subprocess, 'run') as worker:
            rows = slice.collect(Path('unused'), True)
        worker.assert_not_called()
        self.assertEqual(rows[0]['disposition'], 'held_source_binding_unavailable')


if __name__ == '__main__':
    unittest.main()
