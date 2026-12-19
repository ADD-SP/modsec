"""Known-answer and fault controls independent of corpus expected strings."""
import unittest
import observations


class ObservationContractTests(unittest.TestCase):
    def test_common_ordinary_predicate_scores_native_and_rust_records(self):
        for side in ('native', 'rust'):
            for records, pattern, expected in [
                ([dict(message='actual pear', data=None)], 'pear', 'passed'),
                ([dict(message='actual pear', data=None)], 'apple', 'failed'),
                ([], 'pear', 'failed')]:
                actual = dict(kind='execution', http_code=200, debug=None, error=None,
                              ordinary_log_records=records)
                check = observations.assertions({'debug_log':pattern}, actual, side,
                                                lambda p,s:p in s)['debug_log']
                self.assertEqual(check['outcome'], expected)
                self.assertEqual(check['subject_contract'], 'actual_public_ordinary_record_fields')
                self.assertFalse(check['compatibility_claim'])
        # Missing channel stays unavailable; captured empty is a negative match.
        missing = dict(kind='execution', debug=None, error=None)
        self.assertIsNone(observations.ordinary_log_predicate('pear', missing, lambda p,s:p in s)[0])

    def test_public_debug_success_failure_and_empty_are_real_predicates(self):
        actual = dict(kind='acceptance', http_code=200, debug='actual pear', error=None)
        for pattern, verdict in [('pear', 'passed'), ('apple', 'failed'), ('', 'passed')]:
            checks = observations.assertions({'debug_log': pattern}, actual, 'rust', lambda p, s: p in s)
            self.assertEqual(checks['debug_log']['outcome'], verdict)
            self.assertEqual(checks['debug_log']['observed'], 'actual pear')
            self.assertFalse(checks['debug_log']['compatibility_claim'])
        checks = observations.assertions({'error_log': 'pear', 'audit_log': 'pear'}, actual, 'rust', lambda p, s: p in s)
        self.assertEqual(checks['error_log']['outcome'], 'held')
        self.assertEqual(checks['audit_log']['outcome'], 'held')

    def test_native_error_audit_and_lossless_bytes_have_independent_subjects(self):
        actual = dict(kind='execution', http_code=200, debug='', error='pear\udcff', audit='')
        subjects = []
        checks = observations.assertions({'error_log': 'pear', 'audit_log': 'apple'}, actual, 'native', lambda p, s: subjects.append(s) or p in s)
        self.assertEqual(checks['error_log']['outcome'], 'passed')
        self.assertEqual(checks['audit_log']['outcome'], 'failed')
        self.assertIn(b'pear\xff', subjects)
        self.assertEqual(checks['audit_log']['observed'], '')

    def test_classifications_fail_closed_on_cardinality_and_unknown_encoding(self):
        self.assertEqual(observations.decode_classifications(b'0\n1\n?\n'.hex(), 3), ['0', '1', '?'])
        for encoded, count in [('zz', 0), ('30', 2), (b'2\n'.hex(), 1)]:
            with self.assertRaises(ValueError):
                observations.decode_classifications(encoded, count)

    def test_disruptive_and_ordinary_association_never_uses_rule_id_alone(self):
        native = {'messages': ['3:71:70656172::'], 'all_retained_messages': ['3:71:0:70656172::', '3:71:1:6170706c65::']}
        rust = {'messages': ['3:71:70656172::', '3:71:6170706c65::'], 'message_classifications': ['0', '1']}
        ordinary, _, classified = observations.compare_messages(native, rust)
        self.assertEqual((ordinary, classified), ('same', 'same'))
        rust['message_classifications'] = ['1', '0']
        self.assertEqual(observations.compare_messages(native, rust)[0], 'different')
        rust['message_classifications'] = ['?', '1']
        self.assertEqual(observations.compare_messages(native, rust)[0], 'held')

    def test_redirect_metadata_is_not_an_invented_upstream_assertion(self):
        for side, stages in [('native', [{'url':'/pear'}, {'url':'/apple'}]),
                             ('rust', [{'path_utf8_hex':b'/pear'.hex()}, {'path_utf8_hex':b'/apple'.hex()}])]:
            actual = dict(kind='execution', http_code=302, debug='', error='', stages=stages)
            for expected, supplemental in [('/pear/apple', 'passed'), ('/wrong', 'failed')]:
                c = observations.assertions({'redirect_url':expected}, actual, side, lambda p,s:p in s)['redirect_url']
                self.assertEqual(c['outcome'], 'not_asserted')
                self.assertEqual(c['observed'], '/pear/apple')
                self.assertEqual(c['supplemental_exact_outcome'], supplemental)


class ExecutionEvidenceTests(unittest.TestCase):
    def test_typed_error_is_observed_but_continuation_is_not(self):
        error = dict(kind='stage_execution_error', attempted='request_body',
                     completed=[dict(stage='request_headers', result='continue')],
                     skipped=['response_headers', 'response_body', 'logging'],
                     error_observation=dict(origin='engine_phase', type='TransactionError::State', debug='State(MissingVariable("pear"))'))
        evidence = observations.execution_evidence(error)
        self.assertEqual(evidence['termination'], 'typed_engine_error_observed')
        self.assertEqual(evidence['continuation'], 'unobserved')
        self.assertEqual(len(evidence['completed']), 1)
        checks = observations.assertions({'http_code': 200}, error, 'rust', lambda p,s:p in s)
        self.assertEqual(checks['http_code']['outcome'], 'held')
        # Display text alone must never be used to infer a Rust variant.
        del error['error_observation']
        error['failed'] = 'request_body:State(MissingVariable("pear"))'
        self.assertEqual(observations.execution_evidence(error)['termination'], 'untyped_error_recorded')
        self.assertEqual(observations.execution_evidence({})['termination'], 'unobserved')

    def test_host_error_is_not_engine_rejection(self):
        actual = dict(kind='stage_execution_error', error_observation=dict(origin='host_attachment', display='already attached'))
        self.assertEqual(observations.execution_evidence(actual)['termination'], 'host_attachment_error_observed')
        self.assertEqual(observations.execution_evidence(dict(kind='load_rejection'))['termination'], 'load_rejection_observed')
        self.assertEqual(observations.execution_evidence(dict(kind='acceptance'))['termination'], 'all_phases_observed')

