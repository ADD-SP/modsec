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

    def test_missing_source_is_explicit_blocker(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); (root/'SHA256SUMS').write_text('')
            result=host_prepare.prepare(root)
            self.assertEqual(result['status'],'partial_not_effective')
            self.assertTrue(any('profile.json' in x['field'] for x in result['unresolved']))

if __name__=='__main__': unittest.main()
