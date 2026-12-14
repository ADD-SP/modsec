"""Offline regression checks for the public-API fixture adapter."""
import json
import os
import pathlib
import subprocess
import tempfile
import unittest

HERE = pathlib.Path(__file__).parent
FIXTURE = pathlib.Path("/opt/modsecurity-3.0.17/test/test-cases/regression/action-block.json")
SCRIPT = HERE / "run_fixture.py"


@unittest.skipUnless(FIXTURE.exists(), "official local fixture corpus is unavailable")
class RunnerTests(unittest.TestCase):
    def run_record(self, record, index="0"):
        with tempfile.NamedTemporaryFile("w", encoding="utf-8") as f:
            json.dump([record], f)
            f.flush()
            return subprocess.run(["python3", str(SCRIPT), f.name, index], text=True,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    def test_known_answer_match(self):
        cases = json.loads(FIXTURE.read_text())
        result = subprocess.run(["python3", str(SCRIPT), str(FIXTURE), "1"], text=True,
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertEqual(result.returncode, 0, result.stderr)
        observed = json.loads(result.stdout)
        self.assertEqual(observed["expected_http_code"], 400)
        self.assertEqual(observed["observed_http_code"], 400)
        self.assertIn("request_headers", [stage["stage"] for stage in observed["stages"]])

    def test_wrong_expected_status_fails(self):
        record = json.loads(FIXTURE.read_text())[1]
        record["expected"]["http_code"] = 403
        result = self.run_record(record)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("expected HTTP 403, observed 400", result.stderr)

    def test_actual_response_status_reaches_native_phase(self):
        record = json.loads(FIXTURE.read_text())[1]
        record["rules"] = ["SecRuleEngine On", 'SecRule RESPONSE_STATUS "@streq 201" "id:998877,phase:3,deny,status:418"']
        record["response"]["status"] = 201
        record["expected"]["http_code"] = 418
        result = self.run_record(record)
        self.assertEqual(result.returncode, 0, result.stderr)
        observed = json.loads(result.stdout)
        self.assertEqual(observed["observed_http_code"], 418)
        response_stage = next(stage for stage in observed["stages"] if stage["stage"] == "response_headers")
        self.assertTrue(response_stage["intervention"])
        self.assertEqual(response_stage["status"], 418)

    def test_malformed_response_status_fails_closed(self):
        record = json.loads(FIXTURE.read_text())[1]
        record["response"]["status"] = True
        result = self.run_record(record)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("expected integer HTTP status", result.stderr)

    def test_malformed_body_fails_closed(self):
        record = json.loads(FIXTURE.read_text())[1]
        record["request"]["body"] = "not-an-array"
        result = self.run_record(record)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("expected array of strings", result.stderr)

    def test_missing_native_runner_is_actionable(self):
        record = json.loads(FIXTURE.read_text())[1]
        with tempfile.TemporaryDirectory() as directory:
            env = os.environ.copy()
            env["MODSEC_REFERENCE_RUNNER"] = str(pathlib.Path(directory) / "missing")
            with tempfile.NamedTemporaryFile("w", encoding="utf-8") as f:
                json.dump([record], f)
                f.flush()
                result = subprocess.run(["python3", str(SCRIPT), f.name, "0"], env=env,
                                        text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("compile it first with:", result.stderr)
        self.assertNotIn("Traceback", result.stderr)


if __name__ == "__main__":
    unittest.main()
