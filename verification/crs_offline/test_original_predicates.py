"""Known-answer/fault controls on inert synthetic data; no client execution."""
import copy
import contextlib
import io
import tempfile
from unittest.mock import patch
import json
from pathlib import Path
import struct
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'crs-source-reader'))
from reader import ingest
from wire_adapter import bind
from explicit_execution import blob, encode
from original_predicates import evaluate, score, transcript, verdict

SOURCE = b'''rule_id: 41
tests:
  - test_id: 1
    stages:
      - input: {method: GET, uri: /apple}
        output: {log: {expect_id: 41, no_expect_ids: [42, 43]}}
      - input: {method: GET, uri: /pear}
        output: {log: {no_expect_id: 41}}
'''


def node(output):
    raw = ('rule_id: 41\ntests:\n  - test_id: 1\n    stages:\n      - input: {}\n        output: ' + output + '\n').encode()
    return ingest(raw, 'synthetic.yaml')['tests'][0]['stages'][0]['expectation']


def raw_client(producer):
    native = producer == 'native'
    lines = ['VERSION\t' + b'ModSecurity v3.0.17 (synthetic control)'.hex(), 'LOAD\t1\t'] if native else ['LOAD\tok']
    for i in range(2):
        token = f'{producer}-{i}'
        lines.append(f'TX\t{i}\t{token}')
        for phase in ('CONNECTION', 'REQUEST_HEADERS', 'REQUEST_BODY', 'RESPONSE_HEADERS', 'RESPONSE_BODY', 'LOGGING'):
            if phase == 'REQUEST_HEADERS' and i == 0:
                if native:
                    payload = f'[unique_id "{token}"] [id "41"]'.encode().hex()
                    lines.append(f'CALLBACK\t{token}\t1\t41\t{payload}')
                else:
                    payload = f'transaction_id: {token}, rule_id: 41, phase: 1, occurrence: 0,'.encode().hex()
                    lines.append(f'CALLBACK\t{token}\t1\t41\t0\t{payload}')
            result = '1\t0\t200\t0\t0\t-\t-' if native else b'Ok(Continue)'.hex()
            lines.append(f'PHASE\t{i}\t{token}\t{phase}\t{result}')
        lines.append(f'END\t{i}\t{token}')
    return ('\n'.join(lines) + '\n').encode()


def evidence():
    original = ingest(SOURCE, 'synthetic.yaml')
    ordinary = json.loads((Path(__file__).parent / 'fixtures/explicit-execution/ordinary.json').read_bytes())[0]['input']
    bindings = []
    for s in original['tests'][0]['stages']:
        values = copy.deepcopy(ordinary)
        values['uri'] = ('/apple' if s['identity']['stage_ordinal'] == 0 else '/pear').encode().hex()
        bindings.append({'identity': s['identity'], 'input': values, 'evidence': 'synthetic local known-answer configuration'})
    _, records = bind(original, bindings, encode)
    transport = b'MEX1' + struct.pack('>I', len(records)) + b''.join(encode(r) for r in records)
    report = {'schema': 'explicit-execution-v1', 'input': blob(json.dumps(records).encode()),
              'transport': blob(transport), 'source_snapshot_unchanged': True,
              'sources_before': [{'path': 'synthetic.conf', 'sha256': 'synthetic-source'}],
              'sources_after': [{'path': 'synthetic.conf', 'sha256': 'synthetic-source'}],
              'records': [{'source_ordinal': i, 'identity': r['identity'], 'execution_ordinal': i, 'dispatch': 'observed'}
                          for i, r in enumerate(records)],
              'clients': {p: {'dispatch': 'observed', 'returncode': 0, 'stdout': blob(raw_client(p)), 'stderr': blob(b'')}
                          for p in ('native', 'rust')}}
    return bindings, report


