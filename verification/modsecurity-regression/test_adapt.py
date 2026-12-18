import json
import hashlib
import tempfile
import unittest
import contextlib
import io
from unittest.mock import patch
from pathlib import Path

from adapt import extract, main, stage, CaseFailures


class ExtractTests(unittest.TestCase):
    def test_numeric_version_preserves_original_lexeme_without_rewriting_input(self):
        for token in ('1.10', '1e0', '1E+00', '2', '-0.0'):
            raw = '[{"request":{"http_version":' + token + '},"expected":{"http_code":200},"rules":[]}]'
            with tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / 'version.json'
                path.write_text(raw)
                r = extract(path)[0]
                self.assertEqual(path.read_text(), raw)
            self.assertEqual(r['request_http_version_token'], token)
            self.assertEqual(r['metadata'], json.loads(raw)[0])
            self.assertEqual(r['expected'], {'http_code':200})

    def test_upstream_header_object_projects_duplicate_members_as_ordered_pairs(self):
        # YAJL's regression consumer iterates object members into a vector of
        # pairs, and the runner adds them in that vector order. JSON dicts lose
        # duplicate names, so exercise the actual upstream shape as raw JSON.
        raw = ('[{"rules":["SecRuleEngine On"],"request":{"method":"GET",'
               '"headers":{"Fruit":"apple","fRuIt":"pear",'
               '"Fruit":"plum","Control":"melon"}},'
               '"expected":{"http_code":200}}]')
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "synthetic.json"
            path.write_text(raw, encoding="utf-8")
            record = extract(path)[0]
        self.assertEqual(record["input"]["request"]["headers"], [
            ["Fruit", "apple"], ["fRuIt", "pear"],
            ["Fruit", "plum"], ["Control", "melon"],
        ])
        self.assertEqual(record["metadata"]["request"]["headers"],
                         record["input"]["request"]["headers"])
        self.assertEqual(record["actual"], {"status": "not_run"})
        self.assertEqual(record["assertion"], "not_run")

    def test_duplicate_non_header_keys_and_unsupported_header_values_reject(self):
        cases = [
            '[{"rules":[],"rules":[],"expected":{}}]',
            '[{"request":{"headers":{"Fruit":1}},"expected":{}}]',
        ]
        with tempfile.TemporaryDirectory() as directory:
            for index, raw in enumerate(cases):
                path = Path(directory) / f"bad-{index}.json"
                path.write_text(raw, encoding="utf-8")
                with self.subTest(raw=raw), self.assertRaises(ValueError):
                    extract(path)

    def test_header_pair_order_and_duplicates_survive_adapter_projection(self):
        # JSON object members cannot represent repeated header names; the
        # regression schema's ordered pair list can. Exercise only inert labels.
        headers = [["Fruit", "apple"], ["fRuIt", "pear"], ["Other", "plum"]]
        fixture = [{"rules": ["SecRuleEngine On"],
                    "request": {"method": "GET", "headers": headers},
                    "expected": {"http_code": 200}}]
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "synthetic.json"
            path.write_text(json.dumps(fixture), encoding="utf-8")
            record = extract(path)[0]
            projected = json.loads(json.dumps(record["input"]["request"]))
        self.assertEqual(projected["headers"], headers)
        self.assertEqual([h[0] for h in projected["headers"]],
                         ["Fruit", "fRuIt", "Other"])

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

    def test_presence_distinguishes_missing_from_explicit_null(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "null.json"
            path.write_text('[{"expected":null,"request":null}]', encoding="utf-8")
            record = extract(path)[0]
        self.assertTrue(record["input_presence"]["request"])
        self.assertIsNone(record["input"]["request"])
        self.assertFalse(record["input_presence"]["rules"])
        self.assertIsNone(record["expected"])

    def test_bad_case_does_not_discard_good_siblings_and_totals_reconcile(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / "mix.json"
            path.write_text('[{"expected":1},{"request":{}},{"expected":null}]', encoding="utf-8")
            with self.assertRaises(CaseFailures) as caught:
                extract(path, root)
            self.assertEqual([r["ordinal"] for r in caught.exception.records], [1, 3])
            entry, records = stage(path, root)
            self.assertEqual(entry["status"], "partial")
            self.assertEqual((entry["original"], entry["supported"], entry["failed"]), (3, 2, 1))
            self.assertEqual(entry["original"], entry["supported"] + entry["failed"])
            self.assertEqual(records[1]["case_id"], "mix.json#3")

    def test_empty_list_and_malformed_and_mocked_read_error_are_distinct(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            empty, malformed, unreadable = root / "empty.json", root / "bad.json", root / "io.json"
            empty.write_text("[]", encoding="utf-8")
            malformed.write_text("{", encoding="utf-8")
            self.assertEqual(stage(empty, root)[0]["status"], "empty")
            self.assertEqual(stage(malformed, root)[0]["status"], "malformed")
            original = Path.read_bytes
            def mocked(path):
                if path == unreadable:
                    raise OSError("deterministic mocked read failure")
                return original(path)
            with patch.object(Path, "read_bytes", mocked):
                entry, records = stage(unreadable, root)
            self.assertEqual(entry["status"], "read_error")
            self.assertIsNone(entry["original"])
            self.assertEqual(records, [])

    def test_same_basename_paths_remain_distinct(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            paths = [root / "a" / "case.json", root / "b" / "case.json"]
            for path in paths:
                path.parent.mkdir()
                path.write_text('[{"expected":1}]', encoding="utf-8")
            ids = [stage(p, root)[1][0]["case_id"] for p in paths]
            self.assertEqual(ids, ["a/case.json#1", "b/case.json#1"])


if __name__ == "__main__":
    unittest.main()
