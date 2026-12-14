import tempfile
import unittest
from pathlib import Path

import profile as crs_profile


class ProfileTests(unittest.TestCase):
    def test_emits_setup_then_complete_ordered_rule_list(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / 'rules').mkdir()
            (root / 'crs-setup.conf.example').touch()
            for name in crs_profile.RULES:
                (root / 'rules' / name).touch()
            out = root / 'profile.conf'
            crs_profile.write_profile(root, out)
            lines = out.read_text().splitlines()
            self.assertEqual(lines[0], f'Include {root / "crs-setup.conf.example"}')
            self.assertEqual(lines[1:], [f'Include {root / "rules" / name}' for name in crs_profile.RULES])
            self.assertEqual(len(lines) - 1, 27)
