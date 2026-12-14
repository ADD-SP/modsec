"""Offline smoke replay against the supplied authentic CRS fixture tree."""
import os
import unittest
from pathlib import Path

from replay import replay
from adapter import evaluate_log_ids, parse_fixture


class NativeReplayTests(unittest.TestCase):
    @unittest.skipUnless(Path("/opt/owasp-crs-4.31.0/tests/regression/tests/REQUEST-944-APPLICATION-ATTACK-JAVA/944140.yaml").is_file(), "CRS fixture tree unavailable")
    def test_benign_stage_log_id_judgement_and_controls(self):
        fixture = Path("/opt/owasp-crs-4.31.0/tests/regression/tests/REQUEST-944-APPLICATION-ATTACK-JAVA/944140.yaml")
        rules = Path(os.environ.get("CRS_REPLAY_RULES", "/tmp/crs.conf"))
        runner = Path(os.environ.get("CRS_REPLAY_RUNNER", "/tmp/nrunner"))
        result = replay(fixture, rules, runner, "16")
        self.assertEqual(result["expected_log_ids"], [])
        self.assertEqual(result["unexpected_log_ids"], [944140])
        self.assertEqual(result["observed_log_ids"], [])
        self.assertEqual(result["log_assertion_failures"], [])
        self.assertNotIn("headers", result["unsupported_input_fields"])
        case = next(case for case in parse_fixture(fixture.read_bytes()) if str(case.test_id) == "16")
        self.assertEqual(result["mapped_input"]["headers"], list(case.stages[0].input["headers"].items()))
        # Discriminatory controls prove both assertion directions are active.
        self.assertEqual(evaluate_log_ids({"log": {"expect_ids": [944140]}}, set()), ["expect_ids 944140: absent"])
        self.assertEqual(evaluate_log_ids({"log": {"no_expect_ids": [944140]}}, {944140}), ["no_expect_ids 944140: present"])
