"""Offline stage-adapter known answers; no corpus or network is involved."""
import subprocess
import tempfile
import unittest
from pathlib import Path

from adapter import FixtureError, parse_fixture
from engine_stage import encode


class StageKatTests(unittest.TestCase):
    def test_valid_round_trips_through_adapter_encoder_and_rust(self):
        root = Path(__file__).resolve().parents[2]
        runner = root / "target/debug/modsec-unit-replay"
        if not runner.is_file():
            self.skipTest("build verification/unit-replay before running KAT")
        source = b'''tests:\n- test_id: valid\n  stages:\n  - input: {method: GET, uri: /, response_status: 200, response_headers: [[X, ok]], response_body: fine}\n'''
        with tempfile.TemporaryDirectory() as d:
            fixture = Path(d) / "fixture.yaml"
            fixture.write_bytes(source)
            cases = parse_fixture(source, fixture.name)
            self.assertEqual(cases[0].stages[0].input["response_status"], 200)
            wire, unsupported = encode(b"SecRuleEngine On\n", fixture, "valid")
            self.assertEqual(unsupported, [])
            result = subprocess.run([str(runner), "--stage"], input=wire, capture_output=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        self.assertIn(b"LOAD\tok\t1", result.stdout)
        self.assertIn(b"STAGE\t0\tRESPONSE_HEADERS", result.stdout)
        self.assertIn(b"STAGE\t0\tRESPONSE_BODY", result.stdout)

    def test_invalid_yaml_is_rejected_by_both_layers(self):
        raw = b"tests: [\n"
        with self.assertRaises(FixtureError):
            parse_fixture(raw, "bad.yaml")
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "bad.yaml"
            path.write_bytes(raw)
            with self.assertRaises(FixtureError):
                encode(b"", path, "x")

    def test_missing_method_is_rejected_by_encoder(self):
        self.assertEqual(parse_fixture(b"tests: [{test_id: x, stages: [{input: {uri: /}}]}]")[0].stages[0].input, {"uri": "/"})
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "missing.yaml"
            path.write_text("tests: [{test_id: x, stages: [{input: {uri: /}}]}]")
            with self.assertRaisesRegex(ValueError, "missing method"):
                encode(b"", path, "x")

    def test_phase_five_runs_after_prior_intervention_and_load_failure_is_distinct(self):
        root = Path(__file__).resolve().parents[2]
        runner = root / "target/debug/modsec-unit-replay"
        if not runner.is_file():
            self.skipTest("build verification/unit-replay before running KAT")
        source = b"""tests:
- test_id: logging
  stages:
  - input: {method: POST, uri: /}
"""
        rules = (b'SecRuleEngine On\n'
                 b'SecRule REQUEST_METHOD "@streq POST" "id:73901,phase:1,deny,status:403"\n'
                 b'SecRule REQUEST_METHOD "@streq POST" "id:73902,phase:5,pass,log"\n')
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "case.yaml"
            fixture.write_bytes(source)
            wire, unsupported = encode(rules, fixture, "logging")
            self.assertEqual(unsupported, [])
            result = subprocess.run([str(runner), "--stage"], input=wire, capture_output=True, check=False)
            failed = subprocess.run(
                [str(runner), "--stage"],
                input=b"RULES\t" + b"53656352756c65456e67696e65204f6e0a53656352756c6520626164" + b"\n",
                capture_output=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        output = result.stdout.decode()
        self.assertIn("STAGE\t0\tHEADERS\tDeny", output)
        self.assertIn("STAGE\t0\tLOGGING\t", output)
        self.assertIn("audit=false", output)
        self.assertIn("73901,73902", output)
        self.assertNotEqual(failed.returncode, 0)
        self.assertIn(b"LOAD\terror\t", failed.stdout)
        self.assertNotIn(b"STAGE\t0\tLOGGING", failed.stdout)

    def test_orphan_response_and_unknown_fields_are_not_lost(self):
        raw = b"""tests:
- test_id: x
  stages:
  - input: {method: GET, response_body: body, mystery: value}
    output: {status: 200}
"""
        parsed = parse_fixture(raw)[0].stages[0]
        self.assertEqual(parsed.input["response_body"], "body")
        self.assertEqual(parsed.input["mystery"], "value")
        self.assertEqual(parsed.predictions, {"status": 200})
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "orphan.yaml"
            path.write_bytes(raw)
            wire, unsupported = encode(b"SecRuleEngine On\n", path, "x")
        self.assertEqual(unsupported, ["stage_0:mystery", "stage_0:response_body", "stage_0:assertions_not_evaluated"])
        runner = Path(__file__).resolve().parents[2] / "target/debug/modsec-unit-replay"
        if not runner.is_file():
            self.skipTest("build verification/unit-replay before running KAT")
        result = subprocess.run([str(runner), "--stage"], input=wire, capture_output=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        self.assertIn(b"LOAD\tok\t1", result.stdout)
        self.assertIn(b"STAGE\t0\tHEADERS", result.stdout)

    def test_malformed_headers_fail_in_encoder(self):
        raw = b"tests: [{test_id: x, stages: [{input: {method: GET, headers: [broken]}}]}]"
        self.assertEqual(len(parse_fixture(raw)[0].stages), 1)
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "malformed.yaml"
            path.write_bytes(raw)
            with self.assertRaisesRegex(ValueError, "malformed header pair"):
                encode(b"", path, "x")


if __name__ == "__main__":
    unittest.main()
