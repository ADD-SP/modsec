"""Synthetic-only native transformation dispatch KAT; never loads fixture data."""
import importlib.util
import hashlib
import json
import pathlib
import subprocess
import unittest

PATH = pathlib.Path(__file__).with_name("run_reference.py")
spec = importlib.util.spec_from_file_location("run_reference", PATH)
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)

class NativeTransformDispatchKAT(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # Compile only the local native verification binary; no corpus discovery.
        runner.build_runner()

    def test_fixed_fruit_cases_and_missing_operator_parameter(self):
        cases = [
            {"type": "tfn", "name": "lowercase", "input": "ApPlE", "output": "apple"},
            {"type": "tfn", "name": "none", "input": "PeAr", "output": "PeAr"},
            {"type": "tfn", "name": "lowercase", "input": "", "output": ""},
            {"type": "tfn", "name": "lowercase", "input": "KiWi"},
            {"type": "tfn", "name": "not-a-transform", "input": "plum", "output": "plum"},
        ]
        snapshot = json.dumps(cases, separators=(",", ":")).encode()
        digest = hashlib.sha256(snapshot).hexdigest()
        sent = []
        def invoke(lines):
            sent.extend(lines)
            return subprocess.run([str(runner.BINARY)], input="".join(lines).encode("ascii"),
                                  capture_output=True, check=True).stdout
        rows = runner.replay_cases([("synthetic-fruit-kat", cases, "transformations", digest,
                                     list(range(len(cases))), snapshot),
                                    ("synthetic-fruit-operator-missing-param",
                                     [{"type": "op", "name": "contains", "input": "pear", "ret": 1}], "operators")], invoke)
        self.assertEqual(len(sent), 5)
        self.assertEqual([r["actual"] for r in rows[:4]], ["6170706c65", "50654172", "", "6b697769"])
        self.assertEqual([r["status"] for r in rows[:4]], ["pass", "pass", "pass", "missing-expectation"])
        self.assertEqual(rows[4]["status"], "pass")  # native unknown-name behavior observed as no-op
        self.assertEqual(rows[4]["actual"], "706c756d")
        self.assertEqual(rows[5]["status"], "unsupported-param")
        self.assertEqual(rows[5]["param_state"], "missing")
        self.assertTrue(all(row["source_sha256"] == digest for row in rows[:5]))

    def test_snapshot_rejects_forged_digest_and_changed_case(self):
        cases = [{"type": "tfn", "name": "lowercase", "input": "Apple", "output": "apple"}]
        snapshot = json.dumps(cases, separators=(",", ":")).encode()
        digest = hashlib.sha256(snapshot).hexdigest()
        invoke = lambda _lines: b""
        with self.assertRaisesRegex(ValueError, "does not authenticate"):
            runner.replay_cases([("synthetic", cases, "transformations", "0" * 64, [0], snapshot)], invoke)
        changed = [{**cases[0], "input": "Pear"}]
        with self.assertRaisesRegex(ValueError, "does not match captured source"):
            runner.replay_cases([("synthetic", changed, "transformations", digest, [0], snapshot)], invoke)

    def test_runner_error_is_unavailable_not_assertion_failure(self):
        case = {"type": "tfn", "name": "lowercase", "input": "Apple", "output": "apple"}
        row = runner.replay_cases([("synthetic-fruit-error", [case], "transformations")],
                                  lambda _lines: (_ for _ in ()).throw(OSError("synthetic runner unavailable")))[0]
        self.assertEqual(row["status"], "unreliable-not-run")
        self.assertIsNone(row["actual"])
        self.assertNotIn("comparison", row)

    def test_wrong_expected_value_is_reliable_assertion_failure(self):
        case = {"type": "tfn", "name": "lowercase", "input": "Apple", "output": "pear"}
        row = runner.replay_cases([("synthetic-fruit-wrong-kat", [case], "transformations")],
            lambda lines: subprocess.run([str(runner.BINARY)], input="".join(lines).encode("ascii"),
                                         capture_output=True, check=True).stdout)[0]
        self.assertEqual(row["actual"], "6170706c65")
        self.assertEqual(row["status"], "fail")
        self.assertIs(row["comparison"], False)

if __name__ == "__main__":
    unittest.main()
