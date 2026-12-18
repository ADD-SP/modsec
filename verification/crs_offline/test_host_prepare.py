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
        self.assertIn('host/entrypoint.d/95-configure-rules.sh', report['source_files'])
        self.assertIn('generated setup_conf_path contents',
                      [item['field'] for item in report['unresolved']])
        self.assertTrue(all(x['manifest_match'] for x in report['source_files'].values()))
        self.assertTrue(report['unresolved'])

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

    def test_missing_source_is_explicit_blocker(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); (root/'SHA256SUMS').write_text('')
            result=host_prepare.prepare(root)
            self.assertEqual(result['status'],'partial_not_effective')
            self.assertTrue(any('profile.json' in x['field'] for x in result['unresolved']))

if __name__=='__main__': unittest.main()
