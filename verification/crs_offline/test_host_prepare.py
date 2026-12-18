import json
import tempfile
import unittest
from pathlib import Path

import host_prepare

class HostPrepareTests(unittest.TestCase):
    def test_real_reference_reports_hash_bound_partial_facts(self):
        root=Path('/opt/crs-reference')
        if not root.is_dir(): self.skipTest('offline reference unavailable')
        report=host_prepare.prepare(root)
        self.assertEqual(report['status'],'partial_not_effective')
        self.assertFalse(report['execution_performed'])
        self.assertEqual(report['provable_values']['environment.MODSEC_RULE_ENGINE'],'DetectionOnly')
        self.assertEqual(report['provable_values']['environment.BLOCKING_PARANOIA'],4)
        self.assertTrue(report['provable_values']['engine_mode_is_not_derived_from_blocking_paranoia'])
        facts = report['provable_values']
        self.assertEqual(facts['source_sec_rule_engine_directives'], [
            {'source': 'host/modsecurity/modsecurity.conf',
             'directive': 'SecRuleEngine DetectionOnly'}])
        self.assertEqual(facts['blocking_paranoia_is_a_crs_transaction_setting'], 4)
        ordered = facts['source_configuration_directives_in_order']
        self.assertLess(next(i for i, x in enumerate(ordered) if x['source'].endswith('modsecurity.conf')),
                        next(i for i, x in enumerate(ordered) if x['source'].endswith('crs-setup.conf')))
        self.assertIn('host/entrypoint.d/95-configure-rules.sh', report['source_files'])
        self.assertIn('host/docker-entrypoint.sh', report['source_files'])
        self.assertIn('sort -V', '\n'.join(facts['startup_dispatch_contract']))
        self.assertEqual(facts['oracle_load_receipt'],
                         'ModSecurity-nginx v1.0.4 (rules loaded inline/local/remote: 0/872/0)')
        self.assertIn('generated setup_conf_path contents',
                      [item['field'] for item in report['unresolved']])
        self.assertTrue(all(x['manifest_match'] for x in report['source_files'].values()))
        self.assertTrue(report['manifest']['verified'])
        self.assertTrue(report['unresolved'])
        self.assertNotIn('DIRECTORY', facts['startup_references_missing_from_profile'])
        self.assertIn('CRS_DISABLE_PLUGINS', facts['startup_references_missing_from_profile'])
        self.assertIn('MODSEC_DEFAULT_PHASE1_ACTION', facts['startup_references_missing_from_profile'])
        self.assertIn('CONFIG_FILE', facts['startup_references_missing_from_profile'])

    def test_source_and_manifest_substitution_are_both_rejected(self):
        source = Path('/opt/crs-reference')
        if not source.is_dir(): self.skipTest('offline reference unavailable')
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            import shutil
            shutil.copytree(source, root, dirs_exist_ok=True)
            profile = root / 'profile.json'
            profile.write_text(profile.read_text().replace('DetectionOnly', 'On'))
            sums = root / 'SHA256SUMS'
            lines = sums.read_text().splitlines()
            rel = '/opt/crs-reference/profile.json'
            changed = host_prepare.digest(profile)
            sums.write_text('\n'.join((changed + '  ' + rel) if line.split(None, 1)[-1] == rel
                                       else line for line in lines) + '\n')
            report = host_prepare.prepare(root)
            self.assertFalse(report['manifest']['verified'])
            self.assertFalse(report['source_files']['profile.json']['manifest_match'])
            self.assertIsNone(report['provable_values']['environment.MODSEC_RULE_ENGINE'])
            self.assertIsNone(report['provable_values']['environment.BLOCKING_PARANOIA'])
            self.assertTrue(any(x['field'] == 'SHA256SUMS' for x in report['unresolved']))

    def test_tampered_profile_is_not_promoted_as_provable(self):
        source = Path('/opt/crs-reference')
        if not source.is_dir(): self.skipTest('offline reference unavailable')
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            import shutil
            shutil.copytree(source, root, dirs_exist_ok=True)
            profile = root / 'profile.json'
            profile.write_text(profile.read_text().replace('DetectionOnly', 'On'))
            report = host_prepare.prepare(root)
            self.assertFalse(report['source_files']['profile.json']['manifest_match'])
            self.assertIsNone(report['provable_values']['environment.MODSEC_RULE_ENGINE'])
            self.assertIsNone(report['provable_values']['environment.BLOCKING_PARANOIA'])
            self.assertTrue(any('profile.json' in x['field'] for x in report['unresolved']))

    def test_tampered_setup_topology_is_not_promoted(self):
        source = Path('/opt/crs-reference')
        if not source.is_dir(): self.skipTest('offline reference unavailable')
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            import shutil
            shutil.copytree(source, root, dirs_exist_ok=True)
            setup = root / 'host/modsecurity/setup.conf'
            setup.write_text(setup.read_text() + '\nInclude tampered.conf\n')
            report = host_prepare.prepare(root)
            self.assertFalse(report['source_files']['host/modsecurity/setup.conf']['manifest_match'])
            self.assertIsNone(report['provable_values']['setup.template_include_order'])
            self.assertTrue(any(x['field'] == 'setup.template_include_order' for x in report['unresolved']))

    def test_each_startup_source_is_gated_before_aggregate_facts(self):
        source = Path('/opt/crs-reference')
        if not source.is_dir(): self.skipTest('offline reference unavailable')
        for rel in host_prepare.STARTUP_FILES:
            with self.subTest(source=rel), tempfile.TemporaryDirectory() as d:
                root = Path(d)
                import shutil
                shutil.copytree(source, root, dirs_exist_ok=True)
                path = root / rel
                path.write_text(path.read_text() + '\n# unverified change\n')
                report = host_prepare.prepare(root)
                self.assertFalse(report['source_files'][rel]['manifest_match'])
                self.assertIsNone(report['provable_values']['startup_environment_references'])
                self.assertIsNone(report['provable_values']['startup_references_missing_from_profile'])
                self.assertTrue(any(x['field'] == 'startup_environment_references' for x in report['unresolved']))

    def test_tampered_directive_source_is_excluded(self):
        source = Path('/opt/crs-reference')
        if not source.is_dir(): self.skipTest('offline reference unavailable')
        rel = 'host/modsecurity/modsecurity.conf'
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            import shutil
            shutil.copytree(source, root, dirs_exist_ok=True)
            path = root / rel
            path.write_text(path.read_text() + '\nSecRuleEngine On\n')
            report = host_prepare.prepare(root)
            self.assertFalse(report['source_files'][rel]['manifest_match'])
            self.assertNotIn(rel, report['provable_values']['source_configuration_directives'])

    def test_missing_source_is_explicit_blocker(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); (root/'SHA256SUMS').write_text('')
            result=host_prepare.prepare(root)
            self.assertEqual(result['status'],'partial_not_effective')
            self.assertTrue(any('profile.json' in x['field'] for x in result['unresolved']))

if __name__=='__main__': unittest.main()
