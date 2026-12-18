import unittest
import tempfile
from pathlib import Path

from effective_host_profile import MaterializationError, derive, materialize_effective_profile, self_test, verify_sums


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

    def test_materializes_ordered_nested_includes_and_binds_bytes(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / 'ref'
            host = root / 'host/modsecurity'
            host.mkdir(parents=True)
            (host / 'setup.conf').write_text('Include /etc/modsecurity.d/modsecurity.conf\nInclude /etc/modsecurity.d/overrides.conf\n')
            (host / 'modsecurity.conf').write_text('Include /etc/modsecurity.d/nested.conf\nSecRuleEngine DetectionOnly\n')
            (host / 'nested.conf').write_text('SecRequestBodyAccess On\n')
            (host / 'overrides.conf').write_text('SecAuditEngine RelevantOnly\n')
            out = Path(tmp) / 'out'
            receipt = materialize_effective_profile(out, root)
            paths = [item['virtual_path'] for item in receipt['ordered_configuration_sources']]
            self.assertEqual(paths, [
                '/etc/modsecurity.d/setup.conf',
                '/etc/modsecurity.d/modsecurity.conf',
                '/etc/modsecurity.d/nested.conf',
                '/etc/modsecurity.d/overrides.conf',
            ])
            self.assertEqual(len(receipt['tree_fingerprint']), 64)
            rendered = Path(receipt['effective_profile_path']).read_text()
            self.assertIn(str(out / 'etc/modsecurity.d/modsecurity.conf'), rendered)
            self.assertEqual(receipt['effective_profile_sha256'], __import__('hashlib').sha256(Path(receipt['effective_profile_path']).read_bytes()).hexdigest())
            self.assertNotIn('rust_read_receipt', receipt)
            self.assertEqual(receipt['status'], 'materialized')

    def test_duplicate_include_is_preserved_but_active_cycle_is_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / 'ref'
            host = root / 'host/modsecurity'
            host.mkdir(parents=True)
            (host / 'setup.conf').write_text(
                'Include /etc/modsecurity.d/shared.conf\n'
                'Include /etc/modsecurity.d/shared.conf\n')
            (host / 'shared.conf').write_text('SecRuleEngine DetectionOnly\n')
            receipt = materialize_effective_profile(Path(tmp) / 'out', root)
            self.assertEqual([s['virtual_path'] for s in receipt['ordered_configuration_sources']], [
                '/etc/modsecurity.d/setup.conf', '/etc/modsecurity.d/shared.conf',
                '/etc/modsecurity.d/shared.conf'])
            (host / 'shared.conf').write_text('Include /etc/modsecurity.d/setup.conf\n')
            with self.assertRaisesRegex(MaterializationError, 'include cycle'):
                materialize_effective_profile(Path(tmp) / 'cycle-out', root)

    def test_rejects_unmapped_virtual_include(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / 'ref'
            host = root / 'host/modsecurity'
            host.mkdir(parents=True)
            (host / 'setup.conf').write_text('Include /tmp/not-captured.conf\n')
            with self.assertRaisesRegex(MaterializationError, 'outside captured virtual root'):
                materialize_effective_profile(Path(tmp) / 'out', root)


if __name__ == '__main__':
    unittest.main()
