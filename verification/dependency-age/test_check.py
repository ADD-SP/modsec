import json
import tempfile
import unittest
from pathlib import Path

import check


class AgeCheckerTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.lock = self.root / "Cargo.lock"
        self.evidence = self.root / "evidence.json"
        self.lock.write_text('''version = 4\n[[package]]\nname = "app"\nversion = "1.0.0"\n\n[[package]]\nname = "serde"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n''')

    def tearDown(self):
        self.temp.cleanup()

    def evidence_for(self, when):
        self.evidence.write_text(json.dumps({"serde 1.0.0": {"source": "crates.io", "published_at": when}}))

    def test_registry_only_and_strict_boundary(self):
        self.evidence_for("2026-12-01T12:00:00Z")
        packages, failures = check.check(self.lock, self.evidence, "2026-12-15T12:00:00Z")
        self.assertEqual(packages, [("serde", "1.0.0")])
        self.assertEqual(len(failures), 1)  # exactly 336h is rejected

    def test_older_publication_passes(self):
        self.evidence_for("2026-12-01T11:59:59Z")
        _, failures = check.check(self.lock, self.evidence, "2026-12-15T12:00:00Z")
        self.assertEqual(failures, [])

    def test_missing_evidence_fails_closed(self):
        self.evidence.write_text("{}")
        _, failures = check.check(self.lock, self.evidence, "2026-12-15T12:00:00Z")
        self.assertIn("missing publication evidence", failures[0])

    def test_non_utc_time_rejected(self):
        with self.assertRaises(ValueError):
            check.utc("2026-12-15T12:00:00")


if __name__ == "__main__":
    unittest.main()
