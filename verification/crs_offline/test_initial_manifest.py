import json, tempfile, unittest
from pathlib import Path
import initial_manifest, profile

class InitialManifestKAT(unittest.TestCase):
 def fixture(self, root, version='4.31.0', config=True):
  (root/'rules').mkdir(); (root/'tests/regression').mkdir(parents=True)
  (root/'crs-setup.conf.example').write_text('setup\n')
  for n in profile.RULES: (root/'rules'/n).write_text(n+'\n')
  (root/'tests/regression/README.md').write_text('DetectionOnly')
  (root/'tests/regression/conftest.py').write_text("default='modsec2-apache'")
  if config: (root/'tests/regression/config.ini').write_text('[modsec3-nginx]\nlog_location_linux = tests/logs/modsec3-nginx/error.log\n')
  return root
 def test_order_drift_is_detected(self):
  with tempfile.TemporaryDirectory() as d:
   r=Path(d); self.fixture(r); out=r/'m.json'; initial_manifest.create(r,out)
   m=json.loads(out.read_text()); self.assertEqual(m['ordered_includes'][1:], [f'rules/{n}' for n in profile.RULES])
   reordered=list(profile.RULES); reordered.reverse(); self.assertNotEqual(reordered, m['ordered_includes'][1:])
 def test_missing_configuration_fails_closed(self):
  with tempfile.TemporaryDirectory() as d:
   r=self.fixture(Path(d),config=False)
   with self.assertRaises(FileNotFoundError): initial_manifest.create(r,r/'m.json')
 def test_wrong_version_is_not_claimed(self):
  with tempfile.TemporaryDirectory() as d:
   r=self.fixture(Path(d),version='9.9'); out=r/'m.json'; initial_manifest.create(r,out)
   with self.assertRaises(ValueError): initial_manifest.create(r,out,'9.9')
   (r/'tests/regression/config.ini').write_text('[modsec3-nginx]\nlog_location_linux = wrong.log\n')
   with self.assertRaises(ValueError): initial_manifest.create(r,out)
