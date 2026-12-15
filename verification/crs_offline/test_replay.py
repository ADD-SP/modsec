"""Offline smoke replay against the supplied authentic CRS fixture tree."""
import os
import unittest
from unittest.mock import patch
from types import SimpleNamespace
from pathlib import Path

from replay import replay
from adapter import evaluate_log_ids, parse_fixture


class NativeReplayTests(unittest.TestCase):
    def test_source_identity_distinguishes_duplicate_basenames_and_rejects_unbound_paths(self):
        import tempfile
        source = b"tests:\n- test_id: fruit\n  stages: [{input: {method: GET, uri: /, version: '1.1'}}]\n"
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            left, right = root / "left" / "fruit.yaml", root / "right" / "fruit.yaml"
            left.parent.mkdir(); right.parent.mkdir()
            left.write_bytes(source); right.write_bytes(source)
            output = SimpleNamespace(stdout=b"", stderr=b"", returncode=0)
            with patch("replay.subprocess.run", return_value=output):
                a = replay(left, Path("rules"), Path("runner"), "fruit", root=root)
                b = replay(right, Path("rules"), Path("runner"), "fruit", root=root)
            self.assertEqual((a["fixture"], b["fixture"]), ("left/fruit.yaml", "right/fruit.yaml"))
            self.assertNotEqual(a["fixture"], b["fixture"])
            self.assertEqual(a["prepared_stages"][0]["identity"]["path"], "left/fruit.yaml")
            # The compatibility entry point without root uses a shared,
            # stable filesystem-root anchor, not each file's own parent.
            with patch("replay.subprocess.run", return_value=output):
                a_default = replay(left, Path("rules"), Path("runner"), "fruit")
                b_default = replay(right, Path("rules"), Path("runner"), "fruit")
            self.assertEqual(a_default["fixture"], str(left.resolve()).lstrip("/"))
            self.assertEqual(b_default["fixture"], str(right.resolve()).lstrip("/"))
            self.assertNotEqual(a_default["fixture"], b_default["fixture"])
            with self.assertRaises(FileNotFoundError):
                replay(root / "missing" / "fruit.yaml", Path("rules"), Path("runner"), "fruit", root=root)
            outside = root.parent / (root.name + "-outside.yaml")
            outside.write_bytes(source)
            try:
                with self.assertRaisesRegex(ValueError, "existing file beneath"):
                    replay(outside, Path("rules"), Path("runner"), "fruit", root=root)
            finally:
                outside.unlink()

    def test_digest_and_root_relative_identity_use_captured_source(self):
        import hashlib
        import tempfile
        from unittest.mock import patch
        from types import SimpleNamespace

        source = b"tests:\n- test_id: fruit\n  stages: [{input: {method: GET, uri: /, version: '1.1'}}]\n"
        replacement = b"different backing bytes"
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fixture = root / "a" / "fruit.yaml"
            fixture.parent.mkdir()
            fixture.write_bytes(source)
            def parse_and_mutate(data, name):
                self.assertEqual(data, source)
                self.assertEqual(name, "a/fruit.yaml")
                fixture.write_bytes(replacement)
                return parse_fixture(data, name)
            with patch("replay.parse_fixture", side_effect=parse_and_mutate), \
                 patch("replay.subprocess.run", return_value=SimpleNamespace(stdout=b"", stderr=b"", returncode=0)), \
                 patch("pathlib.Path.cwd", return_value=root):
                result = replay(fixture, Path("rules"), Path("runner"), "fruit", root=root)
        self.assertEqual(result["fixture"], "a/fruit.yaml")
        self.assertEqual(result["fixture_sha256"], hashlib.sha256(source).hexdigest())
        self.assertEqual(result["prepared_stages"][0]["identity"]["path"], "a/fruit.yaml")

    def test_single_stage_boundary_requires_explicit_unique_marker(self):
        import tempfile
        fixture_text = b"tests:\n- test_id: one\n  stages: [{input: {method: GET, uri: /, version: '1.1'}}]\n"
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "fruit.yaml"; fixture.write_bytes(fixture_text)
            for output, expected in ((b"logging\t1\t0\tstored_channel=observed\nstage\t1\tresult=0\n", True),
                                     (b"logging\t1\t0\tstored_channel=observed\n", False),
                                     (b"stage\t1\tresult=0\nstage\t1\tresult=0\n", False)):
                with self.subTest(output=output), patch("replay.subprocess.run", return_value=SimpleNamespace(stdout=output, stderr=b"", returncode=0)):
                    result = replay(fixture, Path("rules"), Path("runner"), "one")
                    self.assertEqual(result["stage_observations"][0]["stage_boundary"], expected)

    def test_logging_completion_is_keyed_to_explicit_stage_not_row_position(self):
        import tempfile
        fixture_text = b"tests:\n- test_id: pair\n  stages:\n  - input: {method: GET, uri: /1, version: '1.1'}\n  - input: {method: GET, uri: /2, version: '1.1'}\n"
        output = b"logging\t2\t0\tstored_channel=observed\nstage\t1\tresult=0\nstage\t2\tresult=0\n"
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "fruit.yaml"; fixture.write_bytes(fixture_text)
            with patch("replay.subprocess.run", return_value=SimpleNamespace(stdout=output, stderr=b"", returncode=0)):
                result = replay(fixture, Path("rules"), Path("runner"), "pair")
        self.assertEqual([s["logging_completed"] for s in result["stage_observations"]], [False, True])

    def test_logging_outcome_and_marker_integrity_survive_producer_output_mutations(self):
        import tempfile
        fixture_text = b"tests:\n- test_id: pair\n  stages:\n  - input: {method: GET, uri: /1, version: '1.1'}\n  - input: {method: GET, uri: /2, version: '1.1'}\n"
        outputs = {
            "valid": (b"logging\t1\t-7\tstored_channel=observed\nlogging\t2\t0\tstored_channel=observed\nstage\t1\tresult=0\nstage\t2\tresult=0\n", [-7, 0], ["valid", "valid"]),
            "malformed": (b"logging\t1\tnope\tstored_channel=observed\nlogging\t2\t0\tstored_channel=observed\nstage\t1\tresult=0\nstage\t2\tresult=0\n", [None, 0], ["invalid", "valid"]),
            "duplicate": (b"logging\t1\t0\tstored_channel=observed\nlogging\t1\t9\tstored_channel=observed\nlogging\t2\t0\tstored_channel=observed\nstage\t1\tresult=0\nstage\t2\tresult=0\n", [0, 0], ["duplicate", "valid"]),
        }
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "fruit.yaml"; fixture.write_bytes(fixture_text)
            for name, (output, outcomes, states) in outputs.items():
                with self.subTest(name=name), patch("replay.subprocess.run", return_value=SimpleNamespace(stdout=output, stderr=b"", returncode=0)):
                    result = replay(fixture, Path("rules"), Path("runner"), "pair")
                    self.assertEqual([s["logging_outcome"] for s in result["stage_observations"]], outcomes)
                    self.assertEqual([s["logging_marker_status"] for s in result["stage_observations"]], states)

    def test_duplicate_labels_require_matching_ordinal_and_preserve_every_stage_metadata(self):
        import tempfile
        fixture_text = b'''rule_id: 5\nroot_extra: fruit\ntests:\n- test_id: same\n  test_extra: first\n  stages:\n  - input: {method: GET, uri: /a, version: '1.1'}\n    output: {key: apple}\n    stage_extra: one\n  - input: {method: POST, uri: /b, version: '1.1'}\n    output: {key: pear}\n    nested_unknown: {fruit: plum}\n- test_id: same\n  test_extra: second\n  stages: [{input: {method: GET, uri: /c, version: '1.1'}, output: {key: berry}}]\n- test_id: other\n  stages: [{input: {method: GET, uri: /d, version: '1.1'}}]\n'''
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "fixture.yaml"; fixture.write_bytes(fixture_text)
            with self.assertRaisesRegex(ValueError, "ambiguous"):
                replay(fixture, Path("rules"), Path("runner"), "same")
            with self.assertRaisesRegex(ValueError, "does not match"):
                replay(fixture, Path("rules"), Path("runner"), "other", 1)
            with self.assertRaisesRegex(ValueError, "outside"):
                replay(fixture, Path("rules"), Path("runner"), "same", 8)
            native = b"log_callback\\tregistered\\nload\\t1\\nstage\\t1\\tresult=0\\nstage\\t2\\tresult=0\\n"
            with patch("replay.subprocess.run", return_value=SimpleNamespace(stdout=native, stderr=b"", returncode=0)):
                result = replay(fixture, Path("rules"), Path("runner"), "same", 0)
        self.assertEqual(result["ordinal"], 0)
        self.assertEqual(result["fixture_metadata"]["root_extra"], "fruit")
        self.assertEqual(result["test_metadata"]["test_extra"], "first")
        self.assertEqual([s["stage_index"] for s in result["prepared_stages"]], [0, 1])
        self.assertEqual([s["metadata"].get("stage_extra") for s in result["prepared_stages"]], ["one", None])
        self.assertEqual(result["prepared_stages"][1]["metadata"]["nested_unknown"], {"fruit": "plum"})
        self.assertEqual([s["expectation"] for s in result["prepared_stages"]], [{"key": "apple"}, {"key": "pear"}])

    def test_sequence_uses_one_framed_invocation_and_keeps_stage_judgements_distinct(self):
        import tempfile, struct
        fixture_text = b'''rule_id: 1\ntests:\n- test_id: seq\n  stages:\n  - input: {method: GET, uri: /one, version: '1.1'}\n    output: {log: {no_expect_id: 8}}\n  - input: {method: POST, uri: /two, version: '1.1'}\n    output: {log: {expect_id: 8}}\n'''
        native = b"log_callback\tregistered\nload\t1\nrule\t8\tphase=1\nrequest\t0\tintervention=1\tstatus=403\nlogging\t1\t0\tstored_channel=observed\nstage\t1\tresult=0\nrule\t8\tphase=2\nrequest\t0\tintervention=0\tstatus=0\nlogging\t2\t0\tstored_channel=observed\nstage\t2\tresult=0\n"
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "fixture.yaml"
            fixture.write_bytes(fixture_text)
            with patch("replay.subprocess.run", return_value=SimpleNamespace(stdout=native, stderr=b"", returncode=0)) as run:
                result = replay(fixture, Path("rules"), Path("runner"), "seq")
        wire = run.call_args.kwargs["input"]
        self.assertEqual(wire[:4], b"MRS1")
        self.assertEqual(struct.unpack(">I", wire[4:8])[0], 2)
        self.assertEqual([s["stage"] for s in result["stage_observations"]], [1, 2])
        self.assertEqual([s["observed_log_ids"] for s in result["stage_observations"]], [[8], [8]])
        self.assertEqual([s["log_assertion_failures"] for s in result["stage_observations"]], [["no_expect_id 8: present"], []])
        self.assertEqual([x["call_group"] for x in result["stage_observations"][0]["ordered_native_call_outcomes"]], ["request", "LOGGING"])

    def test_shared_fruit_pair_malformed_native_observations_retain_raw_and_invalidate_stage(self):
        """Replay real benign pair output and mutations without treating corruption as evidence."""
        import tempfile
        from unittest.mock import patch
        fixture_text = b"""tests:
- test_id: fruit-pair
  stages:
  - input: {method: GET, uri: /apple, version: '1.1'}
    output: {log: {no_expect_id: 74001}}
  - input: {method: GET, uri: /pear, version: '1.1'}
    output: {log: {expect_id: 74001}}
"""
        # These are the producer's ordinary observations for the shared local
        # fruit profile: the fruit rule matches only stage two.
        positive = (b"log_callback\tregistered\nload\t1\n"
                   b"request\t0\tintervention=0\tstatus=0\nresponse\t0\n"
                   b"logging\t1\t0\tstored_channel=observed\nstage\t1\tresult=0\n"
                   b"rule\t74001\tphase=1\nrequest\t0\tintervention=0\tstatus=0\n"
                   b"response\t0\nlogging\t2\t0\tstored_channel=observed\nstage\t2\tresult=0\n")
        mutations = {
            "request": (positive.replace(b"request\t0\tintervention=0", b"request\tbad\tintervention=0", 1), "request"),
            "response": (positive.replace(b"response\t0", b"response\tbad", 1), "response"),
            "logging": (positive.replace(b"logging\t1\t0", b"logging\t1\tbad", 1), "LOGGING"),
        }
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "fruit.yaml"
            fixture.write_bytes(fixture_text)
            for name, output in [("positive", positive), *((key, value[0]) for key, value in mutations.items())]:
                with self.subTest(name=name), patch("replay.subprocess.run", return_value=SimpleNamespace(stdout=output, stderr=b"", returncode=0)):
                    result = replay(fixture, Path("local-profile"), Path("local-runner"), "fruit-pair", root=Path(directory))
                self.assertEqual(result["stage_observations"][1]["observed_log_ids"], [74001])
                self.assertEqual(result["stage_observations"][0]["observed_log_ids"], [])
                if name == "positive":
                    self.assertEqual(result["stage_observations"][0]["native_call_observation_status"], "observed")
                    self.assertFalse(result["native_call_problems"])
                else:
                    broken_group = mutations[name][1]
                    rows = result["stage_observations"][0]["ordered_native_call_outcomes"]
                    broken = next(row for row in rows if row["call_group"] == broken_group)
                    if broken_group == "LOGGING":
                        self.assertEqual(result["stage_observations"][0]["logging_marker_status"], "invalid")
                    else:
                        self.assertEqual(broken["status"], "invalid")
                    self.assertIn(b"bad".decode(), broken["raw_record"])
                    self.assertEqual(result["stage_observations"][0]["native_call_observation_status"], "invalid")
                    self.assertTrue(result["native_call_problems"])
                    self.assertEqual(result["stage_observations"][1]["native_call_observation_status"], "observed")

    def test_sequence_failure_is_reported_not_discarded(self):
        import tempfile
        fixture_text = b"tests:\n- test_id: seq\n  stages:\n  - input: {method: GET, uri: /, version: '1.1'}\n  - input: {method: GET, uri: /, version: '1.1'}\n"
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "fixture.yaml"; fixture.write_bytes(fixture_text)
            with patch("replay.subprocess.run", return_value=SimpleNamespace(stdout=b"log_callback\tregistered\nstage\t1\tresult=0\n", stderr=b"invalid_sequence_frame\n", returncode=2)):
                result = replay(fixture, Path("rules"), Path("runner"), "seq")
        self.assertEqual(result["native_returncode"], 2)
        self.assertIn("invalid_sequence_frame", result["native_failure"])
        self.assertIsNone(result["stage_observations"][1]["observed_log_ids"])
    def test_transaction_records_survive_missing_callback_and_keep_order_duplicates(self):
        import tempfile
        from pathlib import Path
        fixture_text = b'''rule_id: 1\ntests:\n- test_id: x\n  stages:\n  - input: {method: GET, uri: /, version: '1.1'}\n    output: {log: {expect_ids: [7, 7]}}\n'''
        native = b"log_callback\tregistered\nload\t1\nrule\t7\tphase=1\nrule\t7\tphase=2\nrequest\t0\tintervention=1\tstatus=403\n"
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "fixture.yaml"
            fixture.write_bytes(fixture_text)
            with patch("replay.subprocess.run", return_value=SimpleNamespace(stdout=native)):
                result = replay(fixture, Path("rules"), Path("runner"), "x")
        self.assertEqual(result["observed_log_ids"], [7, 7])
        self.assertEqual([item["phase"] for item in result["observed_log_records"]], ["1", "2"])
        self.assertEqual(result["callback_observation"], "registered")
        self.assertEqual(result["log_assertion_failures"], [])

    @unittest.skipUnless(Path("/opt/owasp-crs-4.31.0/tests/regression/tests/REQUEST-944-APPLICATION-ATTACK-JAVA/944140.yaml").is_file() and Path(os.environ.get("CRS_REPLAY_RUNNER", "/tmp/nrunner")).is_file() and Path(os.environ.get("CRS_REPLAY_RULES", "/tmp/crs.conf")).is_file(), "pinned CRS replay inputs/runner unavailable")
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