class PredicateTests(unittest.TestCase):
    def test_presence_absence_and_duplicates(self):
        expectation = node('{log: {expect_id: 41, expect_ids: [41], no_expect_id: 42, no_expect_ids: [42, 43]}}')
        result = evaluate(True, expectation, log_ids=[41, 41])
        self.assertEqual([a['result'] for a in result], ['pass'] * 4)
        self.assertEqual(result[0]['observed'], [41, 41])

    def test_plural_ids_follow_pinned_go_ftw_all_and_none_semantics(self):
        # go-ftw 2.3.0 runner/check_logs.go uses ContainsAllIds for positives
        # and ContainsAnyId for negatives; check_logs_test.go covers subsets.
        expectation = node('{log: {expect_ids: [41, 42], no_expect_ids: [43, 44]}}')
        result = evaluate(True, expectation, log_ids=[41, 42, 41])
        self.assertEqual([item['result'] for item in result], ['pass', 'pass'])
        failed = evaluate(True, expectation, log_ids=[41, 43])
        self.assertEqual([item['result'] for item in failed], ['fail', 'fail'])

    def test_empty_plural_lists_are_vacuously_satisfied(self):
        expectation = node('{log: {expect_ids: [], no_expect_ids: []}}')
        result = evaluate(True, expectation, log_ids=[])
        self.assertEqual([item['result'] for item in result], ['pass', 'pass'])
        # go-ftw skips both checks when the configured slices are empty; the
        # observed log content cannot turn an empty expectation into failure.
        self.assertEqual(verdict(evaluate(True, expectation, log_ids=[42])), 'pass')
        self.assertEqual(verdict(evaluate(True, expectation)), 'pass')

    def test_observed_empty_is_not_unobserved(self):
        expectation = node('{log: {no_expect_id: 41}}')
        self.assertEqual(verdict(evaluate(True, expectation, log_ids=[])), 'pass')
        self.assertEqual(verdict(evaluate(True, expectation)), 'held')
        self.assertEqual(verdict(evaluate(True, node('{log: {expect_id: 41}}'), log_ids=[])), 'fail')

    def test_status_requires_host_result(self):
        expectation = node('{status: 201}')
        self.assertEqual(verdict(evaluate(True, expectation)), 'held')
        self.assertEqual(verdict(evaluate(True, expectation, host_status=201)), 'pass')
        self.assertEqual(verdict(evaluate(True, expectation, host_status=200)), 'fail')
        for status in (True, 99, 600, '201'):
            self.assertEqual(verdict(evaluate(True, expectation, host_status=status)), 'held')

    def test_unsupported_ambiguous_and_malformed_are_held(self):
        # This is intentionally not a held case: with a complete log channel,
        # a partial expect_ids list is a concrete failed assertion. In pinned
        # go-ftw 2.3.0 runner/check_logs.go, assertLogContains calls
        # ContainsAllIds; its test file covers the missing-member case.
        for value in ('{}', 'null', '{status: [200, 403]}', '{status: 600}',
                      '{log: {expect_id: true}}', '{log: {expect_id: "41"}}',
                      '{log: {expect_ids: 41}}', '{log: {no_expect_ids: [041]}}',
                      '{log: {expect_id: 41, match: "apple.*"}}', '{response_contains: apple}'):
            with self.subTest(value=value):
                self.assertEqual(verdict(evaluate(True, node(value), log_ids=[41])), 'held')
        # A complete observed list makes a partly satisfied plural predicate
        # a real failure (not a hold); pinned go-ftw uses ContainsAllIds.
        positive = evaluate(True, node('{log: {expect_ids: [41, 42]}}'), log_ids=[41])
        self.assertEqual([item['result'] for item in positive], ['fail'])
        self.assertEqual(verdict(positive), 'fail')
        negative = evaluate(True, node('{log: {no_expect_ids: [41, 42]}}'), log_ids=[41])
        self.assertEqual([item['result'] for item in negative], ['fail'])
        self.assertEqual(verdict(negative), 'fail')
        self.assertEqual(verdict(evaluate(False, None)), 'held')
        self.assertEqual(verdict(evaluate(True, node('{log: {no_expect_id: 41}}'), log_ids=[True])), 'held')

    def test_mixed_result_does_not_hide_held_sibling(self):
        result = evaluate(True, node('{log: {expect_id: 41}, status: 200}'), log_ids=[])
        self.assertEqual([a['result'] for a in result], ['fail', 'held'])
        self.assertEqual(verdict(result), 'held')


