#!/usr/bin/env python3
"""Build/run only the immutable one-rule, four-transaction public consumers."""
import copy
import json
from pathlib import Path
import subprocess
import sys
import unittest
ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
import fixed_fruit_report as fixed
from inventory_report import report

class MeasuredPair(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        repo = ROOT.parents[1]
        native_binary = repo / 'native'
        rust_binary = repo / 'target/debug/ordinary-labels-fixed-rust'
        if (fixed.CLIENT / 'fixtures.rules').read_bytes() != fixed.RULES:
            raise ValueError('fixture drift before execution')
        native = subprocess.run([str(native_binary)], capture_output=True, text=True, check=True)
        rust = subprocess.run([str(rust_binary)], capture_output=True, text=True, check=True)
        cls.args = [fixed.inventory(), [fixed.envelope('native', native, native_binary,
                   '/usr/local/lib/libmodsecurity.so.3.0.17')],
                   [fixed.envelope('rust', rust, rust_binary)], fixed.declarations()]
        cls.result = cls.call(cls.args)
        # Reproduction evidence is local allowlisted output; excluded from source artifact.
        (repo / 'measured-report.json').write_text(json.dumps(cls.result, indent=2))

    @staticmethod
    def call(args):
        return report(*args, strict_rust_source_binding=True)

    def test_actual_match_and_no_match(self):
        self.assertEqual(self.result['disposition'], 'compared', self.result.get('reason'))
        self.assertEqual(self.result['assertions']['native']['disposition'], 'pass')
        self.assertEqual(self.result['assertions']['rust']['disposition'], 'pass')
        for i, row in enumerate(self.result['paired_comparisons']):
            fields = {x['field']: x for x in row['actual_fields']}
            self.assertTrue(row['mapping']['one_to_one'])
            self.assertEqual(fields['message_count']['disposition'], 'equal')
            self.assertEqual(fields['messages']['disposition'], 'equal')
            self.assertEqual(fields['message_count']['native'], int(i == 1))
            if i == 1:
                self.assertEqual(fields['messages']['native'], [dict(rule_id=6501,
                    message='fruit method', logdata='method-data', tags=['fruit:synthetic', 'fruit:ordered'])])
            else:
                self.assertEqual(fields['messages']['native'], [])
            for field in ('outcome', 'host_effect', 'status', 'native_phase_return', 'rust_result'):
                self.assertNotEqual(fields[field]['disposition'], 'equal', field)
            phase = row['phase_observations']
            self.assertEqual(phase['native'], {'availability': 'available', 'value': 1})
            self.assertEqual(phase['rust'], {'availability': 'available', 'value': 'Ok(Continue)'})
            self.assertEqual(phase['semantic_alignment'], 'not_comparable_different_api_contracts')

    def test_wrong_and_missing_assertions_never_replace_actuals(self):
        for expected in ({'message_counts': [7, 7, 7, 7]}, {}):
            args = copy.deepcopy(self.args)
            args[0]['expected'] = expected
            changed = self.call(args)
            self.assertEqual(changed['disposition'], 'compared')
            self.assertEqual([r['actual_fields'] for r in changed['paired_comparisons']],
                             [r['actual_fields'] for r in self.result['paired_comparisons']])
            self.assertEqual(changed['assertions']['native']['disposition'], 'fail' if expected else 'unavailable')

    def test_missing_duplicate_and_mismatch_envelopes(self):
        for side in (1, 2):
            for mutation in ('missing', 'duplicate', 'stage', 'input', 'raw', 'binary', 'source', 'order', 'boolean_count', 'boolean_ordinal'):
                with self.subTest(side=side, mutation=mutation):
                    args = copy.deepcopy(self.args)
                    row = args[side][0]
                    if mutation == 'missing': args[side] = []
                    elif mutation == 'duplicate': args[side].append(copy.deepcopy(row))
                    elif mutation == 'stage': row['stages'][1]['messages'][0]['message'] = 'wrong'
                    elif mutation == 'input': row['input']['transactions'][0]['method'] = 'POST'
                    elif mutation == 'raw': row['stdout'] = row['stdout'].replace('TX\t0\tGET', 'TX\t0\tPOST')
                    elif mutation == 'binary': row['binary_sha256'] = '0' * 64
                    elif mutation == 'source': row['source_sha256'] = '0' * 64
                    elif mutation == 'boolean_count': row['stages'][1]['message_count'] = True
                    elif mutation == 'boolean_ordinal': row['input']['transactions'][1]['ordinal'] = True
                    elif mutation == 'order': row['stages'][0], row['stages'][2] = row['stages'][2], row['stages'][0]
                    result = self.call(args)
                    self.assertEqual(result['disposition'], 'invalid_binding_or_evidence', mutation)
                    self.assertEqual(result['paired_comparisons'], [])

    def test_missing_wrong_envelope_assertions_retained_not_used(self):
        for side in (1, 2):
            for wrong in (False, True):
                args = copy.deepcopy(self.args)
                if wrong:
                    args[side][0]['assertions'] = {'expected_message_counts': [9, 9, 9, 9]}
                else:
                    args[side][0].pop('assertions')
                changed = self.call(args)
                self.assertEqual(changed['disposition'], 'compared')
                self.assertEqual([r['actual_fields'] for r in changed['paired_comparisons']],
                                 [r['actual_fields'] for r in self.result['paired_comparisons']])
                raw = changed['native_raw' if side == 1 else 'rust_raw'][0]
                self.assertEqual(raw.get('assertions'), args[side][0].get('assertions'))

    def test_native_release_token_is_exact_not_substring(self):
        # The real runtime suffix is permitted, but another version merely
        # containing the expected release must not pass strict raw validation.
        args = copy.deepcopy(self.args)
        row = args[1][0]
        row['stdout'] = row['stdout'].replace(
            'ModSecurity v3.0.17 (Linux)', 'ModSecurity v3.0.170 (Linux)')
        self.assertEqual(self.call(args)['disposition'], 'invalid_binding_or_evidence')
        args = copy.deepcopy(self.args)
        row = args[1][0]
        row['stdout'] = row['stdout'].replace(
            'ModSecurity v3.0.17 (Linux)', 'ModSecurity v9.3.0.17 (Linux)')
        self.assertEqual(self.call(args)['disposition'], 'invalid_binding_or_evidence')

    def test_source_and_declaration_reordering_rejected(self):
        for which in (0, 3):
            args = copy.deepcopy(self.args)
            key = 'transactions' if which == 0 else 'transaction_order'
            args[which][key][0], args[which][key][1] = args[which][key][1], args[which][key][0]
            self.assertEqual(self.call(args)['disposition'], 'invalid_binding_or_evidence')

    def test_phase_failure_missing_and_success_are_distinct(self):
        # Successful readbacks are actual values, not inferred from messages.
        success = self.result['paired_comparisons'][0]['phase_observations']
        self.assertEqual(success['native'], {'availability': 'available', 'value': 1})
        self.assertEqual(success['rust'], {'availability': 'available', 'value': 'Ok(Continue)'})

        # Failed API calls invalidate the measured pair and preserve a specific
        # failure reason; they are not silently downgraded to unavailable.
        for side, old, new, reason in (
                (1, 'TX\t0\tGET\tpear\t1,1,1,1\t0',
                 'TX\t0\tGET\tpear\t1,1,1,-1\t0', 'native_call_failure'),
                (2, 'TX\t0\tGET\tpear\tOk(Continue)\t0',
                 'TX\t0\tGET\tpear\tErr(failure)\t0', 'rust_call_failure')):
            args = copy.deepcopy(self.args)
            args[side][0]['stdout'] = args[side][0]['stdout'].replace(old, new)
            with self.subTest(side=side, kind='failure'):
                failed = self.call(args)
                self.assertEqual(failed['disposition'], 'invalid_binding_or_evidence')
                self.assertEqual(failed['reason'], reason)
                self.assertEqual(failed['paired_comparisons'], [])

        # A truncated native call list explicitly leaves the request-header
        # phase unavailable; it is not an observed failing API return.
        args = copy.deepcopy(self.args)
        args[1][0]['stdout'] = args[1][0]['stdout'].replace(
            'TX\t0\tGET\tpear\t1,1,1,1\t0', 'TX\t0\tGET\tpear\t1,1,1\t0')
        args[1][0]['stages'] = fixed.parse('native', args[1][0]['stdout'])[0]
        missing = self.call(args)
        self.assertEqual(missing['disposition'], 'compared')
        phase = missing['paired_comparisons'][0]['phase_observations']
        self.assertEqual(phase['native'], {'availability': 'unavailable', 'value': None})
        self.assertEqual(phase['rust'], {'availability': 'available', 'value': 'Ok(Continue)'})
        self.assertEqual(missing['native_raw'][0]['stages'][0]['native_phase_return'], None)

        # Rust's explicit unavailable marker is likewise not an observed Err.
        args = copy.deepcopy(self.args)
        args[2][0]['stdout'] = args[2][0]['stdout'].replace(
            'TX\t0\tGET\tpear\tOk(Continue)\t0', 'TX\t0\tGET\tpear\t-\t0')
        args[2][0]['stages'] = fixed.parse('rust', args[2][0]['stdout'])[0]
        missing = self.call(args)
        self.assertEqual(missing['disposition'], 'compared')
        phase = missing['paired_comparisons'][0]['phase_observations']
        self.assertEqual(phase['native'], {'availability': 'available', 'value': 1})
        self.assertEqual(phase['rust'], {'availability': 'unavailable', 'value': None})
        self.assertIsNone(missing['rust_raw'][0]['stages'][0]['rust_result'])

    def test_strict_flag_is_mandatory(self):
        self.assertEqual(report(*self.args)['reason'], 'strict_flag_required')

if __name__ == '__main__': unittest.main()
