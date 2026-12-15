"""Harmless mocked-child KATs for native batch identity and failure attribution."""
import contextlib
import hashlib
import io
import json
import pathlib
import sys
import tempfile
import unittest
import subprocess
from unittest.mock import patch

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import run_batch


class BatchInventoryTests(unittest.TestCase):
    def test_http_expectation_requires_consistent_source_aware_observation(self):
        expected = {"http_code": 200}
        cases = [
            ({"observed_http_code": 200, "http_status_observation":
              {"status": None, "source": "unavailable_host_status"}}, "unavailable_evidence"),
            ({"observed_http_code": 200, "http_status_observation":
              {"status": 403, "source": "public_intervention"}}, "unavailable_evidence"),
            ({"observed_http_code": 200, "http_status_observation":
              {"status": 200, "source": "unknown"}}, "unavailable_evidence"),
            ({"observed_http_code": 200, "http_status_observation":
              {"status": 200, "source": "supplied_host_status"}}, "matched"),
            ({"observed_http_code": 200}, "matched"),  # legacy children remain supported
            ({"observed_http_code": 403, "http_status_observation":
              {"status": 403, "source": "public_intervention"}}, "mismatch"),
            ({"observed_http_code": None, "http_status_observation":
              {"status": None, "source": "unavailable_host_status"}}, "unavailable_evidence"),
        ]
        for observation, expected_result in cases:
            with self.subTest(observation=observation):
                result = run_batch.account_expected_keys(expected, observation)["http_code"]
                self.assertEqual(result["assertion"], expected_result)

    def invoke(self, root, side_effect):
        output = io.StringIO()
        with patch.object(sys, "argv", ["run_batch.py", str(root)]), \
                patch.object(run_batch.subprocess, "run", side_effect=side_effect), \
                contextlib.redirect_stdout(output):
            self.assertEqual(run_batch.main(), 0)
        return [json.loads(line) for line in output.getvalue().splitlines()]

    def test_duplicate_basenames_and_late_child_failure_keep_distinct_identity(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            records = [{"title": "harmless first"}, {"title": "harmless late"}]
            paths = [root / "one" / "same.json", root / "two" / "same.json"]
            for path in paths:
                path.parent.mkdir()
                path.write_text(json.dumps(records), encoding="utf-8")
            import subprocess
            ok = subprocess.CompletedProcess([], 0, '{"stages":[],"observed_http_code":200}', "")
            late = subprocess.CompletedProcess([], 7, "", "mock child failure")
            rows = self.invoke(root, [ok, late, ok, ok])
            cases = rows[:-1]
            self.assertEqual([c["relative_path"] for c in cases],
                             ["one/same.json", "one/same.json", "two/same.json", "two/same.json"])
            self.assertEqual([c["ordinal"] for c in cases], [0, 1, 0, 1])
            self.assertEqual(cases[0]["source_sha256"], hashlib.sha256(paths[0].read_bytes()).hexdigest())
            self.assertEqual(cases[1]["status"], "failure")
            self.assertEqual(cases[1]["raw_case"], records[1])
            self.assertEqual(cases[2]["status"], "observed")
            self.assertEqual(rows[-1]["summary"]["cases"], 4)

    def test_nonzero_child_with_valid_observation_keeps_assertion_and_identity(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            record = {"expected": {"http_code": 403}, "title": "fruit"}
            path = root / "fruit.json"
            path.write_text(json.dumps([record, {"expected": {"http_code": 200}}]), encoding="utf-8")
            child = subprocess.CompletedProcess([], 1,
                json.dumps({"stages": [], "observed_http_code": 403,
                            "http_status_observation": {"status": 403, "source": "public_intervention"}}),
                "assertion failed")
            next_child = subprocess.CompletedProcess([], 0,
                json.dumps({"stages": [], "observed_http_code": 200}), "")
            rows = self.invoke(root, [child, next_child])
            first, second = rows[:-1]
            self.assertEqual(first["ordinal"], 0)
            self.assertEqual(first["status"], "failure")
            self.assertEqual(first["execution"], "child_nonzero_result_valid")
            self.assertEqual(first["expected_key_dispositions"]["http_code"]["assertion"], "matched")
            self.assertEqual(first["child_exit_code"], 1)
            self.assertEqual(first["child_output"]["stderr"]["text"], "assertion failed")
            self.assertEqual(second["ordinal"], 1)
            self.assertEqual(second["status"], "observed")

    def test_invalid_source_is_file_failure_and_invalid_child_result_is_case_failure(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "broken.json").write_bytes(b"not json")
            (root / "case.json").write_text('[{"title":"harmless"}]', encoding="utf-8")
            import subprocess
            bad_stdout = '{"truncated":' + ('x' * 17_000)
            malformed = subprocess.CompletedProcess([], 0, bad_stdout, "child diagnostic")
            rows = self.invoke(root, [malformed])
            self.assertEqual(rows[0]["failure_scope"], "file")
            self.assertEqual(rows[0]["relative_path"], "broken.json")
            self.assertEqual(rows[1]["category"], "malformed_child_result")
            self.assertEqual(rows[1]["failure_scope"], "case")
            self.assertEqual(rows[1]["ordinal"], 0)
            evidence = rows[1]["child_output"]
            self.assertTrue(evidence["stdout"]["truncated"])
            self.assertEqual(len(evidence["stdout"]["text"]), 16_384)
            self.assertEqual(evidence["stdout"]["sha256"], hashlib.sha256(
                bad_stdout.encode("utf-8", errors="surrogatepass")).hexdigest())
            self.assertEqual(evidence["stderr"]["text"], "child diagnostic")
            self.assertFalse(evidence["stderr"]["truncated"])
            # Multibyte output must honor the cap in encoded bytes, while the
            # retained snippet remains valid JSON text and full-stream digest.
            multibyte = "界" * 6_000
            bounded = run_batch.child_output_evidence(multibyte)
            encoded_snippet = bounded["text"].encode("utf-8")
            self.assertLessEqual(len(encoded_snippet), 16_384)
            self.assertTrue(bounded["truncated"])
            self.assertEqual(bounded["bytes"], len(multibyte.encode("utf-8")))
            self.assertEqual(bounded["sha256"], hashlib.sha256(multibyte.encode("utf-8")).hexdigest())
            self.assertEqual(rows[-1]["summary"]["cases"], 2)

    def test_launch_and_timeout_failures_belong_to_declared_cases(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "labels.json").write_text('[{"title":"first"},{"title":"second"}]',
                                               encoding="utf-8")
            rows = self.invoke(root, [OSError("launcher absent"), subprocess.TimeoutExpired("child", 1)])
            cases = rows[:-1]
            self.assertEqual([case["ordinal"] for case in cases], [0, 1])
            self.assertEqual([case["category"] for case in cases],
                             ["child_launch_failure", "child_timeout"])
            self.assertEqual([case["raw_case"]["title"] for case in cases], ["first", "second"])

    def test_non_object_and_non_array_stages_are_malformed_child_results(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "cases.json").write_text('[{},{}]', encoding="utf-8")
            rows = self.invoke(root, [
                subprocess.CompletedProcess([], 0, '[]', ""),
                subprocess.CompletedProcess([], 0, '{"stages":null}', ""),
            ])
            cases = rows[:-1]
            self.assertEqual([case["category"] for case in cases],
                             ["malformed_child_result", "malformed_child_result"])
            self.assertEqual([case["failure_scope"] for case in cases], ["case", "case"])
            self.assertEqual([case["execution"] for case in cases],
                             ["child_exit_zero_result_invalid"] * 2)
            self.assertEqual([case["child_output"]["stdout"]["text"] for case in cases],
                             ["[]", '{"stages":null}'])

    def test_nonzero_child_json_diagnostic_remains_process_failure(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "cases.json").write_text('[{"title":"case"}]', encoding="utf-8")
            rows = self.invoke(root, [subprocess.CompletedProcess(
                [], 23, '{"diagnostic":"load failed"}', "child load failure")])
            case = rows[0]
            self.assertEqual(case["status"], "failure")
            self.assertEqual(case["execution"], "child_nonzero_exit")
            self.assertEqual(case["execution_disposition"], "execution_failed")
            self.assertEqual(case["failure_scope"], "case")
            self.assertEqual(case["child_output"]["stdout"]["text"],
                             '{"diagnostic":"load failed"}')
            self.assertEqual(case["reason"], "child load failure")


if __name__ == "__main__":
    unittest.main()
