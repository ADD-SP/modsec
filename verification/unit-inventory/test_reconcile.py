"""Known-answer accounting checks; ordinary data, no subprocess execution."""
import base64
import copy
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('reconcile', Path(__file__).with_name('reconcile.py'))
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)


class ReconcileTests(unittest.TestCase):
    def setUp(self):
        self.case = dict(type='op', name='streq', input='pear', param='pear', ret=1)
        self.meta = dict(source='operators/local.json', original_ordinal_zero_based=0,
                         source_sha256='a' * 64)

        def call(argv, request):
            if argv == ['native']:
                fields = request.decode().strip().split('\t')
                correlation = bytes.fromhex(fields[0]).decode()
                raw = f'{correlation}\t70656172\t1\tMATCH\t\t\n'.encode()
            else:
                raw = b'observed\t1\n'
            return dict(returncode=0, stdout_base64=base64.b64encode(raw).decode(), stderr_base64='')

        self.row = r.operators.execute(self.meta, self.case, ['rust'], ['native'], call=call)
        self.bound = [(self.meta, self.case, None)]

    def test_actual_known_answer_and_missing_sibling(self):
        ledger, summary = r.reconcile(self.bound, [], [self.row], [])
        self.assertEqual(ledger[0]['classification'], 'paired_component_agreement')
        self.assertEqual(summary['registration'], {'unknown_no_original_harness_receipt': 1})
        self.assertFalse(summary['complete_original_suite_execution'])
        ledger, _ = r.reconcile(self.bound, [], [], [])
        self.assertEqual(ledger[0]['classification'], 'missing_execution_evidence')
        self.assertIsNone(ledger[0]['execution_evidence'])

    def test_forged_actual_and_expectation_and_request_are_rejected(self):
        for mutate in (
                lambda row: row['native']['observation'].update(matched=False),
                lambda row: row['case'].update(ret=0),
                lambda row: row['rust'].update(request_base64=base64.b64encode(b'wrong').decode()),
                lambda row: row['native'].update(stdout_base64=base64.b64encode(b'wrong\n').decode())):
            with self.subTest(mutate=mutate):
                row = copy.deepcopy(self.row)
                mutate(row)
                with self.assertRaises(ValueError):
                    r.reconcile(self.bound, [], [row], [])

    def test_duplicate_and_orphan_rejected(self):
        with self.assertRaises(ValueError):
            r.reconcile(self.bound, [], [self.row, self.row], [])
        with self.assertRaises(ValueError):
            r.reconcile([], [], [self.row], [])

    def test_exclusions_and_harness_defect_do_not_grant_pass(self):
        for reason, expected in (
                ('unsupported_conversion:indeterminate_upstream_sscanf', 'reference_harness_indeterminate_conversion'),
                ('held_security_language_not_authorized', 'explicit_scope_exclusion_not_executed'),
                ('rust_public_constructor_rejected_no_post_error_component', 'public_adapter_capability_limitation')):
            self.assertEqual(r.classification(dict(reason=reason), 'operators'), expected)
        row = dict(reason=None, compatible=True, native=dict(output_assertion='fail'), rust=dict(output_assertion='fail'))
        self.assertEqual(r.classification(row, 'transformations'), 'shared_reference_expectation_deviation')
        row['compatible'] = False
        self.assertEqual(r.classification(row, 'transformations'), 'observable_component_difference')


if __name__ == '__main__':
    unittest.main()
