"""Known-answer accounting checks; ordinary data, no subprocess execution."""
import base64
import copy
import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('reconcile', Path(__file__).with_name('reconcile.py'))
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)


class ReconcileTests(unittest.TestCase):
    def test_producing_revision_matches_current_checkout_and_rejects_mismatch(self):
        current = subprocess.run(['git', 'rev-parse', 'HEAD'], cwd=r.ROOT,
                                 check=True, capture_output=True, text=True).stdout.strip()
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / 'commands.log'
            log.write_text(f'+ git rev-parse HEAD\n{current}\n')
            result = r.producing_revision(Path(directory))
            self.assertEqual(result['checkout'], current)
            self.assertEqual(result['claim'], 'fresh_receipt_on_recorded_checkout')
            self.assertEqual(len(result['commands_sha256']), 64)
            log.write_text(f'+ git rev-parse HEAD\n{"0" * 40}\n')
            with self.assertRaisesRegex(ValueError, 'differs'):
                r.producing_revision(Path(directory))
            log.write_text('no checkout receipt\n')
            with self.assertRaisesRegex(ValueError, 'missing'):
                r.producing_revision(Path(directory))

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

    def test_transform_shared_failure_and_indeterminate_no_dispatch(self):
        case = dict(type='tfn', name='phpArgsNames', input='Pear.Apple', output='Pear_Apple', ret=0)
        meta = dict(source='transformations/local.json', ordinal=0, case=case)
        raw = json.dumps([case]).encode()

        def call(argv, request):
            output = b'506561722e4170706c65'
            if argv == ['native']:
                fields = request.decode().strip().split('\t')
                output = bytes.fromhex(fields[0]) + b'\t' + fields[4].encode() + b'\tOK\t' + output
            return dict(returncode=0, stdout_base64=base64.b64encode(output + b'\n').decode(), stderr_base64='')

        row = r.transformations.execute(meta, raw, ['rust'], ['native'], call=call)
        ledger, _ = r.reconcile([], [(meta, case, raw)], [], [row])
        self.assertEqual(ledger[0]['classification'], 'shared_reference_expectation_deviation')
        self.assertEqual(ledger[0]['execution_evidence']['native']['output_assertion'], 'fail')
        row = copy.deepcopy(row)
        row['rust']['actual_output_hex'] = ''
        with self.assertRaises(ValueError):
            r.reconcile([], [(meta, case, raw)], [], [row])
        case = dict(type='tfn', name='escapeSeqDecode', input=r'\xga', output=r'\xga')
        meta = dict(source='transformations/local.json', ordinal=0, case=case)
        raw = json.dumps([case]).encode()
        row = r.transformations.execute(meta, raw, ['rust'], ['native'],
                                        call=lambda *_: self.fail('indeterminate conversion dispatched'))
        ledger, _ = r.reconcile([], [(meta, case, raw)], [], [row])
        self.assertEqual(ledger[0]['classification'], 'reference_harness_indeterminate_conversion')
        self.assertIsNone(ledger[0]['execution_evidence']['native'])

    def test_ledger_retains_detached_originals(self):
        ledger, _ = r.reconcile(self.bound, [], [self.row], [])
        self.case['ret'] = 0
        self.row['native']['observation']['matched'] = False
        self.assertEqual(ledger[0]['source_case']['ret'], 1)
        self.assertTrue(ledger[0]['execution_evidence']['native']['observation']['matched'])


if __name__ == '__main__':
    unittest.main()
