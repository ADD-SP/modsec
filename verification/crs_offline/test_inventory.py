"""Structural inventory identity and failure-retention controls."""

from __future__ import annotations

import tempfile
import unittest
from unittest.mock import patch
from pathlib import Path

from inventory import inventory


class InventoryTests(unittest.TestCase):
    def test_nested_duplicate_labels_keep_distinct_file_and_ordinal_identity(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            raw = ("rule_id: 4\ntests:\n- test_id: same\n  stages:\n"
                   "  - input: {method: GET}\n    output: {status: 200}\n"
                   "  - input: {method: POST}\n    output: {status: 403}\n"
                   "- test_id: same\n  stages: [{input: {method: GET}}]\n").encode()
            (root / "a").mkdir(); (root / "b").mkdir()
            (root / "a" / "case.yaml").write_bytes(raw)
            (root / "b" / "case.yaml").write_bytes(raw)
            result = inventory(root)
            again = inventory(root)
        self.assertEqual(result, again)
        self.assertEqual([f["path"] for f in result["files"]], ["a/case.yaml", "b/case.yaml"])
        self.assertEqual(result["test_entry_count"], 4)
        first, second = result["files"]
        self.assertEqual([t["test_id"] for t in first["tests"]], ["same", "same"])
        self.assertEqual(first["tests"][0]["identity"], {
            "path": "a/case.yaml", "ordinal": 0, "sha256": first["sha256"]})
        self.assertEqual(first["tests"][1]["identity"]["ordinal"], 1)
        self.assertEqual(first["tests"][0]["stages"][1]["identity"], {
            "path": "a/case.yaml", "ordinal": 0, "sha256": first["sha256"], "stage_ordinal": 1})
        self.assertEqual([s["ordinal"] for s in first["tests"][0]["stages"]], [0, 1])
        self.assertEqual(first["tests"][0]["stages"][0]["expectation"], {"status": 200})
        self.assertEqual(first["sha256"], second["sha256"])
        self.assertNotEqual(first["path"], second["path"])

    def test_invalid_fixture_retained_as_parse_error_and_reordering_is_stable(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "z.yml").write_text("tests: [\n", encoding="utf-8")
            (root / "a.yml").write_text("tests: []\n", encoding="utf-8")
            initial = inventory(root)
            (root / "m.yml").write_text("tests: [{test_id: x, stages: [{input: {}, output: {x: 1}}]}]\n", encoding="utf-8")
            reordered = inventory(root)
        self.assertEqual([f["path"] for f in initial["files"]], ["a.yml", "z.yml"])
        self.assertEqual(reordered["files"][2]["path"], "z.yml")
        bad = reordered["files"][2]
        self.assertEqual(bad["status"], "parse_error")
        self.assertTrue(bad["sha256"])
        self.assertIn("error", bad)

    def test_empty_and_missing_directory(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            result = inventory(Path(directory))
        self.assertEqual((result["yaml_file_count"], result["test_entry_count"], result["stage_input_count"]), (0, 0, 0))
        with self.assertRaisesRegex(ValueError, "does not exist"):
            inventory(Path("/definitely/not/a/crs-fixture-directory"))

    def test_unsupported_schema_and_disappearing_read_are_retained(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            unsupported = root / "unsupported.yaml"
            disappearing = root / "gone.yaml"
            unsupported.write_text("tests: 7\n", encoding="utf-8")
            disappearing.write_text("tests: []\n", encoding="utf-8")
            original = Path.read_bytes

            def read(path: Path) -> bytes:
                if path == disappearing:
                    raise FileNotFoundError("vanished during inventory")
                return original(path)

            with patch.object(Path, "read_bytes", read):
                rows = inventory(root)["files"]
        self.assertEqual([row["status"] for row in rows], ["read_error", "unsupported"])
        self.assertIn("vanished", rows[0]["error"])
        self.assertIn("tests", rows[1]["error"])


if __name__ == "__main__":
    unittest.main()
