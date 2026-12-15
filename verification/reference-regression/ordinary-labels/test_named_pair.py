"""Negative KATs for the narrow file-pair coordinator."""
import hashlib
import importlib.util
import pathlib
import unittest

PATH = pathlib.Path(__file__).with_name("run_named_pair.py")
spec = importlib.util.spec_from_file_location("named_pair", PATH)
coordinator = importlib.util.module_from_spec(spec)
spec.loader.exec_module(coordinator)


class CoordinatorValidation(unittest.TestCase):
    def test_expected_bytes_are_independent_and_exact(self):
        self.assertEqual(len(coordinator.EXPECTED), 164)
        self.assertEqual(hashlib.sha256(coordinator.EXPECTED).hexdigest(),
                         coordinator.EXPECTED_SHA256)
        self.assertNotEqual(coordinator.EXPECTED, PATH.with_name("fixtures.rules").read_bytes() + b"x")

    def test_changed_bytes_rejected(self):
        changed = PATH.with_name("fixtures.rules").read_bytes() + b"# changed\n"
        self.assertNotEqual(changed, coordinator.EXPECTED)

    def test_missing_or_ambiguous_binding_rejected(self):
        with self.assertRaises(SystemExit):
            coordinator.parse_client("rust", b"KAT\nNONMATCH\n", b"", 0, coordinator.EXPECTED_SHA256, 164)
        valid = ("READ binding=ordinary-labels/explicit-named-kat bytes=164 "
                 f"bytes_hex={coordinator.EXPECTED.hex()}")
        with self.assertRaises(SystemExit):
            coordinator.parse_client("rust", (valid + "\n" + valid).encode(), b"", 0, coordinator.EXPECTED_SHA256, 164)

    def test_substituted_output_rejected(self):
        valid = ("READ binding=ordinary-labels/explicit-named-kat bytes=164 "
                 f"bytes_hex={coordinator.EXPECTED.hex()}")
        with self.assertRaises(SystemExit):
            coordinator.parse_client("rust", (valid + "\nKAT method=GET\nNONMATCH method=GET outcome=Continue messages=0").encode(),
                                     b"", 0, coordinator.EXPECTED_SHA256, 164)

    def test_valid_output_preserves_raw_stream_and_typed_binding(self):
        lines = ("READ binding=ordinary-labels/explicit-named-kat bytes=164 "
                 f"bytes_hex={coordinator.EXPECTED.hex()}\n"
                 "KAT method=POST outcome=Continue messages=1 id=6501 msg=fruit method "
                 "data=method-data tags=fruit:synthetic,fruit:ordered\n"
                 "NONMATCH method=GET outcome=Continue messages=0\n").encode()
        stderr = b"client diagnostic\n"
        result = coordinator.parse_client("rust", lines, stderr, 0, coordinator.EXPECTED_SHA256, 164)
        self.assertEqual(result.stdout, lines)
        self.assertEqual(result.stderr, stderr)
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.binding, coordinator.Binding(
            "ordinary-labels/explicit-named-kat", 164, coordinator.EXPECTED_SHA256))
        self.assertEqual(result.kat, coordinator.KatObservation(
            "POST", "Continue", 1, 6501, "fruit method", "method-data",
            ("fruit:synthetic", "fruit:ordered")))
        self.assertEqual(result.nonmatch, coordinator.NonmatchObservation("GET", "Continue", 0))

    def test_measured_records_reach_stage_projection(self):
        from stage_projection import project_pair
        line = ("READ binding=ordinary-labels/explicit-named-kat bytes=164 "
                f"bytes_hex={coordinator.EXPECTED.hex()}\n"
                "KAT method=POST outcome=Continue messages=1 id=6501 msg=fruit method "
                "data=method-data tags=fruit:synthetic,fruit:ordered\n"
                "NONMATCH method=GET outcome=Continue messages=0\n").encode()
        n = coordinator.parse_client("native", line, b"native diagnostic", 0,
                                     coordinator.EXPECTED_SHA256, 164)
        r = coordinator.parse_client("rust", line, b"rust diagnostic", 0,
                                     coordinator.EXPECTED_SHA256, 164)
        result = coordinator.project_pair(n, r, coordinator.EXPECTED)
        self.assertEqual(result["actual_fields"][0]["disposition"], "equal")
        self.assertEqual(result["native"]["record"]["observation"]["stages"][1]["message_count"], 0)
        self.assertEqual(result["rust"]["record"]["actual"]["stages"][0]["message_count"], 1)
        self.assertEqual(result["native"]["record"]["original"]["stderr"], b"native diagnostic")
        result["rust"]["record"]["actual"]["stages"].reverse()
        self.assertEqual(result["rust"]["record"]["actual"]["stages"][0]["transaction"], "fresh_get")
        self.assertEqual(result["rust"]["record"]["actual"]["stages"][1]["message_count"], 1)


if __name__ == "__main__":
    unittest.main()
