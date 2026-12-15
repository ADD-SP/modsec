"""Synthetic fruit-only KATs for lossless fixture discovery."""
import base64
import json
import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import extract


class ExtractionTests(unittest.TestCase):
    def test_good_bad_good_and_presence_types_are_retained(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            (root / "operators").mkdir()
            (root / "transformations").mkdir()
            (root / "operators" / "same.json").write_text(
                '[{"fruit":"apple"},42,{"nil":null,"empty":"","false":false,"int":3,"text":"3"}]')
            (root / "transformations" / "same.json").write_text('[{"fruit":"pear"}]')
            (root / "operators" / "bad.json").write_bytes(b'{bad')
            rows, sources, ledger = extract.extract(root, "synthetic-rev")
            self.assertEqual([row["ordinal"] for row in rows], [0, 2, 0])
            self.assertEqual([row["source"] for row in rows],
                             ["operators/same.json", "operators/same.json", "transformations/same.json"])
            value = rows[1]["case"]
            self.assertNotIn("absent", value)
            self.assertIsNone(value["nil"])
            self.assertEqual(value["empty"], "")
            self.assertIs(value["false"], False)
            self.assertEqual(value["int"], 3)
            self.assertEqual(value["text"], "3")
            bad = next(file for file in ledger["files"] if file["path"] == "operators/bad.json")
            self.assertEqual(bad["failure_category"], "malformed_json")
            self.assertEqual(base64.b64decode(bad["raw_bytes_base64"]), b"{bad")
            self.assertEqual(ledger["source_revision"], "synthetic-rev")
            self.assertEqual(ledger["counts"]["unresolved_cases"], 1)
            self.assertEqual(len(sources), 2)

    def test_non_array_is_explicitly_unsupported_not_empty(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            (root / "operators").mkdir()
            (root / "transformations").mkdir()
            (root / "operators" / "fruit.json").write_text('{"fruit":"plum"}')
            _, _, ledger = extract.extract(root)
            entry = next(item for item in ledger["files"] if item["path"] == "operators/fruit.json")
            self.assertEqual(entry["status"], "unsupported")
            self.assertEqual(entry["failure_category"], "unsupported_root_type")
            self.assertIsNone(entry["case_count"])


if __name__ == "__main__":
    unittest.main()
