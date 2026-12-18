import tempfile
import subprocess
import unittest
import hashlib
import json
from unittest.mock import patch
from pathlib import Path

import source_provenance
from source_provenance import PINNED, inspect


class SourceProvenanceTests(unittest.TestCase):
    def make_reference(self, root, files):
        reference = root / "reference"
        reference.mkdir()
        lines = []
        for name, content in files.items():
            lines.append(f"{hashlib.sha256(content).hexdigest()}  {name}")
        (reference / "SHA256SUMS").write_text("\n".join(lines) + "\n")
        (reference / "profile.json").write_text(json.dumps({
            "crs_commit": "af4996c059bb1bdfc269f685b5c816d33027f242",
            "crs_archive_sha256": "e3e97e79466a68fac2648ed9058c8780bc87be28b084322fa53886ffd5567ce0"}))
        return reference

    def inspect_fixture(self, tree, reference):
        manifest_pin = hashlib.sha256((reference / "SHA256SUMS").read_bytes()).hexdigest()
        with patch.object(source_provenance, "PINNED_MANIFEST", manifest_pin):
            return inspect(tree, reference)

    def test_manifest_route_accepts_exact_export_without_git(self):
        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory); tree = base / "tree"; tree.mkdir()
            files = {"rules/example.conf": b"SecRuleEngine On\n", "tests/a.yaml": b"tests: []\n"}
            for name, data in files.items():
                path = tree / name; path.parent.mkdir(parents=True, exist_ok=True); path.write_bytes(data)
            report = self.inspect_fixture(tree, self.make_reference(base, files))
            self.assertEqual(report["status"], "verified_pinned_archive_tree")
            self.assertFalse(report["git_verified"])
            self.assertTrue(report["archive_manifest_verified"])
            self.assertEqual(report["manifest_file_count"], 2)

    def test_manifest_route_fails_closed_for_add_change_missing_and_bad_pin(self):
        for mutation in ("add", "change", "missing", "pin"):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as directory:
                base = Path(directory); tree = base / "tree"; tree.mkdir()
                files = {"a.yaml": b"original"}
                (tree / "a.yaml").write_bytes(files["a.yaml"])
                ref = self.make_reference(base, files)
                if mutation == "add": (tree / "extra").write_bytes(b"extra")
                if mutation == "change": (tree / "a.yaml").write_bytes(b"changed")
                if mutation == "missing": (tree / "a.yaml").unlink()
                if mutation == "pin":
                    profile = json.loads((ref / "profile.json").read_text()); profile["crs_archive_sha256"] = "0" * 64
                    (ref / "profile.json").write_text(json.dumps(profile))
                report = self.inspect_fixture(tree, ref)
                self.assertEqual(report["status"], "held_provenance_unverified")
                if mutation == "add": self.assertEqual(report["extra_files"], ["extra"])
                if mutation == "change": self.assertEqual(report["changed_files"], ["a.yaml"])
                if mutation == "missing": self.assertEqual(report["missing_files"], ["a.yaml"])

    def test_manifest_substitution_is_rejected_even_if_tree_and_profile_are_rewritten(self):
        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory); tree = base / "tree"; tree.mkdir()
            original = {"a.yaml": b"original"}
            (tree / "a.yaml").write_bytes(original["a.yaml"])
            ref = self.make_reference(base, original)
            pinned_manifest = hashlib.sha256((ref / "SHA256SUMS").read_bytes()).hexdigest()
            (tree / "a.yaml").write_bytes(b"substituted")
            (ref / "SHA256SUMS").write_text(f"{hashlib.sha256(b'substituted').hexdigest()}  a.yaml\n")
            # Archive/profile pins remain unchanged; the attacker cannot also
            # replace the independently trusted code-level manifest digest.
            with patch.object(source_provenance, "PINNED_MANIFEST", pinned_manifest):
                report = inspect(tree, ref)
            self.assertEqual(report["status"], "held_provenance_unverified")
            self.assertFalse(report["archive_manifest_verified"])
            self.assertIn("trusted manifest pin", report["manifest_error"])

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
