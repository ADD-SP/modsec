import tempfile
import subprocess
import unittest
from unittest.mock import patch
from pathlib import Path

from source_provenance import PINNED, inspect


class SourceProvenanceTests(unittest.TestCase):
    def make_pinned_repo(self, root):
        subprocess.run(["git", "init", "-q", str(root)], check=True)
        subprocess.run(["git", "-C", str(root), "config", "user.email", "test@example.invalid"], check=True)
        subprocess.run(["git", "-C", str(root), "config", "user.name", "Test"], check=True)
        (root / "fixture.yaml").write_text("tests: []\n")
        subprocess.run(["git", "-C", str(root), "add", "fixture.yaml"], check=True)
        subprocess.run(["git", "-C", str(root), "commit", "-qm", "fixture"], check=True)
        return subprocess.run(["git", "-C", str(root), "rev-parse", "HEAD"], check=True,
                              capture_output=True, text=True).stdout.strip()

    def test_pinned_head_is_verified_only_for_clean_worktree(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            commit = self.make_pinned_repo(root)
            with patch("source_provenance.PINNED", commit):
                clean = inspect(root)
            self.assertEqual(clean["status"], "verified_commit")
            self.assertTrue(clean["clean_worktree"])
            (root / "fixture.yaml").write_text("tests: [modified]\n")
            with patch("source_provenance.PINNED", commit):
                dirty = inspect(root)
            self.assertEqual(dirty["observed_git_head"], commit)
            self.assertEqual(dirty["status"], "held_provenance_unverified")
            self.assertFalse(dirty["clean_worktree"])

    def test_untracked_file_prevents_verified_provenance(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            commit = self.make_pinned_repo(root)
            (root / "untracked.yaml").write_text("tests: []\n")
            with patch("source_provenance.PINNED", commit):
                report = inspect(root)
            self.assertEqual(report["status"], "held_provenance_unverified")
            self.assertFalse(report["clean_worktree"])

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
