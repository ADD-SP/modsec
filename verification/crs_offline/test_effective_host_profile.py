import unittest

from effective_host_profile import derive, self_test, verify_sums


class EffectiveHostProfileTests(unittest.TestCase):
    def test_pinned_artifact_known_answers_and_checksum_inventory(self):
        self_test()
        result = derive()
        profile = result['effective_profile_maximum']
        self.assertEqual(profile['SecRuleEngine'], 'DetectionOnly')
        self.assertEqual(profile['BLOCKING_PARANOIA'], 4)
        self.assertEqual(profile['crs_setup_values']['arg_length']['value'], '400')
        self.assertIn('host/modsecurity/modsecurity.conf', profile['static_include_order'])
        self.assertTrue(any('plugins/*-config.conf' in x for x in result['unresolved']))
        self.assertGreater(len(verify_sums()), 1000)

    def test_distinguishes_engine_mode_from_blocking_threshold(self):
        profile = derive()['effective_profile_maximum']
        self.assertEqual(profile['MODSEC_RULE_ENGINE_environment'], 'DetectionOnly')
        self.assertEqual(profile['BLOCKING_PARANOIA'], 4)
        self.assertIn('does not enable', derive()['interpretation'])


if __name__ == '__main__':
    unittest.main()
