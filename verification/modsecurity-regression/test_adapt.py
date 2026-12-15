import json
import hashlib
import tempfile
import unittest
import contextlib
import io
from pathlib import Path

from adapt import extract, main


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
        self.assertEqual(record["case_id"], "sample.json#1")
        self.assertEqual(record["source"], "sample.json")
        self.assertEqual(record["ordinal"], 1)
        self.assertEqual(len(record["source_sha256"]), 64)

    def test_relative_path_ordinals_disambiguate_duplicate_names_and_labels(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            a, b = root / "a" / "case.json", root / "b" / "case.json"
            a.parent.mkdir(); b.parent.mkdir()
            fixtures = [{"label": "same", "expected": {"fruit": "apple"}},
                        {"label": "same", "expected": {"fruit": "pear"}}]
            a.write_text(json.dumps(fixtures), encoding="utf-8")
            b.write_text(json.dumps([fixtures[0]]), encoding="utf-8")
            left = extract(a, root)
            right = extract(b, root)
            self.assertEqual([r["case_id"] for r in left], ["a/case.json#1", "a/case.json#2"])
            self.assertEqual(right[0]["case_id"], "b/case.json#1")
            self.assertEqual(left[0]["metadata"]["label"], "same")
            self.assertEqual(left[0]["expected"], fixtures[0]["expected"])
            self.assertEqual(left[0]["source_sha256"], hashlib.sha256(a.read_bytes()).hexdigest())

    def test_invalid_json_and_failed_read_are_file_errors(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "invalid.json"
            path.write_text("not json", encoding="utf-8")
            with self.assertRaises(json.JSONDecodeError):
                extract(path)
            with self.assertRaises(OSError):
                extract(path.parent / "missing.json")

    def test_inventory_order_is_deterministic(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            paths = [root / "z.json", root / "a.json"]
            for path in paths:
                path.write_text('[{"expected": {"label": "apple"}}]', encoding="utf-8")
            sorted_paths = sorted((p.resolve() for p in paths), key=lambda p: p.as_posix())
            one = [r["case_id"] for p in sorted_paths for r in extract(p, root)]
            two = [r["case_id"] for p in sorted_paths for r in extract(p, root)]
            self.assertEqual(one, two)
            self.assertEqual(one, ["a.json#1", "z.json#1"])

    def test_cli_ids_do_not_depend_on_other_invocation_files(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            a, b = root / "a" / "case.json", root / "b" / "case.json"
            a.parent.mkdir(); b.parent.mkdir()
            a.write_text('[{"expected": {"label": "apple"}}]', encoding="utf-8")
            b.write_text('[{"expected": {"label": "pear"}}]', encoding="utf-8")

            def invoke(files):
                output = io.StringIO()
                with contextlib.redirect_stdout(output):
                    status = main(["--root", str(root), *map(str, files)])
                return status, [json.loads(line) for line in output.getvalue().splitlines()]

            status_alone, alone = invoke([a])
            status_with_peer, together = invoke([a, b])
            self.assertEqual((status_alone, status_with_peer), (0, 0))
            self.assertEqual(alone[0]["case_id"], "a/case.json#1")
            self.assertEqual(alone[0]["case_id"], together[0]["case_id"])

    def test_rejects_missing_expected_instead_of_weakening_assertion(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "bad.json"
            path.write_text('[{"rules": []}]', encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "no upstream expected"):
                extract(path)

    def test_retains_complete_upstream_case_metadata(self):
        fixture = [{
            "rules": ["SecRuleEngine On"], "request": {"method": "GET"},
            "expected": {"http_code": 200}, "enabled": True,
            "version_min": "3.0.0", "version_max": "3.1.0",
            "url": "https://example.invalid/case", "github_issue": 123,
            "resource": "fixture.dat",
        }]
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "sample.json"
            path.write_text(json.dumps(fixture), encoding="utf-8")
            record = extract(path)[0]
        self.assertEqual(record["metadata"], fixture[0])


if __name__ == "__main__":
    unittest.main()
