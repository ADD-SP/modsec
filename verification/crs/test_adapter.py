"""Behavioral tests for the offline CRS fixture transport."""
import json
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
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

    def test_reports_unknown_assertion_fields_at_each_level(self):
        test = {"mystery_test": True, "stages": [{"input": {}, "extra_stage": 1,
                "output": {"status": 403, "extra_output": "kept"}}]}
        self.assertEqual(adapter.unsupported(test), [
            "unsupported test assertion/field mystery_test",
            "stage 0: unsupported stage assertion/field extra_stage",
            "stage 0: unsupported output assertion/field extra_output",
        ])

    def test_reports_malformed_case(self):
        self.assertEqual(adapter.unsupported({"stages": []}), ["missing or invalid stages list"])

    def test_reports_malformed_input_and_assertion_value_shapes(self):
        test = {"stages": [{"input": "GET /", "output": {
            "status": "403", "log": {"expect_ids": "123", "match_regex": ["valid", 1]}
        }}]}
        self.assertEqual(adapter.unsupported(test), [
            "stage 0: input is not a mapping",
            "stage 0: status expectation is not an integer",
            "stage 0: expect_ids expectation is not a list",
            "stage 0: match_regex expectation is not a string or string list",
        ])

    def test_malformed_meta_and_test_are_explicit_and_raw_is_preserved(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / "case.yaml"
            path.write_text("ignored", encoding="utf-8")
            with patch.object(adapter.yaml, "safe_load", return_value={"meta": "bad", "tests": ["raw test"]}):
                record = next(adapter.records(root))
        self.assertIsNone(record["rule_id"])
        self.assertEqual(record["raw"], "raw test")
        self.assertEqual(record["unsupported"], ["test is not a mapping"])

    def test_mapping_test_preserves_unknown_assertion_and_malformed_meta(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "case.yaml").write_text("ignored", encoding="utf-8")
            test = {"test_id": 9, "mystery_assertion": {"expected": 1},
                    "stages": [{"input": {}}]}
            with patch.object(adapter.yaml, "safe_load",
                              return_value={"meta": ["bad"], "tests": [test]}):
                record = next(adapter.records(root))
        self.assertEqual(record["raw"], test)
        self.assertEqual(record["unsupported"], [
            "unsupported test assertion/field mystery_assertion",
            "fixture meta is not a mapping",
        ])

    def test_parse_error_is_recorded_and_batch_continues(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "a.yaml").write_text("bad", encoding="utf-8")
            (root / "b.yaml").write_text("good", encoding="utf-8")
            def safe_load(stream):
                if stream.read() == "bad":
                    raise adapter.yaml.YAMLError("invalid YAML")
                return {"meta": {}, "tests": [{"test_id": 2, "stages": [{"input": {}}]}]}
            with patch.object(adapter.yaml, "safe_load", side_effect=safe_load):
                result = list(adapter.records(root))
        self.assertEqual(len(result), 2)
        self.assertIn("parse/read error", result[0]["unsupported"][0])
        self.assertEqual(result[1]["test_id"], 2)

    def test_symlinked_directories_are_reported_without_following(self):
        with tempfile.TemporaryDirectory() as directory, tempfile.TemporaryDirectory() as outside:
            root = Path(directory)
            external = Path(outside)
            (external / "hidden.yaml").write_text("tests: []", encoding="utf-8")
            (root / "linked").symlink_to(external, target_is_directory=True)
            result = list(adapter.records(root))
        self.assertEqual(len(result), 1)
        self.assertEqual(result[0]["fixture"], "linked")
        self.assertEqual(result[0]["unsupported"], ["symlink fixture not read"])

    def test_symlink_suite_root_is_rejected_by_api_and_cli(self):
        with tempfile.TemporaryDirectory() as directory, tempfile.TemporaryDirectory() as outside:
            parent = Path(directory)
            external = Path(outside)
            (external / "visible.yaml").write_text("tests: []", encoding="utf-8")
            link = parent / "suite-link"
            link.symlink_to(external, target_is_directory=True)

            self.assertEqual(list(adapter.records(link)), [{
                "fixture": ".",
                "unsupported": ["suite root is a symlink; refusing to follow it"],
            }])
            result = subprocess.run(
                [sys.executable, str(Path(adapter.__file__)), str(link)],
                capture_output=True,
                text=True,
            )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("suite root must not be a symlink", result.stderr)
        self.assertEqual(result.stdout, "")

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
