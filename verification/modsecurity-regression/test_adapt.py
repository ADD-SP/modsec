import json
import tempfile
import unittest
from pathlib import Path

from adapt import extract


class ExtractTests(unittest.TestCase):
    def test_preserves_fixture_input_and_assertion_and_marks_unrun(self):
        fixture = [{"rules": ["SecRuleEngine On"], "request": {"method": "GET"},
                    "expected": {"http_code": 200, "log": {"no_expect_ids": [44]}}}]
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "sample.json"
            path.write_text(json.dumps(fixture), encoding="utf-8")
            record = extract(path)[0]
        self.assertEqual(record["input"]["rules"], fixture[0]["rules"])
        self.assertEqual(record["input"]["request"], fixture[0]["request"])
        self.assertEqual(record["expected"], fixture[0]["expected"])
        self.assertEqual(record["actual"], {"status": "not_run"})
        self.assertEqual(record["assertion"], "not_run")
        self.assertEqual(record["case_id"], "sample.json:1")

    def test_rejects_missing_expected_instead_of_weakening_assertion(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "bad.json"
            path.write_text('[{"rules": []}]', encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "no upstream expected"):
                extract(path)


if __name__ == "__main__":
    unittest.main()
