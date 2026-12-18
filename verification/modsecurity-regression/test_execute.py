"""Known-answer controls: expectations are independent of engine outcomes."""
import os
import copy
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import adapt
import execute

ROOT = Path(__file__).resolve().parents[2]
BINARY = ROOT / 'target/debug/modsec-reference-regression-replay'


def fixture(rules=None, expected=None):
    return {'enabled': 1, 'rules': rules or ['SecRuleEngine On'],
            'request': {'method': 'GET', 'uri': '/fruit', 'headers': [], 'body': []},
            'response': {'headers': [], 'body': []},
            'expected': {'http_code': 200} if expected is None else expected}


def record(case):
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / 'control.json'
        path.write_text(json.dumps([case]))
        return adapt.extract(path)[0]


class MappingTests(unittest.TestCase):
    def test_ordered_duplicate_request_and_response_headers(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'pairs.json'
            path.write_text('[{"request":{"headers":{"Fruit":"pear","Fruit":"apple"}},'
                            '"response":{"headers":{"X":"a","X":"b"}},"expected":{}}]')
            r = adapt.extract(path)[0]
            self.assertEqual(r['input']['request']['headers'], [['Fruit', 'pear'], ['Fruit', 'apple']])
            self.assertEqual(r['input']['response']['headers'], [['X', 'a'], ['X', 'b']])

    def test_unsupported_effects_conditions_and_disabled_are_held(self):
        for change in ({'enabled': 0}, {'resource': 'lua'}, {'rules': ['Include anything']},
                       {'rules': ['SecAction "id:1,exec:hook"']}, {'unknown': True},
                       {'server': {'hostname': 'fruit'}}, {'version_min': 999999}):
            case = fixture()
            case.update(change)
            result = execute.replay(record(case), Path('/missing/not-invoked'))
            self.assertEqual(result['assertion'], 'held')
            self.assertEqual(result['actual']['status'], 'held')

    def test_unknown_assertions_and_invalid_regex_never_pass(self):
        actual = {'kind': 'acceptance', 'stages': [{'stage': p, 'result': 'continue'} for p in execute.PHASES]}
        checks = execute.evaluate({'unknown': 1, 'debug_log': '['}, actual, '',
                                  lambda *_: (_ for _ in ()).throw(ValueError('invalid regex')))
        self.assertEqual(checks['unknown']['outcome'], 'held')
        self.assertEqual(checks['debug_log']['outcome'], 'held')

    def test_incomplete_stage_never_scores_status(self):
        checks = execute.evaluate({'http_code': 200}, {'kind': 'stage_execution_error'}, '')
        self.assertTrue(all(c['outcome'] == 'held' for c in checks.values()))

    def test_original_record_and_upstream_body_defaults_preserved(self):
        case = fixture()
        case['response']['body'] = ['a\0ignored', 'b']
        r = record(case)
        original = copy.deepcopy(r)
        prepared = execute.prepared_case(r)
        self.assertEqual(prepared['response']['body'], ['ab'])
        self.assertEqual(prepared['rules'][0], 'SecDebugLogLevel 9')
        self.assertEqual(r, original)


class PublicExecutionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # Explicit affected build; no test silently skips a missing public client.
        subprocess.run(['cargo', 'build', '-p', 'modsec-reference-regression-replay', '--locked'],
                       cwd=ROOT, check=True, capture_output=True)

    def run_case(self, case):
        r = record(case)
        before = copy.deepcopy(r)
        result = execute.replay(r, BINARY)
        self.assertEqual(r, before)
        return result

    def test_known_answer_pass_and_wrong_expected_fails(self):
        passing = self.run_case(fixture())
        self.assertEqual(passing['assertion'], 'passed', passing)
        self.assertEqual([s['stage'] for s in passing['actual']['stages']], execute.PHASES)
        failing = self.run_case(fixture(expected={'http_code': 418}))
        self.assertEqual(failing['assertion'], 'failed')
        self.assertEqual(failing['checks']['http_code']['observed'], 200)

    def test_relative_executable_is_resolved_before_upstream_child_cwd(self):
        relative = Path(os.path.relpath(BINARY, Path.cwd()))
        result = execute.replay(record(fixture()), relative)
        self.assertEqual(result['assertion'], 'passed', result)

    def test_response_phase_rule_is_actually_executed(self):
        rules = ['SecRuleEngine On', 'SecRule REQUEST_METHOD "@streq GET" "id:71,phase:3,deny,status:418"']
        passing = self.run_case(fixture(rules, {'http_code': 418}))
        self.assertEqual(passing['checks']['http_code']['outcome'], 'passed', passing)
        self.assertEqual(passing['actual']['stages'][2]['status'], 418)
        failing = self.run_case(fixture(rules, {'http_code': 200}))
        self.assertEqual(failing['assertion'], 'failed')

    def test_audit_predicate_uses_only_single_successful_candidate(self):
        case = fixture(expected={'audit_log': 'reg-observed-1'})
        real_run = subprocess.run
        def replay_with_host(markers):
            def run(*args, **kwargs):
                child = real_run(*args, **kwargs)
                if not args[0] or str(BINARY) not in str(args[0][0]):
                    return child
                fields = child.stdout.rstrip('\n').split('\t')
                fields[5] = markers.encode().hex()
                return subprocess.CompletedProcess(child.args, child.returncode,
                                                   '\t'.join(fields) + '\n', child.stderr)
            return run
        # The bridge host stream is hex-encoded in field six; supply controlled
        # framing while retaining a real, successful transaction observation.
        for markers, outcome, reason in (
                ('audit_candidate\t' + '7265672d6f627365727665642d31', 'passed', None),
                ('audit_candidate\t' + '6f74686572', 'failed', None),
                ('audit_candidate\t', 'failed', None),
                ('', 'held', 'audit_observation_missing'),
                ('audit_error\t6661696c6564', 'held', 'audit_serializer_error'),
                ('audit_candidate\t31\naudit_candidate\t32', 'held', 'audit_observation_duplicate_or_conflicting_framing')):
            with patch.object(execute.subprocess, 'run', replay_with_host(markers)):
                result = execute.replay(record(case), BINARY, lambda pattern, subject: pattern in subject)
            check = result['checks']['audit_log']
            self.assertEqual(check['outcome'], outcome, result)
            if reason:
                self.assertEqual(check['reason'], reason)

    def test_early_intervention_feedback_is_held(self):
        rules = ['SecRuleEngine On', 'SecRule REQUEST_METHOD "@streq GET" "id:72,phase:1,deny,status:403"']
        result = self.run_case(fixture(rules, {'http_code': 403}))
        self.assertEqual(result['assertion'], 'held')
        self.assertIn('intervention_response_status_feedback_unmapped', result['held_reasons'])

    def test_load_error_keeps_diagnostic_and_unexecuted_phases(self):
        rules = ['SecRuleEngine On', 'SecRule REQUEST_METHOD "@streq GET" "id:0"']
        result = self.run_case(fixture(rules))
        self.assertEqual(result['actual']['kind'], 'load_rejection')
        self.assertIn('id must be nonzero', result['actual']['reason'])
        self.assertEqual(result['actual']['skipped'], execute.PHASES)
        self.assertTrue(all(c['outcome'] == 'held' for c in result['checks'].values()))
        self.assertEqual(result['assertion'], 'held')

    def test_cli_preserves_unselected_and_invalid_sibling_ids(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / 'fixtures'
            root.mkdir()
            (root / 'fruit.json').write_text(json.dumps([fixture(), fixture(), {'rules': []}]))
            output = Path(tmp) / 'evidence'
            proc = subprocess.run(['python3', str(Path(execute.__file__)), str(root),
                                   '--execute', 'fruit.json#1', '--bridge', str(BINARY), '--output', str(output)],
                                  text=True, capture_output=True)
            self.assertEqual(proc.returncode, 0, proc.stderr)
            results = {r['case_id']: r for r in map(json.loads, (output / 'results.jsonl').read_text().splitlines())}
            self.assertEqual(results['fruit.json#1']['assertion'], 'passed')
            self.assertEqual(results['fruit.json#2']['assertion'], 'held')
            self.assertEqual(results['fruit.json#3']['assertion'], 'held')
            manifest = json.loads((output / 'manifest.json').read_text())
            self.assertEqual(manifest['summary']['file_count'], 1)
            self.assertFalse(manifest['summary']['completion_claim'])
            self.assertTrue((output / 'sources/verification/modsecurity-regression/execute.py').is_file())

    def test_process_error_is_a_harness_fault_not_engine_gap(self):
        result = execute.replay(record(fixture()), Path('/missing/bridge'))
        self.assertEqual(result['actual']['status'], 'harness_fault')
        self.assertEqual(result['assertion'], 'held')

    def test_ordinary_original_fixture_provenance_and_real_predicates(self):
        path = Path('/opt/modsecurity-3.0.17/test/test-cases/regression/misc.json')
        r = adapt.extract(path)[0]
        result = execute.replay(r, BINARY)
        self.assertEqual(result['source_sha256'], execute.digest(path))
        self.assertEqual(result['checks']['http_code']['observed'], 200)
        self.assertEqual(result['checks']['http_code']['outcome'], 'passed')
        self.assertFalse(result['checks']['debug_log']['predicate_matched'])
        self.assertEqual(result['assertion'], 'held')
        self.assertEqual(len(result['actual']['stages']), 5)
        self.assertEqual(result['expected'], r['expected'])
        self.assertEqual(result['execution']['rules_source'], execute.PRELUDE + execute.bridge.engine_rule_source(r['input']['rules']))


if __name__ == '__main__':
    unittest.main()
