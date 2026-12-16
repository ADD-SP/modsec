"""Tiny adapter contract tests; no upstream corpus or reference binary is read."""
import importlib.util
import pathlib
import tempfile
import unittest
import contextlib
import io
import json
import hashlib
from unittest.mock import patch

PATH = pathlib.Path(__file__).with_name("run_reference.py")
spec = importlib.util.spec_from_file_location("run_reference", PATH)
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)

def replay(groups, invoke):
    # Most legacy synthetic records explicitly model an empty parameter; tests
    # for a genuinely omitted parameter call runner.replay_cases directly.
    normalized = [(source, [dict(case, param="") if isinstance(case, dict) and "param" not in case else case
                           for case in cases], category)
                 for source, cases, category in groups]
    return runner.replay_cases(normalized, invoke)

def framed(lines, verdicts):
    """Create responses correlated with each request's ID and input."""
    requests = [line.rstrip("\n").split("\t") for line in lines]
    return "".join(f"{bytes.fromhex(request[0]).decode()}\t{request[6]}\t{verdict}\t{payload}\n"
                   for request, (verdict, payload) in zip(requests, verdicts)).encode("ascii")

class ReportTests(unittest.TestCase):
    def test_partial_native_batch_keeps_correlated_siblings_and_raw_bytes(self):
        cases = [{"type": "op", "name": name, "ret": 1} for name in ("A", "B", "C")]
        for index, response in enumerate((
                lambda lines: framed(lines[:2], [("MATCH", ""), ("NO_MATCH", "")]),
                lambda lines: framed(lines, [("MATCH", ""), ("NO_MATCH", ""), ("MATCH", "")])[:-2] + b"\xff")):
            rows = replay([("synthetic", cases, "operators")], response)
            self.assertEqual([row["status"] for row in rows], ["pass", "fail", "unreliable-not-run"])
            self.assertEqual(rows[0]["actual"], "")
            self.assertEqual(rows[1]["actual"], "")
            unavailable = rows[2]["raw_observation"]
            if index:
                self.assertEqual(bytes.fromhex(unavailable["batch_bytes_hex"])[-1:], b"\xff")
            self.assertNotIn("comparison", rows[2])

    def test_snapshot_binds_multiple_sparse_original_positions(self):
        raw = b'[{"type":"op","name":"skip"},{"type":"op","name":"fruit","param":"pear","ret":1},{"type":"op","name":"fruit","param":"apple","ret":0}]'
        cases = json.loads(raw)
        digest = hashlib.sha256(raw).hexdigest()
        rows = runner.replay_cases([("operators/fruit.json", [cases[1], cases[2]],
                                    "operators", digest, [1, 2], raw)],
                                   lambda lines: framed(lines, [("MATCH", ""), ("NO_MATCH", "")]))
        self.assertEqual([row["ordinal"] for row in rows], [1, 2])
        self.assertEqual([row["legacy_ordinal"] for row in rows], [2, 3])
        self.assertEqual([row["source_position"] for row in rows], [1, 2])
        self.assertEqual([row["identity"]["source_sha256"] for row in rows], [digest, digest])
        with self.assertRaisesRegex(ValueError, "does not match captured source"):
            runner.replay_cases([("operators/fruit.json", [cases[0], cases[2]],
                                  "operators", digest, [1, 2], raw)], lambda _: b"")

    def test_sparse_projection_without_snapshot_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "require authenticated snapshot"):
            runner.replay_cases([("fruit", [{"name": "fruit"}], "operators",
                                  "0" * 64, [7])], lambda _: b"")

    def test_snapshot_rejects_wrong_digest_duplicate_and_invalid_position(self):
        raw = b'[{"name":"fruit"},{"name":"fruit"}]'
        digest = hashlib.sha256(raw).hexdigest()
        cases = json.loads(raw)
        for supplied_digest, positions, expected in [
            ("0" * 64, [0], "digest does not authenticate"),
            (digest, [0, 0], "duplicate source ordinal"),
            (digest, [2], "does not match captured source"),
            (digest, [True], "non-negative integers"),
        ]:
            with self.subTest(positions=positions):
                with self.assertRaisesRegex(ValueError, expected):
                    runner.replay_cases([("operators/fruit.json", [cases[0]] * len(positions),
                                          "operators", supplied_digest, positions, raw)], lambda _: b"")

    def test_attests_exact_source_bytes_and_keeps_identity_on_native_failure(self):
        raw = b'[{"type":"op","name":"fruit","param":"pear","input":"pear","ret":1}]\n'
        digest = hashlib.sha256(raw).hexdigest()
        groups = [("operators/a.json", json.loads(raw), "operators", digest)]
        sent = []
        def controlled_native_invoker(lines):
            sent.extend(lines)
            return b"MATCH\\t\n"  # malformed protocol: actual remains unavailable
        row = runner.replay_cases(groups, controlled_native_invoker)[0]
        fields = [bytes.fromhex(field).decode() for field in sent[0].rstrip("\n").split("\t")]
        self.assertEqual(fields[1:], ["op", "fruit", "pear", "pear", "0", "pear"])
        self.assertEqual(row["source_sha256"], digest)
        self.assertEqual(row["identity"], {"source":"operators/a.json", "source_sha256":digest,
                                           "category":"operators", "ordinal":0, "name":"fruit",
                                           "source_position":0, "identity_version":"legacy-unit-v1", "legacy_ordinal":1})
        self.assertEqual(row["status"], "unreliable-not-run")
        self.assertIsNone(row["actual"])

    def test_same_named_sources_and_changed_bytes_have_distinct_attestations(self):
        left = b'[{"type":"op","name":"fruit","param":"pear","ret":1}]'
        right = b'[{"type":"op","name":"fruit","param":"pear","ret":1}] '
        groups = [("a/operators.json", json.loads(left), "operators", hashlib.sha256(left).hexdigest()),
                  ("b/operators.json", json.loads(right), "operators", hashlib.sha256(right).hexdigest())]
        rows = runner.replay_cases(groups, lambda lines: framed(lines, [("MATCH", "") for _ in lines]))
        self.assertEqual([r["ordinal"] for r in rows], [0, 0])
        self.assertNotEqual(rows[0]["identity"]["source"], rows[1]["identity"]["source"])
        self.assertNotEqual(rows[0]["source_sha256"], rows[1]["source_sha256"])
        self.assertEqual([r["status"] for r in rows], ["pass", "pass"])

    def test_upstream_json2bin_known_answers_and_indeterminate_control(self):
        self.assertEqual(runner.upstream_json2bin(r"p\x65ar"), "pear")
        self.assertEqual(runner.upstream_json2bin(r"p\u0065ar"), "pear")
        self.assertEqual(runner.upstream_json2bin(r"\xG1"), r"\xG1")
        self.assertTrue(runner.has_indeterminate_json2bin_token(r"\xG1"))
        self.assertFalse(runner.has_indeterminate_json2bin_token(r"\x41"))

    def test_identity_reordering_unsupported_and_raw(self):
        # Input order is the protocol's association rule: deliberately submit
        # B before A and verify responses remain attached to those identities.
        cases = [{"type": "op", "name": "B", "ret": 1},
                 {"type": "op", "name": "A", "ret": 0},
                 {"type": "other", "name": "U"}]
        observed_requests = []
        def invoke(lines):
            observed_requests.extend(lines)
            return framed(lines, [("MATCH", ""), ("NO_MATCH", "")])
        rows = replay([("mock", cases, "operators")], invoke)
        self.assertEqual([r["name"] for r in rows], ["B", "A", "U"])
        self.assertEqual([r["status"] for r in rows], ["pass", "pass", "unsupported-type"])
        self.assertEqual(rows[0]["raw_observation"].split("\t")[2:], ["MATCH", ""])
        self.assertEqual(len(observed_requests), 2)

    def test_build_failure_creates_rows_for_all_declared_inputs(self):
        cases = [{"type": "op", "name": "A", "ret": 1},
                 {"type": "op", "name": "B", "ret": 0},
                 {"type": "other", "name": "unsupported"}]
        with tempfile.TemporaryDirectory() as directory:
            fixtures = pathlib.Path(directory) / "test/test-cases/secrules-language-tests/operators"
            fixtures.mkdir(parents=True)
            (fixtures / "labels.json").write_text(json.dumps(cases), encoding="utf-8")
            output = io.StringIO()
            with patch.object(runner, "SOURCE", pathlib.Path(directory)), \
                 patch.object(runner, "build_runner", side_effect=RuntimeError("compiler error")), \
                 contextlib.redirect_stdout(output):
                runner.main()
        rows = [json.loads(line) for line in output.getvalue().splitlines()]
        self.assertEqual([r["name"] for r in rows], ["A", "B", "unsupported"])
        self.assertEqual([r["status"] for r in rows], ["unsupported-param", "unsupported-param", "unsupported-type"])
        self.assertEqual([r["raw_observation"] for r in rows], [None, None, None])
        self.assertEqual([r["expectation_state"] for r in rows], ["declared", "declared", "missing"])
        self.assertEqual(rows[0]["param_state"], "missing")

    def test_kat_launch_failure_reports_every_input_without_comparison(self):
        cases = [{"type": "op", "name": "A", "ret": 1},
                 {"type": "op", "name": "B"},
                 {"type": "other", "name": "unsupported"}]
        with tempfile.TemporaryDirectory() as directory:
            fixtures = pathlib.Path(directory) / "test/test-cases/secrules-language-tests/operators"
            fixtures.mkdir(parents=True)
            (fixtures / "labels.json").write_text(json.dumps(cases), encoding="utf-8")
            output = io.StringIO()
            with patch.object(runner, "SOURCE", pathlib.Path(directory)), \
                 patch.object(runner, "build_runner"), \
                 patch.object(runner.subprocess, "run", side_effect=OSError("runner launch failed")), \
                 contextlib.redirect_stdout(output):
                runner.main()
        rows = [json.loads(line) for line in output.getvalue().splitlines()]
        self.assertEqual([r["name"] for r in rows], ["A", "B", "unsupported"])
        self.assertEqual([r["status"] for r in rows], ["unreliable-not-run", "unreliable-not-run", "unsupported-type"])
        self.assertEqual([r["expectation_state"] for r in rows], ["declared", "missing", "missing"])
        self.assertTrue(all(r["raw_observation"] is None and "comparison" not in r for r in rows))
        self.assertIn("KAT preflight/launch failed", rows[0]["error"])

    def test_kat_assertion_failure_is_reported_not_raised(self):
        with tempfile.TemporaryDirectory() as directory:
            fixtures = pathlib.Path(directory) / "test/test-cases/secrules-language-tests/operators"
            fixtures.mkdir(parents=True)
            (fixtures / "labels.json").write_text(json.dumps([{"type": "op", "name": "A", "ret": 1}]), encoding="utf-8")
            output = io.StringIO()
            with patch.object(runner, "SOURCE", pathlib.Path(directory)), \
                 patch.object(runner, "build_runner"), \
                 patch.object(runner, "run_kats", side_effect=SystemExit("known-answer mismatch")), \
                 contextlib.redirect_stdout(output):
                runner.main()
        rows = [json.loads(line) for line in output.getvalue().splitlines()]
        self.assertEqual([r["status"] for r in rows], ["unreliable-not-run"])
        self.assertIn("known-answer mismatch", rows[0]["error"])


    def test_expectations_independent_and_errors_not_run(self):
        cases = [{"type": "op", "name": "missing"}, {"type": "op", "name": "unknown", "ret": None}]
        rows = replay([("mock", cases, "operators")], lambda lines: framed(lines, [("MATCH", "78"), ("ERROR", "unknown operator")]))
        self.assertEqual([r["status"] for r in rows], ["missing-expectation", "unreliable-not-run"])
        self.assertEqual(rows[1]["expectation_state"], "null")
        self.assertEqual(rows[1]["raw_observation"].split("\t")[2:], ["ERROR", "unknown operator"])

    def test_startup_missing_surplus_and_malformed(self):
        case = [{"type": "op", "name": "A", "ret": 1}]
        for invoke, expected in [(lambda _: (_ for _ in ()).throw(OSError("launch")), "unreliable-not-run"),
                                 (lambda _: "", "unreliable-not-run"),
                                 (lambda _: b"MATCH\tx\nEXTRA\tx\n", "unreliable-not-run"),
                                 (lambda _: "broken", "unreliable-not-run")]:
            self.assertEqual(replay([("mock", case, "operators")], invoke)[0]["status"], expected)


    def test_independent_judgments_and_transform_bytes(self):
        cases = [{"type":"op","name":"fruit","ret":1,"capture":True,"label":"fruit"},
                 {"type":"op","name":"fruit","ret":True}, {"type":"op","name":"fruit","ret":"1"},
                 {"type":"op","name":"fruit","ret":2}, {"type":"op","name":"fruit","ret":None}]
        rows = replay([("synthetic", cases, "operators")], lambda lines: framed(lines, [("MATCH", "666f6f")]*5))
        self.assertEqual(rows[0]["status"], "unsupported-capture")
        self.assertEqual(rows[0]["judgment"], "pass")
        self.assertEqual(rows[0]["capture_payload"], "666f6f")
        self.assertEqual(rows[0]["unresolved_fields"], ["capture semantics", "unsupported key: label"])
        self.assertEqual([r["expectation_state"] for r in rows[1:]], ["unsupported","unsupported","malformed","null"])
        tfn = [{"type":"tfn","name":"fruit","output":""}, {"type":"tfn","name":"fruit","output":"fruit"}]
        transformed = replay([("fruit", tfn, "transformations")], lambda lines: framed(lines, [("OK", ""), ("OK", "6672756974")]))
        self.assertEqual([r["comparison"] for r in transformed], [True, True])

    def test_bad_framing_kind_and_payload_never_judge(self):
        case = [{"type":"op","name":"fruit","ret":1}]
        for output in (b"OK\t\n", b"MATCH\t00", b"MATCH\t00\nMATCH\t00\n", b"MATCH\tzg\n"):
            row = replay([("mock",case,"operators")], lambda _, out=output: out)[0]
            self.assertEqual(row["status"], "unreliable-not-run")
            self.assertNotIn("comparison", row)

    def test_case_accounting_capture_and_category_kats(self):
        cases = [
            {"type": "op", "name": "fruit", "input": "", "ret": 1, "capture": False},
            {"type": "op", "name": "fruit", "input": "pear", "ret": 1, "capture": True},
            {"type": "op", "name": "fruit", "input": "pear", "ret": 1, "capture": "yes"},
            {"type": "tfn", "name": "lowercase", "input": "Pear", "output": "pear"},
            {"type": "op", "name": "contains", "input": "pear", "ret": 1},
            {"type": "op", "name": "contains", "input": "\u00e9", "ret": 1},
            {"type": "op", "name": "contains", "input": r"A\x42", "ret": 1},
        ]
        sent = []
        def invoke(lines):
            sent.extend(lines)
            return framed(lines, [("MATCH", ""), ("MATCH", "66656172"), ("MATCH", ""), ("MATCH", ""), ("MATCH", "")])
        rows = replay([("synthetic-fruit", cases, "operators")], invoke)
        # The tfn in an operators category and malformed capture are retained, not dispatched.
        self.assertEqual([r["status"] for r in rows], ["pass", "unsupported-capture", "invalid-input", "type-category-conflict", "pass", "pass", "pass"])
        self.assertEqual(rows[0]["capture_state"], "valid")
        self.assertEqual(rows[1]["actual"], "66656172")
        self.assertEqual(rows[1]["capture_payload"], "66656172")
        self.assertEqual(rows[2]["capture_state"], "malformed")
        self.assertEqual(rows[0]["effective_input_hex"], "")
        self.assertEqual(rows[5]["effective_input_hex"], "c3a9")
        self.assertEqual(rows[6]["effective_input_hex"], "4142")
        self.assertEqual(len(sent), 5)

    def test_bad_case_does_not_drop_following_case_and_missing_differs_empty(self):
        cases = [None, {"type": "op", "name": "pear", "ret": 1},
                 {"type": "op", "name": "pear", "input": "", "param": "", "ret": 1}]
        sent = []
        def invoke(lines):
            sent.extend(lines)
            return framed(lines, [("MATCH", "")])
        rows = runner.replay_cases([("fruit", cases, "operators")], invoke)
        self.assertEqual([row["status"] for row in rows], ["invalid-input", "unsupported-param", "pass"])
        self.assertEqual(len(sent), 1)
        self.assertEqual(rows[1]["param_state"], "missing")
        self.assertIsNone(rows[1]["effective_param_hex"])
        self.assertEqual(rows[2]["param_state"], "valid")
        self.assertEqual(rows[2]["effective_param_hex"], "")
        self.assertEqual(rows[1]["input_state"], "missing")
        self.assertEqual(rows[2]["input_state"], "valid")
        self.assertEqual(rows[2]["effective_input_hex"], "")

    def test_param_backslash_escape_is_literal_upstream(self):
        sent = []
        def invoke(lines):
            sent.extend(lines)
            return b"MATCH\t\n"
        row = runner.replay_cases([("fruit", [{"type": "op", "name": "contains",
                    "param": r"p\x65ar", "input": "pear", "ret": 1}], "operators")], invoke)[0]
        self.assertEqual(row["raw_param_hex"], r"p\x65ar".encode().hex())
        self.assertEqual(row["effective_param_hex"], r"p\x65ar".encode().hex())
        self.assertIn("\t705c7836356172\t", sent[0])

if __name__ == "__main__": unittest.main()
