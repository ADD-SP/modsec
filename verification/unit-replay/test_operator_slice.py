import importlib.util
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).parent))
import operator_slice as slice


class SliceTests(unittest.TestCase):
    def test_all_residual_capabilities_are_classified(self):
        self.assertEqual(slice.disposition('verifyCC', ('operators/verifyCC.json', 0)),
                         'held_engine_operator_not_implemented')
        self.assertIn('resource', slice.disposition('pmFromFile', ('operators/pmFromFile.json', 0)))
        self.assertIn('transaction_available', slice.disposition('detectSQLi', ('operators/detectSQLi.json', 0)))
        self.assertIn('post_init', slice.disposition('ipMatch', ('operators/ipMatch.json', 16)))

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

    def test_source_binding_failure_never_executes(self):
        meta = {'source': 'operators/noMatch.json', 'original_ordinal_zero_based': 0}
        with patch.object(slice.replay, 'snapshot_rows', return_value=[(meta, {'name': 'noMatch'}, 'bad_source')]), \
             patch.object(slice.subprocess, 'run') as worker:
            rows = slice.collect(Path('unused'), True)
        worker.assert_not_called()
        self.assertEqual(rows[0]['disposition'], 'held_source_binding_unavailable')


if __name__ == '__main__':
    unittest.main()
