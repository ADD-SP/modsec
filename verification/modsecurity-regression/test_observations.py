"""Known-answer and fault controls independent of corpus expected strings."""
import unittest
import observations


class ObservationContractTests(unittest.TestCase):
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