class AssociationTests(unittest.TestCase):
    def test_two_ordered_stages_score_without_promoting_official_results(self):
        bindings, report = evidence()
        result = score(SOURCE, 'synthetic.yaml', bindings, report)
        self.assertIsNone(result['association_fault'])
        self.assertEqual(result['official_assertions'], 'held')
        self.assertEqual([r['association'] for r in result['rows']], ['bound_local_execution'] * 2)
        for row in result['rows']:
            self.assertEqual(row['local_callback_agreement'], 'equal')
            self.assertEqual([p['result'] for p in row['producers'].values()], ['pass', 'pass'])
        self.assertEqual(result['rows'][1]['producers']['native']['observation']['callback_ids'], [])

    def test_missing_stage_binding_holds_whole_test(self):
        bindings, report = evidence()
        result = score(SOURCE, 'synthetic.yaml', bindings[:1], report)
        self.assertEqual(len(result['rows']), 2)
        self.assertTrue(all(r['association'] == 'held' for r in result['rows']))
        self.assertTrue(all(p['result'] == 'held' for r in result['rows'] for p in r['producers'].values()))

    def test_reordered_bindings_cannot_reorder_original_stages(self):
        bindings, report = evidence()
        result = score(SOURCE, 'synthetic.yaml', list(reversed(bindings)), report)
        self.assertIsNone(result['association_fault'])
        self.assertEqual([r['identity']['stage_ordinal'] for r in result['rows']], [0, 1])

    def test_evidence_faults_cannot_certify_absence(self):
        bindings, baseline = evidence()
        for fault in ('input', 'transport', 'source_snapshot', 'returncode', 'missing_client',
                      'source_order', 'bool_ordinal', 'dispatch', 'identity', 'hash', 'extra_stage',
                      'truncation', 'collapsed_tx', 'phase_order', 'callback_token', 'callback_raw',
                      'phase_error', 'missing_version', 'unbound_message', 'unknown_tag'):
            with self.subTest(fault=fault):
                report = copy.deepcopy(baseline)
                if fault == 'input': report['input'] = blob(b'[]')
                elif fault == 'transport': report['transport'] = blob(b'MEX1')
                elif fault == 'source_snapshot': report['sources_after'] = []
                elif fault == 'returncode': report['clients']['rust']['returncode'] = 2
                elif fault == 'missing_client': del report['clients']['rust']
                elif fault == 'source_order': report['records'].reverse()
                elif fault == 'bool_ordinal': report['records'][0]['execution_ordinal'] = False
                elif fault == 'dispatch': report['records'][1]['dispatch'] = 'held'
                elif fault == 'identity': report['records'][0]['identity']['sha256'] = 'wrong'
                elif fault == 'hash': report['clients']['native']['stdout']['sha256'] = 'wrong'
                else:
                    raw = raw_client('native')
                    if fault == 'extra_stage': raw += b'TX\t2\textra\n'
                    elif fault == 'truncation': raw = raw[:-1]
                    elif fault == 'collapsed_tx': raw = raw.replace(b'native-1', b'native-0')
                    elif fault == 'phase_order': raw = raw.replace(b'CONNECTION', b'LOGGING', 1)
                    elif fault == 'callback_token': raw = raw.replace(b'CALLBACK\tnative-0', b'CALLBACK\tnative-1')
                    elif fault == 'callback_raw': raw = raw.replace(b'CALLBACK\tnative-0\t1\t41', b'CALLBACK\tnative-0\t1\t42')
                    elif fault == 'phase_error': raw = raw.replace(b'CONNECTION\t1', b'CONNECTION\t-1', 1)
                    elif fault == 'missing_version': raw = b'\n'.join(raw.split(b'\n')[1:])
                    elif fault == 'unbound_message': raw += b'MESSAGE\t0\tnative-0\tLOGGING\t0\t41\t1\t61\n'
                    elif fault == 'unknown_tag': raw += b'UNKNOWN\t0\n'
                    report['clients']['native']['stdout'] = blob(raw)
                result = score(SOURCE, 'synthetic.yaml', bindings, report)
                self.assertIsNotNone(result['association_fault'])
                self.assertTrue(all(r['association'] == 'held' for r in result['rows']))
                self.assertTrue(all(p['result'] == 'held' for r in result['rows'] for p in r['producers'].values()))

    def test_actual_failure_not_lost_when_channels_disagree(self):
        bindings, report = evidence()
        raw = raw_client('rust')
        raw = b'\n'.join(line for line in raw.split(b'\n') if not line.startswith(b'CALLBACK'))
        report['clients']['rust']['stdout'] = blob(raw)
        result = score(SOURCE, 'synthetic.yaml', bindings, report)
        first = result['rows'][0]
        self.assertEqual(first['producers']['native']['result'], 'pass')
        self.assertEqual(first['producers']['rust']['result'], 'fail')
        self.assertEqual(first['local_callback_agreement'], 'different')

    def test_malformed_envelopes_remain_held(self):
        bindings, report = evidence()
        for value in ([], None, {'schema': 'other'}):
            self.assertIsNotNone(score(SOURCE, 'synthetic.yaml', bindings, value)['association_fault'])
        for field, value in (('clients', []), ('clients', {'native': []}), ('records', [None, None])):
            bad = copy.deepcopy(report)
            bad[field] = value
            self.assertIsNotNone(score(SOURCE, 'synthetic.yaml', bindings, bad)['association_fault'])

    def test_cli_archives_scores_and_reports_bad_json_without_execution(self):
        from original_predicates import main
        bindings, report = evidence()
        with tempfile.TemporaryDirectory() as tmp:
            paths = [Path(tmp) / name for name in ('source.yaml', 'bindings.json', 'execution.json')]
            paths[0].write_bytes(SOURCE)
            paths[1].write_text(json.dumps(bindings))
            paths[2].write_text(json.dumps(report))
            argv = ['original_predicates.py', *map(str, paths), '--source-path', 'synthetic.yaml']
            output = io.StringIO()
            with patch.object(sys, 'argv', argv), contextlib.redirect_stdout(output):
                main()
            self.assertEqual(json.loads(output.getvalue())['rows'][0]['producers']['native']['result'], 'pass')
            paths[2].write_text('{"input": 1, "input": 2}')
            output = io.StringIO()
            with patch.object(sys, 'argv', argv), contextlib.redirect_stdout(output):
                main()
            self.assertIn('duplicate JSON key', json.loads(output.getvalue())['input_fault'])

    def test_duplicate_json_keys_rejected(self):
        from original_predicates import unique
        with self.assertRaisesRegex(ValueError, 'duplicate JSON'):
            json.loads('{"input": 1, "input": 2}', object_pairs_hook=unique)

    def test_transcript_error_and_input_failure_controls(self):
        raw = raw_client('rust')
        for altered in (raw.replace(b'LOAD\tok', b'LOAD\terror'),
                        raw.replace(b'PHASE\t0', b'PHASE\t1', 1),
                        raw.replace(b'END\t1\trust-1', b'END\t1\trust-0'),
                        raw + b'SUBMIT_REQUEST_BODY\t0\t457272286661696c290a\n'):
            with self.assertRaises(ValueError):
                transcript(altered, 'rust', 2)


if __name__ == '__main__':
    unittest.main()
