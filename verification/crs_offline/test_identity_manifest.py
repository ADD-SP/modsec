"""Synthetic, load-only identity manifest positive and negative controls."""
import tempfile
import unittest
from pathlib import Path

import identity_manifest as im


class IdentityManifestTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.crs = self.root / "crs"
        (self.crs / "rules").mkdir(parents=True)
        (self.crs / "crs-setup.conf.example").write_bytes(b"fruit setup\n")
        for name in im.profile.RULES:
            (self.crs / "rules" / name).write_bytes(("fruit:" + name).encode())
        self.installed = self.root / "modsecurity.conf-recommended"
        self.installed.write_bytes(b"fruit installed setup\n")

    def tearDown(self):
        self.tmp.cleanup()

    def test_identity_is_ordered_strong_and_does_not_claim_reads(self):
        manifest = im.build(self.crs, self.installed)
        reads = [manifest["installed_source"], *manifest["ordered_profile_sources"]]
        self.assertEqual(len(reads), 29)
        self.assertTrue(im.verify_reads(manifest, reads))
        self.assertEqual(manifest["mode"], "load-only")
        self.assertEqual(manifest["claims"]["native_source_reads"], "not observed")
        self.assertIn("13107200", " ".join(manifest["profile"]))

    def test_changed_missing_and_reordered_reads_fail(self):
        manifest = im.build(self.crs, self.installed)
        reads = [manifest["installed_source"], *manifest["ordered_profile_sources"]]
        changed = [dict(x) for x in reads]
        changed[1]["sha256"] = "0" * 64
        self.assertFalse(im.verify_reads(manifest, changed))
        self.assertFalse(im.verify_reads(manifest, reads[:-1]))
        reordered = reads[:]
        reordered[1], reordered[2] = reordered[2], reordered[1]
        self.assertFalse(im.verify_reads(manifest, reordered))


if __name__ == "__main__":
    unittest.main()
