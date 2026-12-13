"""Behavioral tests for the offline CRS fixture transport."""
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import adapter


class AdapterTests(unittest.TestCase):
    def test_preserves_stage_inputs_and_expectations(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "case.yaml").write_text(
                """meta:\n  rule_id: 123\ntests:\n  - test_id: 7\n    desc: keep me\n    stages:\n      - input:\n          dest: ""\n          headers:\n            Host: example.test\n          method: GET\n          uri: /?x=a%20b\n        output:\n          status: 403\n          log:\n            expect_ids: [123]\n            no_match_regex: [noise]\n""",
                encoding="utf-8",
            )
            record = next(adapter.records(root))
        self.assertEqual(record["rule_id"], 123)
        self.assertEqual(record["test_id"], 7)
        self.assertEqual(record["stages"][0]["input"]["uri"], "/?x=a%20b")
        self.assertEqual(record["stages"][0]["output"]["status"], 403)
        self.assertEqual(record["stages"][0]["output"]["log"]["expect_ids"], [123])
        self.assertEqual(record["unsupported"], [])

    def test_reports_unsupported_assertion_without_dropping_it(self):
        test = {"stages": [{"input": {}, "output": {"log": {"contains": ["x"]}}}]}
        self.assertEqual(adapter.unsupported(test), ["stage 0: unsupported log assertion contains"])

    def test_reports_malformed_case(self):
        self.assertEqual(adapter.unsupported({"stages": []}), ["missing or invalid stages list"])

    def test_cli_emits_all_records_as_json_lines(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "a.yaml").write_text(
                "meta: {rule_id: 3}\ntests: [{test_id: 4, stages: [{input: {}, output: {status: 200}}]}]\n",
                encoding="utf-8",
            )
            result = subprocess.run(
                [sys.executable, str(Path(adapter.__file__)), str(root)],
                check=True,
                capture_output=True,
                text=True,
            )
        record = json.loads(result.stdout)
        self.assertEqual(record["fixture"], "a.yaml")
        self.assertEqual(record["rule_id"], 3)
        self.assertEqual(record["test_id"], 4)
        self.assertEqual(record["stages"][0]["output"]["status"], 200)


if __name__ == "__main__":
    unittest.main()
