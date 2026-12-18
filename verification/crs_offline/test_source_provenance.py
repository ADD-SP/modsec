import tempfile
import unittest
from pathlib import Path

from source_provenance import PINNED, inspect


class SourceProvenanceTests(unittest.TestCase):
    def test_missing_git_metadata_is_held_and_fingerprinted(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "version.txt").write_text("4.31.0")
            report = inspect(root)
            self.assertEqual(report["required_commit"], PINNED)
            self.assertEqual(report["status"], "held_provenance_unverified")
            self.assertIsNone(report["observed_git_head"])
            self.assertEqual(report["tree_file_count"], 1)
            self.assertEqual(len(report["deterministic_tree_sha256"]), 64)

    def test_tree_fingerprint_changes_when_source_changes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "fixture.yaml"
            source.write_text("tests: []\n")
            first = inspect(root)["deterministic_tree_sha256"]
            source.write_text("tests: [changed]\n")
            self.assertNotEqual(first, inspect(root)["deterministic_tree_sha256"])


if __name__ == "__main__":
    unittest.main()
