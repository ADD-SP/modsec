"""Tests for the fixture inventory's structural counting and failure behavior."""

from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from inventory import inventory


class InventoryTests(unittest.TestCase):
    def test_counts_case_entries_and_all_ordered_stages(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "one.yaml").write_text(
                "tests:\n"
                "  - test_id: 1\n"
                "    stages:\n"
                "      - input: {}\n"
                "      - input: {}\n"
                "  - test_id: 2\n"
                "    stages:\n"
                "      - input: {}\n",
                encoding="utf-8",
            )
            (root / "ignored.txt").write_text("test_id: 99\n", encoding="utf-8")

            result = inventory(root)

        self.assertEqual(result["yaml_file_count"], 1)
        self.assertEqual(result["test_entry_count"], 2)
        self.assertEqual(result["stage_input_count"], 3)
        self.assertEqual(result["files"][0]["path"], "one.yaml")
        self.assertEqual(len(result["files"][0]["sha256"]), 64)

    def test_empty_fixture_directory_is_valid_boundary(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            result = inventory(Path(directory))

        self.assertEqual(result["yaml_file_count"], 0)
        self.assertEqual(result["test_entry_count"], 0)
        self.assertEqual(result["stage_input_count"], 0)

    def test_missing_fixture_directory_is_error(self) -> None:
        with self.assertRaisesRegex(ValueError, "does not exist"):
            inventory(Path("/definitely/not/a/crs-fixture-directory"))


if __name__ == "__main__":
    unittest.main()
