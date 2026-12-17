import importlib.util
import unittest
import subprocess
import base64
import hashlib
import json
import tempfile
import sys
import io
from contextlib import redirect_stdout
from types import SimpleNamespace
from pathlib import Path
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("replay", Path(__file__).with_name("replay.py"))
replay = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(replay)


class ExpectationTests(unittest.TestCase):
    def test_synthetic_main_projection_paired_report_both_modes(self):
        """Carry actual main output through the real paired projection without a worker."""
        sys.path.insert(0, str(replay.ROOT / "verification/unit-inventory"))
        import paired_report

        for mode in ("stream", "batch"):
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                cases = [
                    {"name": "contains", "input": "apple", "param": "app", "ret": 1},
                    {"name": "contains", "input": "pear", "param": "pea"},
                    {"name": "contains", "input": "plum", "param": "plu"},
                    {"name": "contains", "input": "fig", "param": "f", "ret": "1"},
                    {"name": "contains", "input": "date", "param": "dat", "ret": 2},
                    {"name": "contains", "input": "lime", "param": "lim", "ret": [1]},
                ]
                raw = json.dumps({"cases": cases}, separators=(",", ":")).encode()
                digest = hashlib.sha256(raw).hexdigest()
                source = {"category": "operators", "source": "operators/synthetic-fruit.json",
                          "sha256": digest, "bytes_base64": base64.b64encode(raw).decode()}
                entries = [(dict(category="operators", source=source["source"], ordinal=i,
                                 original_ordinal_zero_based=i, source_sha256=digest), case)
                           for i, case in enumerate(cases)]
                snapshot, output = root / "snapshot.json", root / "actual.jsonl"
                snapshot.write_text(json.dumps({"sources": [source]}))

                stream_index = 0

                def canned(*_args, input=b"", **_kwargs):
                    nonlocal stream_index
                    count = len(input.splitlines())
                    if mode == "stream":
                        # The first two missing/declared cases deliberately differ.
                        value = b"0" if stream_index == 0 else b"1"
                        stream_index += 1
                        return SimpleNamespace(stdout=b"observed\t" + value + b"\n", stderr=b"", returncode=0)
                    return SimpleNamespace(stdout=b"observed\t0\nobserved\t1\n" + b"observed\t1\n" * (count - 2), stderr=b"", returncode=0)

                summary = io.StringIO()
                with patch.object(replay, "inventory_rows", return_value=iter(entries)), \
                     patch.object(replay.subprocess, "run", side_effect=canned), \
                     patch("sys.argv", ["replay.py", "--mode", mode, "--output", str(output),
                                         "--source-snapshot", str(snapshot)]), redirect_stdout(summary):
                    replay.main()
                counts = json.loads(summary.getvalue())
                self.assertEqual((counts["observed"], counts["assertion_pass"], counts["assertion_fail"],
                                  counts["total"]), (6, 0, 1, 6))
                actual_rows = [json.loads(line) for line in output.read_text().splitlines()]
                self.assertEqual([r["assertion"] for r in actual_rows],
                                 ["fail", "invalid_expectation", "invalid_expectation", "invalid_expectation",
                                  "invalid_expectation", "invalid_expectation"])
                self.assertEqual([r["observation"] for r in actual_rows], [False, True, True, True, True, True])
                self.assertEqual([r["expected_raw"] for r in actual_rows], [1, None, None, "1", 2, [1]])
                self.assertEqual([r["expected_state"] for r in actual_rows],
                                 ["declared", "missing", "missing", "unsupported", "malformed", "malformed"])
                discovery = {"cases": [{"category": "operators", "source": source["source"],
                    "ordinal": i, "sha256": digest, "case": case} for i, case in enumerate(cases)]}
                stream = {"side": "rust", "producer": paired_report.PRODUCERS["rust"],
                          "source_sha256": digest, "rows": actual_rows}
                native_rows = [dict(row) for row in actual_rows]
                # An absent actual is not the observed boolean False, even
                # when both source expectations are invalid.
                native_rows[1]["observation"] = None
                native_rows[2]["observation"] = False
                native = {"side": "native", "producer": paired_report.PRODUCERS["native"],
                          "source_sha256": digest, "rows": native_rows}
                result = paired_report.report(discovery, native, stream)
                ledger = result["accounting"]["declared_case_ledger"]
                self.assertEqual([r["native_observations"][0]["operator_comparison"]["observation"] for r in ledger], [False, None, False, True, True, True])
                self.assertEqual([r["expectation_availability"] for r in ledger],
                                 ["assertable", "invalid", "invalid", "invalid", "invalid", "invalid"])
                self.assertEqual([r["actuals_equal"] for r in result["comparisons"]],
                                 [True, None, False, True, True, True])
                self.assertEqual(result["comparisons"][1]["status"], "unavailable")

    def test_snapshot_to_report_uses_zero_based_ordinals_and_real_component(self):
        """Exercise trusted adapter results through source binding and report emission."""
        cases = [
            {"name": "contains", "input": "apple", "param": "app", "ret": 1},
            {"name": "futureOperator", "input": "pear", "param": "pea", "ret": 1},
            # A measured observation is retained even when its fixture assertion is wrong.
            {"name": "streq", "input": "plum", "param": "plum", "ret": 0},
        ]
        raw = json.dumps({"cases": cases}, separators=(",", ":")).encode()
        record = {"category": "operators", "source": "operators/fruit.json",
                  "sha256": hashlib.sha256(raw).hexdigest(),
                  "bytes_base64": base64.b64encode(raw).decode()}
        inventory = [(dict(category="operators", source=record["source"], ordinal=i + 1,
                           original_ordinal_zero_based=i), c)
                     for i, c in enumerate(cases)]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            snapshot, output = root / "snapshot.json", root / "report.jsonl"
            snapshot.write_text(json.dumps({"sources": [record]}), encoding="utf-8")
            with patch.object(replay, "inventory_rows", return_value=iter(inventory)), \
                 patch.object(sys, "argv", ["replay.py", "--source-snapshot", str(snapshot),
                                             "--output", str(output)]):
                replay.main()
            rows = [json.loads(line) for line in output.read_text().splitlines()]
        self.assertEqual([r["original_ordinal_zero_based"] for r in rows], [0, 1, 2])
        self.assertTrue(all(r["source_sha256"] == record["sha256"] for r in rows))
        self.assertEqual([(r["observation"], r["assertion"]) for r in rows],
                         [(True, "pass"), (None, "not_asserted"), (True, "fail")])
        self.assertEqual(rows[1]["adapter_error"], "unsupported_operator")
        self.assertIsNone(rows[2]["adapter_error"])

    def test_snapshot_binding_kat_matrix_on_synthetic_sources(self):
        """Public snapshot path accepts only byte-bound ordinal evidence."""
        cases = [
            {"name": "contains", "input": "apple", "param": "app", "ret": 1},
            {"name": "contains", "input": "pear", "param": "pea", "ret": 1},
        ]
        sources = {
            "operators/fruit/first.json": {"cases": cases},
            "operators/other/first.json": {"cases": [
                {"name": "contains", "input": "plum", "param": "plu", "ret": 1}]},
        }

        def make_record(path, case, ordinal=1, changed=False):
            data = sources[path]
            raw = json.dumps(data, separators=(",", ":")).encode()
            if changed:
                # Same ordinal, changed actual source bytes and digest: the old
                # inventory case cannot be authenticated against this snapshot.
                data = {"cases": [{**case, "input": "banana"}]}
                raw = json.dumps(data, separators=(",", ":")).encode()
            return {"category": "operators", "source": path,
                    "sha256": hashlib.sha256(raw).hexdigest(),
                    "bytes_base64": base64.b64encode(raw).decode(),
                    "ordinal": ordinal, "case": case}

        inventory = [
            ({"category": "operators", "source": "operators/fruit/first.json", "ordinal": 1}, cases[0]),
            ({"category": "operators", "source": "operators/fruit/first.json", "ordinal": 9}, cases[1]),
            ({"category": "operators", "source": "operators/missing.json", "ordinal": 1}, cases[0]),
            ({"category": "operators", "source": "operators/fruit/first.json", "ordinal": 1}, cases[0]),
            ({"category": "operators", "source": "operators/other/first.json", "ordinal": 1}, sources["operators/other/first.json"]["cases"][0]),
            ({"category": "operators", "source": "operators/fruit/first.json", "ordinal": 2}, cases[1]),
        ]
        records = [make_record("operators/fruit/first.json", cases[0]),
                   make_record("operators/other/first.json", sources["operators/other/first.json"]["cases"][0])]
        with tempfile.TemporaryDirectory() as directory:
            snapshot = Path(directory) / "snapshot.json"
            snapshot.write_text(json.dumps({"sources": records}), encoding="utf-8")
            with patch.object(replay, "inventory_rows", return_value=iter(inventory)):
                rows = list(replay.snapshot_rows(snapshot))
        self.assertEqual([r[0]["source"] for r in rows], [x[0]["source"] for x in inventory])
        self.assertIsNotNone(rows[0][0]["source_sha256"])
        self.assertEqual(rows[1][2], "source_snapshot_unavailable: changed_or_invalid_evidence")
        self.assertEqual(rows[2][2], "source_snapshot_unavailable: missing_or_ambiguous_source")
        self.assertIsNotNone(rows[3][0]["source_sha256"])
        self.assertIsNotNone(rows[4][0]["source_sha256"])
        self.assertIsNone(rows[5][0]["source_sha256"])

    def test_changed_snapshot_same_ordinal_is_terminal_unavailability(self):
        case = {"name": "contains", "input": "apple", "param": "app", "ret": 1}
        raw = json.dumps({"cases": [{**case, "input": "pear"}]}).encode()
        record = {"category": "operators", "source": "operators/fruit.json",
                  "sha256": hashlib.sha256(raw).hexdigest(),
                  "bytes_base64": base64.b64encode(raw).decode(), "case": case}
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "snapshot.json"
            path.write_text(json.dumps({"sources": [record]}))
            with patch.object(replay, "inventory_rows", return_value=iter([
                    ({"category": "operators", "source": record["source"], "ordinal": 1}, case)])):
                row = next(replay.snapshot_rows(path))
        self.assertEqual(row[2], "source_snapshot_unavailable: changed_or_invalid_evidence")
        self.assertIsNone(row[0]["source_sha256"])

    def test_duplicate_matching_snapshot_sources_are_ambiguous(self):
        case = {"name": "contains", "input": "apple", "param": "app", "ret": 1}
        raw = json.dumps({"cases": [case]}).encode()
        record = {"category": "operators", "source": "operators/fruit.json",
                  "sha256": hashlib.sha256(raw).hexdigest(),
                  "bytes_base64": base64.b64encode(raw).decode(), "ordinal": 1, "case": case}
        inventory = [(dict(category="operators", source=record["source"], ordinal=1), case)]
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "snapshot.json"
            path.write_text(json.dumps({"sources": [record, dict(record)]}), encoding="utf-8")
            with patch.object(replay, "inventory_rows", return_value=iter(inventory)):
                row = next(replay.snapshot_rows(path))
        self.assertEqual(row[2], "source_snapshot_unavailable: missing_or_ambiguous_source")
        self.assertIsNone(row[0]["source_sha256"])

    def test_production_binary_word_boundary_and_substring_controls(self):
        # Invoke the production adapter binary, preserving operands as encoded bytes.
        requests = [
            "containsWord\t6170706c65\t6170706c65\n",       # whole word
            "containsWord\t786170706c6579\t6170706c65\n", # bounded by letters: no
            "containsWord\t6170706c6521\t6170706c65\n",   # punctuation boundary
            "strmatch\t786170706c6579\t6170706c65\n",     # substring inside word
            "strmatch\t70656172\t6170706c65\n",           # absent substring
            "containsWord\t6170706c65\t\n",               # empty word
            "containsWord\t6170706c65\n",                  # missing parameter field
            "strmatch\tzz\t61\n",                         # malformed encoded input
            "containsWord\t61\tzz\n",                     # malformed encoded parameter
            "unknown\t61\t61\n",                           # unknown operator stays explicit
        ]
        proc = subprocess.run(["cargo", "run", "--locked", "--quiet", "-p", "modsec-unit-replay"],
                              cwd=replay.ROOT, input="".join(requests).encode(), capture_output=True)
        self.assertEqual(proc.returncode, 0, proc.stderr.decode(errors="replace"))
        self.assertEqual(proc.stdout.decode().splitlines(), [
            "observed\t1", "observed\t0", "observed\t1", "observed\t1", "observed\t0",
            "observed\t1", "adapter_field_count", "invalid_hex", "invalid_hex",
            "not_supported_operator",
        ])

    def test_fixture_integer_booleans(self):
        self.assertEqual(replay.decode_expectation(0), (False, None))
        self.assertEqual(replay.decode_expectation(1), (True, None))

    def test_invalid_expectations_are_distinct(self):
        for raw in (None, True, False, 2, -1, "1", [], {}):
            with self.subTest(raw=raw):
                self.assertEqual(replay.decode_expectation(raw), (None, "invalid_data_expectation"))

    def test_stream_response_requires_exact_record(self):
        self.assertEqual(replay.parse_stream_response(b"observed\t0\n"),
                         {"observation": False, "adapter_error": None})
        self.assertEqual(replay.parse_stream_response(b"observed\t1\n"),
                         {"observation": True, "adapter_error": None})
        for malformed in (b"observed\tgarbage1\n", b"observed\t10\n", b"observed\t1\textra\n",
                          b"observed\t1", b"observed\t1\n\n", b" observed\t1\n",
                          b"observed\t1 \n", b"observed\t1\r\n"):
            with self.subTest(output=malformed):
                self.assertEqual(replay.parse_stream_response(malformed),
                                 {"observation": None, "adapter_error": "malformed_adapter_output"})

    def test_batch_wire_framing_and_cardinality(self):
        self.assertEqual(replay.parse_batch_response(b"observed\t0\nnot_supported_operator\n", 2), [
            {"observation": False, "adapter_error": None},
            {"observation": None, "adapter_error": "not_supported_operator"},
        ])
        for raw, count in ((b"observed\t0\n\n", 1), (b"observed\t0", 1),
                           (b"observed\t0\nextra\n", 1), (b"", 1), (b"\n", 0)):
            with self.subTest(raw=raw, count=count), self.assertRaises(RuntimeError):
                replay.parse_batch_response(raw, count)
        for raw in (b" observed\t0\n", b"observed\t0 \n"):
            self.assertEqual(replay.parse_batch_response(raw, 1)[0]["adapter_error"],
                             "malformed_adapter_output")

    def test_stream_call_path_rejects_extra_record(self):
        # Exercise the actual stream invocation and result assignment, not only
        # the response parser helper.
        with patch.object(replay, "snapshot_rows", return_value=iter([
                ({"category": "operators", "source": "x", "ordinal": 1},
                 {"name": "contains", "input": "a", "param": "a", "ret": 1})])), \
             patch.object(replay.subprocess, "run", return_value=SimpleNamespace(
                 stdout=b"observed\t1\n\n", stderr=b"", returncode=0)), \
             patch("sys.argv", ["replay.py", "--mode", "stream", "--output", "/tmp/unit-replay-kat.jsonl", "--source-snapshot", "/tmp/snapshot.json"]):
            replay.main()
        import json
        result = json.loads(Path("/tmp/unit-replay-kat.jsonl").read_text())
        self.assertIsNone(result["observation"])
        self.assertEqual(result["adapter_error"], "malformed_adapter_output")

    def test_stream_invocation_faults_continue_and_preserve_partial_bytes(self):
        import base64, json
        fixtures = [("fault", {"name": "contains", "input": "a", "param": "a", "ret": 1}),
                    ("ok", {"name": "contains", "input": "b", "param": "b", "ret": 0})]
        entries = [(dict(category="operators", source=name, ordinal=i), case)
                   for i, (name, case) in enumerate(fixtures, 1)]
        output = Path("/tmp/unit-replay-stream-fault-kat.jsonl")
        calls = iter([subprocess.TimeoutExpired("adapter", 1, output=b"partial", stderr=b"timeout"),
                      SimpleNamespace(stdout=b"observed\t0\n", stderr=b"", returncode=0)])
        def invoke(*args, **kwargs):
            result = next(calls)
            if isinstance(result, BaseException): raise result
            return result
        with patch.object(replay, "snapshot_rows", return_value=iter(entries)), \
             patch.object(replay.subprocess, "run", side_effect=invoke), \
             patch("sys.argv", ["replay.py", "--mode", "stream", "--output", str(output), "--source-snapshot", "/tmp/snapshot.json"]):
            replay.main()
        rows = [json.loads(line) for line in output.read_text().splitlines()]
        self.assertEqual([row["id"] for row in rows], ["operators:fault#1", "operators:ok#2"])
        self.assertEqual(rows[0]["adapter_error"], "adapter_timeout")
        self.assertEqual(base64.b64decode(rows[0]["adapter_stdout_base64"]), b"partial")
        self.assertEqual(rows[1]["assertion"], "pass")


    def test_batch_call_path_assigns_only_cardinality_checked_results(self):
        import json
        fixtures = [
            ({"category": "operators", "source": "x", "ordinal": 1},
             {"name": "contains", "input": "a", "param": "a", "ret": 1}),
            ({"category": "operators", "source": "x", "ordinal": 2},
             {"name": "streq", "input": "b", "param": "b", "ret": 1}),
        ]
        output = Path("/tmp/unit-replay-batch-kat.jsonl")
        with patch.object(replay, "snapshot_rows", return_value=iter(fixtures)), \
             patch.object(replay.subprocess, "run", return_value=SimpleNamespace(
                 stdout=b"observed\t1\nobserved\t0\n", stderr=b"", returncode=0)) as run, \
             patch("sys.argv", ["replay.py", "--mode", "batch", "--output", str(output), "--source-snapshot", "/tmp/snapshot.json"]):
            replay.main()
        run.assert_called_once()
        valid = [json.loads(line) for line in output.read_text().splitlines()]
        self.assertEqual([row["observation"] for row in valid], [True, False])
        self.assertEqual([row["assertion"] for row in valid], ["pass", "fail"])

        output.unlink()
        with patch.object(replay, "snapshot_rows", return_value=iter(fixtures)), \
             patch.object(replay.subprocess, "run", return_value=SimpleNamespace(
                 stdout=b"observed\t1\nobserved\t0\nextra\n", stderr=b"", returncode=0)) as run, \
             patch("sys.argv", ["replay.py", "--mode", "batch", "--output", str(output), "--source-snapshot", "/tmp/snapshot.json"]):
            replay.main()
        run.assert_called_once()
        invalid = [json.loads(line) for line in output.read_text().splitlines()]
        self.assertEqual([row["id"] for row in invalid], ["operators:x#1", "operators:x#2"])
        self.assertEqual([row["input"] for row in invalid], ["a", "b"])
        self.assertEqual([row["expected"] for row in invalid], [True, True])
        self.assertEqual([row["observation"] for row in invalid], [None, None])
        self.assertEqual([row["assertion"] for row in invalid], ["not_asserted"] * 2)
        self.assertEqual([row["adapter_error"] for row in invalid], ["adapter_cardinality_error"] * 2)

        output.unlink()
        with patch.object(replay, "snapshot_rows", return_value=iter(fixtures)), \
             patch.object(replay.subprocess, "run", return_value=SimpleNamespace(
                 stdout=b"observed\t1\n", stderr=b"", returncode=0)), \
             patch("sys.argv", ["replay.py", "--mode", "batch", "--output", str(output), "--source-snapshot", "/tmp/snapshot.json"]):
            replay.main()
        short = [json.loads(line) for line in output.read_text().splitlines()]
        self.assertEqual([row["adapter_error"] for row in short], ["adapter_cardinality_error"] * 2)
        self.assertEqual([row["observation"] for row in short], [None, None])

    def test_empty_batch_is_successful_and_explicit_skip_keeps_identity(self):
        import json
        fixtures = [({"category": "operators", "source": "skip", "ordinal": 4},
                     {"name": "notYetSupported", "input": "x", "param": "y", "ret": 0})]
        output = Path("/tmp/unit-replay-empty-kat.jsonl")
        with patch.object(replay, "snapshot_rows", return_value=iter(fixtures)), \
             patch.object(replay.subprocess, "run", return_value=SimpleNamespace(
                 stdout=b"", stderr=b"", returncode=0)) as run, \
             patch("sys.argv", ["replay.py", "--mode", "batch", "--output", str(output), "--source-snapshot", "/tmp/snapshot.json"]):
            replay.main()
        run.assert_called_once()
        row = json.loads(output.read_text())
        self.assertEqual(row["id"], "operators:skip#4")
        self.assertEqual(row["expected"], False)
        self.assertIsNone(row["observation"])
        self.assertEqual(row["assertion"], "not_asserted")
        self.assertEqual(row["adapter_error"], "unsupported_operator")

    def test_batch_process_failure_retains_all_identities_and_error_evidence(self):
        import json
        fixtures = [
            ({"category": "operators", "source": "synthetic", "ordinal": n},
             {"name": "contains", "input": f"v{n}", "param": "v", "ret": n % 2})
            for n in (1, 2)]
        output = Path("/tmp/unit-replay-process-kat.jsonl")
        with patch.object(replay, "snapshot_rows", return_value=iter(fixtures)), \
             patch.object(replay.subprocess, "run", return_value=SimpleNamespace(
                 stdout=b"observed\t1\n", stderr=b"synthetic failure", returncode=7)), \
             patch("sys.argv", ["replay.py", "--mode", "batch", "--output", str(output), "--source-snapshot", "/tmp/snapshot.json"]):
            replay.main()
        rows = [json.loads(line) for line in output.read_text().splitlines()]
        self.assertEqual([row["ordinal"] for row in rows], [1, 2])
        self.assertEqual([row["expected"] for row in rows], [True, False])
        self.assertEqual([row["observation"] for row in rows], [None, None])
        self.assertEqual([row["assertion"] for row in rows], ["not_asserted"] * 2)
        self.assertEqual([row["adapter_error"] for row in rows], ["adapter_process_error"] * 2)
        self.assertEqual([row["adapter_returncode"] for row in rows], [7, 7])
        self.assertEqual([row["adapter_stderr"] for row in rows], ["synthetic failure"] * 2)

    def test_batch_invocation_errors_retain_every_identity(self):
        import json
        fixtures = [
            ({"category": "operators", "source": "synthetic", "ordinal": n},
             {"name": "contains", "input": f"x{n}", "param": "x", "ret": 1})
            for n in (1, 2)]
        for exc in (OSError("binary missing"),
                    subprocess.TimeoutExpired("cargo", 1, output=b"observed\t1\n", stderr=b"timed out")):
            with self.subTest(error=type(exc).__name__):
                output = Path("/tmp/unit-replay-invocation-kat.jsonl")
                with patch.object(replay, "snapshot_rows", return_value=iter(fixtures)), \
                     patch.object(replay.subprocess, "run", side_effect=exc), \
                     patch("sys.argv", ["replay.py", "--mode", "batch", "--output", str(output), "--source-snapshot", "/tmp/snapshot.json"]):
                    replay.main()
                rows = [json.loads(line) for line in output.read_text().splitlines()]
                self.assertEqual([row["ordinal"] for row in rows], [1, 2])
                self.assertEqual([row["input"] for row in rows], ["x1", "x2"])
                self.assertEqual([row["expected"] for row in rows], [True, True])
                self.assertEqual([row["observation"] for row in rows], [None, None])
                self.assertEqual([row["assertion"] for row in rows], ["not_asserted"] * 2)
                self.assertEqual([row["adapter_error"] for row in rows], ["adapter_invocation_error"] * 2)
                if isinstance(exc, subprocess.TimeoutExpired):
                    self.assertEqual([row["adapter_stdout_base64"] for row in rows], ["b2JzZXJ2ZWQJMQo="] * 2)
                    self.assertEqual([row["adapter_stderr"] for row in rows], ["timed out"] * 2)

    def test_word_operator_replay_preserves_provenance_and_expectations(self):
        import json
        fixtures = [
            (({"category": "operators", "source": "operators/containsWord.json", "ordinal": 6}),
             {"name": "containsWord", "input": "apple", "param": "apple", "ret": 1}),
            (({"category": "operators", "source": "operators/strmatch.json", "ordinal": 2}),
             {"name": "strmatch", "input": "pear", "param": "apple", "ret": 1}),
        ]
        output = Path("/tmp/unit-replay-word-provenance.jsonl")
        with patch.object(replay, "snapshot_rows", return_value=iter(fixtures)), \
             patch.object(replay.subprocess, "run", return_value=SimpleNamespace(
                 stdout=b"observed\t1\nobserved\t0\n", stderr=b"", returncode=0)), \
             patch("sys.argv", ["replay.py", "--mode", "batch", "--output", str(output), "--source-snapshot", "/tmp/snapshot.json"]):
            replay.main()
        rows = [json.loads(line) for line in output.read_text().splitlines()]
        self.assertEqual([(row["source"], row["ordinal"]) for row in rows], [
            ("operators/containsWord.json", 6), ("operators/strmatch.json", 2)])
        self.assertEqual([row["expected"] for row in rows], [True, True])
        self.assertEqual([row["observation"] for row in rows], [True, False])
        self.assertEqual([row["assertion"] for row in rows], ["pass", "fail"])


if __name__ == "__main__":
    unittest.main()
