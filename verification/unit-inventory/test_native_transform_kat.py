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
            {"type": "tfn", "name": "trim", "input": "  pear  ", "output": "pear"},
            {"type": "tfn", "name": "length", "input": "plum", "output": "4"},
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
        self.assertEqual(len(sent), 7)
        self.assertEqual([r["actual"] for r in rows[:6]],
                         ["6170706c65", "50654172", "", "6b697769", "70656172", "34"])
        self.assertEqual([r["status"] for r in rows[:6]],
                         ["pass", "pass", "pass", "missing-expectation", "pass", "pass"])
        self.assertEqual(rows[6]["status"], "pass")  # unknown-name native behavior observed as no-op
        self.assertEqual(rows[6]["actual"], "706c756d")
        self.assertEqual(rows[7]["status"], "unsupported-param")
        self.assertEqual(rows[7]["param_state"], "missing")
        self.assertTrue(all(row["source_sha256"] == digest for row in rows[:7]))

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

    def test_same_snapshot_through_rust_transform_producer(self):
        cases = [
            {"type": "tfn", "name": "lowercase", "input": "ApPlE", "output": "apple"},
            {"type": "tfn", "name": "none", "input": "PeAr", "output": "PeAr"},
            {"type": "tfn", "name": "trim", "input": "  kiwi  ", "output": "kiwi"},
            {"type": "tfn", "name": "length", "input": "plum", "output": "4"},
            {"type": "tfn", "name": "lowercase", "input": "pear"},
            {"type": "tfn", "name": "unknown-fruit-op", "input": "plum", "output": "plum"},
        ]
        snapshot = json.dumps(cases, separators=(",", ":")).encode()
        digest = hashlib.sha256(snapshot).hexdigest()
        requests = [f"transform-{case['name']}\t{case['input'].encode().hex()}\n".encode()
                    for case in cases if case["name"] != "unknown-fruit-op"]
        proc = subprocess.run(
            ["cargo", "run", "--manifest-path", str(runner.ROOT / "verification/unit-replay/Cargo.toml"),
             "--locked", "--quiet"], input=b"".join(requests), capture_output=True,
            cwd=runner.ROOT, check=True)
        actual = proc.stdout.decode("ascii").splitlines()
        self.assertEqual(actual, ["6170706c65", "50654172", "6b697769", "34", "70656172"])
        # The supplied snapshot is the source of each assigned ordinal; unknown
        # and undispatched records are retained as unavailable, not guessed.
        self.assertEqual(digest, hashlib.sha256(snapshot).hexdigest())
        rows = [{"ordinal": i, "source_sha256": digest, "actual": value}
                for i, value in enumerate(actual)]
        self.assertEqual([row["ordinal"] for row in rows], [0, 1, 2, 3, 4])
        self.assertEqual([row["source_sha256"] for row in rows], [digest] * 5)
        self.assertEqual(rows[4]["actual"].encode(), b"70656172")  # bytes, absent expectation
        self.assertNotIn(5, [row["ordinal"] for row in rows])  # unknown stays unassigned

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
