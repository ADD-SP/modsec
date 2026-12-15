import json
import tempfile
import unittest
from pathlib import Path

import initial_manifest
import profile

README = '''Make sure ModSecurity is in DetectionOnly mode.
SecAction "id:900005,\\
 phase:1,\\
 ctl:ruleEngine=DetectionOnly,\\
 ctl:ruleRemoveById=910000,\\
 setvar:tx.blocking_paranoia_level=4,\\
 setvar:tx.crs_validate_utf8_encoding=1,\\
 setvar:tx.arg_name_length=100,\\
 setvar:tx.arg_length=400,\\
 setvar:tx.total_arg_length=64000,\\
 setvar:tx.max_num_args=255,\\
 setvar:tx.max_file_size=64100,\\
 setvar:tx.combined_file_sizes=65535"
'''

class InitialManifestKAT(unittest.TestCase):
    def fixture(self, root):
        (root / 'rules').mkdir()
        (root / 'tests/regression').mkdir(parents=True)
        (root / 'crs-setup.conf.example').write_text('setup\n')
        for name in profile.RULES:
            (root / 'rules' / name).write_text(name + '\n')
        (root / 'tests/regression/README.md').write_text(README)
        (root / 'tests/regression/conftest.py').write_text("config = parser.add_argument('--config', default='modsec2-apache')\n")
        (root / 'tests/regression/config.ini').write_text('[modsec3-nginx]\nlog_location_linux = tests/logs/modsec3-nginx/error.log\n[modsec2-apache]\n')
        return root

    def test_observed_order_drift_rejected_and_ordered_control_accepted(self):
        with tempfile.TemporaryDirectory() as d:
            root = self.fixture(Path(d)); out = root / 'm.json'
            expected = ['crs-setup.conf.example', *[f'rules/{n}' for n in profile.RULES]]
            ordered_profile = ''.join(f'Include {root / name}\n' for name in expected)
            self.assertEqual(initial_manifest.validate_profile_text(
                ordered_profile, root.resolve(), expected), expected)
            initial_manifest.create(root, out)
            drifted_profile = ''.join(f'Include {root / name}\n'
                                      for name in reversed(expected))
            with self.assertRaises(ValueError):
                initial_manifest.validate_profile_text(
                    drifted_profile, root.resolve(), expected)
            with self.assertRaises(ValueError):
                initial_manifest.validate_profile_text(
                    ''.join(f'Include {root / name}\n' for name in expected[:-1]),
                    root.resolve(), expected)
            with self.assertRaises(ValueError):
                initial_manifest.create(root, out, observed_order=expected[:-1])

    def test_missing_harness_config_fails_closed(self):
        with tempfile.TemporaryDirectory() as d:
            root = self.fixture(Path(d))
            (root / 'tests/regression/config.ini').unlink()
            with self.assertRaises(FileNotFoundError):
                initial_manifest.create(root, root / 'm.json')

    def test_wrong_version_and_changed_setting_or_harness_selection_rejected(self):
        with tempfile.TemporaryDirectory() as d:
            root = self.fixture(Path(d)); out = root / 'm.json'
            with self.assertRaises(ValueError):
                initial_manifest.create(root, out, '9.9')
            readme = root / 'tests/regression/README.md'
            readme.write_text(README.replace('arg_length=400', 'arg_length=401'))
            with self.assertRaises(ValueError):
                initial_manifest.create(root, out)
            readme.write_text(README)
            readme.write_text(README.replace('ruleEngine=DetectionOnly', 'ruleEngine=On'))
            with self.assertRaises(ValueError):
                initial_manifest.create(root, out)
            readme.write_text(README)
            config = root / 'tests/regression/config.ini'
            config.write_text(config.read_text().replace('modsec3-nginx', 'modsec3-other'))
            with self.assertRaises(ValueError):
                initial_manifest.create(root, out)

if __name__ == '__main__':
    unittest.main()