class BenignSelectionTests(unittest.TestCase):
    def test_followup_selection_is_fixed_and_excludes_other_incomplete_inputs(self):
        import paired
        self.assertEqual(len(paired.BENIGN_INCOMPLETE_CASES), 16)
        self.assertIn('variable-TIME_SEC.json#1', paired.BENIGN_INCOMPLETE_CASES)
        self.assertIn('collection-resource.json#2', paired.BENIGN_INCOMPLETE_CASES)
        self.assertTrue(all(not case.startswith(('operator-', 'rule-', 'issue-960',
                                                'variable-XML', 'variable-MULTIPART',
                                                'config-'))
                            for case in paired.BENIGN_INCOMPLETE_CASES))

class MetadataSnapshotTests(unittest.TestCase):
    def test_empty_missing_and_mutated_metadata_are_not_conflated(self):
        import copy
        n = dict(public_host_observations=[['metadata_snapshot', 'logging']], audit=None)
        r = copy.deepcopy(n)
        self.assertEqual(observations.compare_host_channels(n,r)['message_metadata']['logging'], 'same')
        self.assertIsNone(observations.compare_host_channels(n,r)['audit']['raw_equal'])
        r['public_host_observations'] = []
        self.assertEqual(observations.compare_host_channels(n,r)['message_metadata']['logging'], 'held')
        row = ['message_metadata','logging','856','5',b'pear'.hex(),b'2'.hex(),'3','4']
        n['public_host_observations'].append(row)
        r = copy.deepcopy(n)
        self.assertEqual(observations.compare_host_channels(n,r)['message_metadata']['logging'], 'same')
        r['public_host_observations'][1][3] = '4'
        self.assertEqual(observations.compare_host_channels(n,r)['message_metadata']['logging'], 'different')
        r['public_host_observations'][1].pop()
        with self.assertRaises(ValueError):
            observations.compare_host_channels(n,r)


class ConfiguredAuditTests(unittest.TestCase):
    def actual(self):
        return dict(kind='execution', http_code=200, audit='synthetic candidate',
                    public_host_observations=[['audit_destination', b'/tmp/fruit'.hex()], ['audit_candidate', b'synthetic candidate'.hex()]])

    def test_real_file_lossless_empty_absent_and_predicate_inequality(self):
        for effects, present, subject in [([], False, b''),
                ([dict(path='/tmp/fruit', bytes_hex='')], True, b''),
                ([dict(path='/tmp/fruit', bytes_hex=b'pear\xff'.hex())], True, b'pear\xff')]:
            actual = self.actual()
            observations.configured_audit_observation(actual, effects)
            self.assertEqual(actual['audit_serializer_candidate'], 'synthetic candidate')
            self.assertEqual(actual['audit'].encode('utf-8', 'surrogateescape'), subject)
            self.assertEqual(actual['audit_capture']['file_present'], present)
            check = observations.assertions({'audit_log':'apple'}, actual, 'rust', lambda p,s:p in s)['audit_log']
            self.assertTrue(check['available'])
            self.assertEqual(check['outcome'], 'failed')
            self.assertEqual(check['capture']['source'], 'isolated_configured_file')

    def test_missing_duplicate_and_corrupt_capture_fail_closed(self):
        for frames, effects in [([], []),
                ([['audit_destination', 'zz']], []),
                (self.actual()['public_host_observations'] * 2, []),
                (self.actual()['public_host_observations'], [dict(path='/tmp/fruit', bytes_hex='zz')]),
                (self.actual()['public_host_observations'], [dict(path='/tmp/fruit', bytes_hex='')] * 2)]:
            actual = self.actual()
            actual['public_host_observations'] = frames
            with self.assertRaises(ValueError):
                observations.configured_audit_observation(actual, effects)
            self.assertIsNone(actual['audit'])


    def test_engine_failure_preserves_actual_file_predicate(self):
        actual = self.actual()
        actual['kind'] = 'stage_execution_error'
        observations.configured_audit_observation(actual, [])
        check = observations.assertions({'audit_log': 'apple'}, actual, 'rust', lambda p,s:p in s)['audit_log']
        self.assertEqual(check['outcome'], 'failed')
        self.assertTrue(check['available'])
        self.assertFalse(check['capture']['file_present'])
        self.assertEqual(check['execution_kind'], 'stage_execution_error')
        self.assertEqual(check['subject_contract'], 'isolated_configured_file')
        observations.configured_audit_observation(actual, [dict(path='/tmp/fruit', bytes_hex=b'apple'.hex())])
        check = observations.assertions({'audit_log': 'apple'}, actual, 'rust', lambda p,s:p in s)['audit_log']
        self.assertEqual(check['outcome'], 'passed')
        self.assertEqual(check['execution_kind'], 'stage_execution_error')
