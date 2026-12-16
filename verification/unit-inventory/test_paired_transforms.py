"""Synthetic end-to-end checks for paired native and Rust transform observations."""
import unittest
import sys
import glob
import hashlib
import json
import tempfile
from pathlib import Path
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from paired_transforms import CASES, paired_report, run_adapter
import project_outcomes
import paired_report as report_module
from replay_transformations import replay_entry


class PairedTransformTests(unittest.TestCase):
    def test_replay_entry_response_composes_into_report_stream(self):
        # The source declaration is an explicit trusted in-memory fixture; its
        # digest and positional identity are supplied independently of replay.
        cases = [
            {"name": "lowercase", "input": "ApPlE", "output": "apple"},
            {"name": "lowercase", "input": "Pear"},
            {"name": "lowercase", "input": "PlUm", "output": None},
            {"name": "lowercase", "input": "KiWi", "output": "wrong"},
        ]
        import hashlib
        import json
        source_bytes = json.dumps(cases, separators=(",", ":")).encode()
        digest = hashlib.sha256(source_bytes).hexdigest()
        path = "synthetic/fruit.json"
        discovery = {"cases": [{"category": "transformations", "source": path,
            "ordinal": i, "sha256": digest, "case": case} for i, case in enumerate(cases)]}
        def in_memory_adapter(request):
            operation, encoded = request.decode("ascii").strip().split("\t")
            self.assertEqual(operation, "transform-lowercase")
            return {"stdout": bytes.fromhex(encoded).lower().hex().encode() + b"\n",
                    "stderr": b"", "returncode": 0}
        def stream(side):
            rows = []
            for i, case in enumerate(cases):
                replayed = replay_entry({"source": path, "source_path": "__no_fixture_file__",
                    "ordinal": i, "case": case}, in_memory_adapter)
                # Conversion is a passive field mapping; trusted source identity
                # and digest come from declaration, never fabricated replay data.
                rows.append({"id": replayed["id"], "category": "transformations",
                    "source": path, "ordinal": i, "source_sha256": digest,
                    "input_hex": replayed["input_hex"], "input_sha256": replayed["input_sha256"],
                    "conversion_evidence": replayed["conversion_evidence"],
                    "expected_output_state": {"not_asserted":"missing"}.get(replayed["expected_output_state"], replayed["expected_output_state"]),
                    "expected_output_raw": replayed["expected_output_raw"],
                    "expected_output_hex": replayed["expected_output_hex"],
                    "actual_output_hex": replayed["actual_output_hex"],
                    "actual_equals_expected": replayed["actual_equals_expected"],
                    "assertion": replayed["assertion"], "adapter_error": replayed["adapter_error"]})
            return {"side": side, "producer": report_module.PRODUCERS[side],
                "source_sha256": digest, "rows": rows}
        result = report_module.report(discovery, stream("native"), stream("rust"))
        rows = result["comparisons"]
        self.assertEqual([r["status"] for r in rows], ["compared"] * 4)
        self.assertEqual([r["actuals_equal"] for r in rows], [True] * 4)
        for side in ("native", "rust"):
            ledger = result["streams"][side]["rows"]
            self.assertTrue(all(r["measurement_valid"] for r in ledger))
            self.assertEqual([r["expected_assertion_valid"] for r in ledger], [True, False, False, True])
        self.assertEqual(rows[0]["native_actual"], b"apple".hex())
        self.assertEqual(rows[1]["native_actual"], b"pear".hex())
        self.assertEqual(rows[2]["native_actual"], b"plum".hex())
        self.assertFalse(rows[3]["native"]["assertion"] == "pass")

    def test_actual_producer_projection_and_paired_report_vertical_kat(self):
        case = {"type": "tfn", "name": "lowercase", "input": "ApPlE", "output": "apple"}
        source_bytes = (json.dumps([case], separators=(",", ":")) + "\n").encode()
        digest = hashlib.sha256(source_bytes).hexdigest()
        root = Path(__file__).resolve().parents[2]
        with tempfile.TemporaryDirectory(dir=root) as tmp:
            source = Path(tmp) / "synthetic-fruit.json"
            source.write_bytes(source_bytes)
            relative = source.relative_to(root).as_posix()
            producer = replay_entry({"source": relative, "source_path": relative,
                                     "ordinal": 0, "case": case}, run_adapter)
            discovery = {"cases": [{"category": "transformations", "source": relative,
                "ordinal": 0, "sha256": digest, "case": case}]}
            projected = project_outcomes.project(discovery, [producer])[0]
            self.assertEqual(projected["status"], "comparable")
            self.assertEqual(projected["measured_output_hex"], b"apple".hex())
            self.assertTrue(projected["actual_equality"])
            # The existing paired native/Rust producer path independently
            # confirms the same ordinary synthetic lowercase behavior.
            paired = paired_report()
            self.assertTrue(any(row["actuals_equal"] is True and
                row["native"]["actual_hex"] == b"apple".hex() and
                row["rust"]["actual_hex"] == b"apple".hex() for row in paired["rows"]))

    def test_same_fixed_inputs_produce_measured_bytes_including_empty(self):
        report = paired_report()
        rows = report["rows"]
        self.assertEqual([r["ordinal"] for r in rows], list(range(len(CASES))))
        self.assertEqual([r["native"]["actual_hex"] for r in rows], [x[2].hex() for x in CASES])
        self.assertEqual([r["rust"]["actual_hex"] for r in rows], [x[2].hex() for x in CASES])
        self.assertTrue(all(r["actuals_equal"] is True for r in rows))
        self.assertTrue(all(r["producer_validity"]["native"] and r["producer_validity"]["rust"] for r in rows))
        self.assertEqual([r["producer_validity"]["entry_ordinal"] for r in rows], list(range(len(CASES))))

    def test_directional_trims_are_distinct_from_trim_and_preserve_edges(self):
        rows = paired_report()["rows"]
        directional = {r["ordinal"]: r for r in rows if r["ordinal"] >= 5}
        self.assertEqual(directional[5]["native"]["actual_hex"], b"pear  ".hex())
        self.assertEqual(directional[6]["native"]["actual_hex"], b"  pear".hex())
        self.assertNotEqual(directional[5]["native"]["actual_hex"], b"pear".hex())
        self.assertEqual([directional[i]["rust"]["actual_hex"] for i in range(5, 13)],
                         [x[2].hex() for x in CASES[5:]])

    def test_equal_actuals_do_not_hide_mismatched_expectations(self):
        wrong = [b"pear", *[x[2] for x in CASES[1:]]]
        row = paired_report(expected=wrong)["rows"][0]
        self.assertEqual(row["native"]["actual_hex"], row["rust"]["actual_hex"])
        self.assertTrue(row["actuals_equal"])
        self.assertFalse(row["comparisons"]["native_expectation"])
        self.assertFalse(row["comparisons"]["rust_expectation"])

    def test_wrong_expectation_does_not_change_measured_validity(self):
        row = paired_report(expected=[b"wrong", *[x[2] for x in CASES[1:]]])["rows"][0]
        self.assertTrue(row["producer_validity"]["native"])
        self.assertTrue(row["producer_validity"]["rust"])
        self.assertEqual(row["native"]["actual_hex"], "6170706c65")
        self.assertEqual(row["rust"]["actual_hex"], "6170706c65")

    def test_directional_trim_expectation_and_unavailable_sibling_are_separate(self):
        wrong = [x[2] for x in CASES]
        wrong[5] = b"pear"  # trimLeft's true result retains right-side spaces.
        report = paired_report(expected=wrong)
        row = report["rows"][5]
        self.assertEqual(report["scope"], "fixed synthetic lowercase/none/trim/trimLeft/trimRight/length fruit transformations only")
        self.assertEqual(row["native"]["actual_hex"], b"pear  ".hex())
        self.assertEqual(row["rust"]["actual_hex"], b"pear  ".hex())
        self.assertTrue(row["actuals_equal"])
        self.assertFalse(row["comparisons"]["native_expectation"])
        self.assertFalse(row["comparisons"]["rust_expectation"])

        def missing_right(request):
            if request.startswith(b"transform-trimRight\t"):
                return {"stdout": b"", "stderr": b"synthetic unavailable sibling", "returncode": 9}
            return run_adapter(request)

        unavailable = paired_report(rust_invoke=missing_right)["rows"][6]
        self.assertEqual(unavailable["native"]["actual_hex"], b"  pear".hex())
        self.assertIsNone(unavailable["rust"]["actual_hex"])
        self.assertIsNone(unavailable["actuals_equal"])
        self.assertEqual(unavailable["availability"], "unavailable")

    def test_transport_failures_are_unavailable_with_evidence(self):
        def fail(_request):
            return {"stdout": b"partial", "stderr": b"synthetic transport error", "returncode": 8}
        row = paired_report(rust_invoke=fail)["rows"][0]
        self.assertIsNone(row["rust"]["actual_hex"])
        self.assertIsNone(row["actuals_equal"])
        self.assertEqual(row["availability"], "unavailable")
        self.assertIsNotNone(row["rust"]["transport_error"])
        self.assertTrue(row["rust"]["raw_stdout_base64"])
        self.assertTrue(row["rust"]["raw_stderr_base64"])

    def test_short_native_stream_is_unavailable_not_an_exception(self):
        # A malformed native batch yields unreliable rows from replay_cases;
        # the report must not index past absent producer measurements.
        def short(_lines):
            return b""
        row = paired_report(native_invoke=short)["rows"][0]
        self.assertFalse(row["producer_validity"]["native"])
        self.assertIsNone(row["native"]["actual_hex"])
        self.assertEqual(row["availability"], "unavailable")

    def test_mutated_source_invalidates_both_producers(self):
        def mutate(_request):
            candidates = glob.glob(str(Path(__file__).resolve().parents[2] / "tmp*" / "immutable-fruit.input"))
            self.assertTrue(candidates)
            Path(candidates[0]).write_bytes(b"mutated")
            return {"stdout": b"6170706c65\n", "stderr": b"", "returncode": 0}
        row = paired_report(rust_invoke=mutate)["rows"][0]
        self.assertFalse(row["producer_validity"]["native"])
        self.assertFalse(row["producer_validity"]["rust"])
        self.assertIsNone(row["actuals_equal"])

    def test_native_row_with_stale_digest_is_unavailable(self):
        import paired_transforms
        original = paired_transforms.runner.replay_cases
        def stale(groups, invoke):
            rows = original(groups, invoke)
            rows[0]["source_sha256"] = "0" * 64
            rows[0]["identity"]["source_sha256"] = "0" * 64
            return rows
        paired_transforms.runner.replay_cases = stale
        try:
            row = paired_report()["rows"][0]
        finally:
            paired_transforms.runner.replay_cases = original
        self.assertFalse(row["producer_validity"]["native"])
        self.assertIsNone(row["native"]["actual_hex"])
        self.assertIsNone(row["actuals_equal"])


if __name__ == "__main__":
    unittest.main()
