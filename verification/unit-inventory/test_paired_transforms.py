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
from replay_transformations import replay_entry, replay_bound_entry


class PairedTransformTests(unittest.TestCase):
    def test_source_bound_transform_replay_and_detached_inputs(self):
        cases = [
            {"name": "lowercase", "input": "ApPlE", "output": "apple"},
            {"name": "lowercase", "input": "ApPlE", "output": "apple"},
            {"name": "none", "input": "PeAr", "output": "PeAr"},
        ]
        source_bytes = json.dumps(cases, separators=(",", ":")).encode()
        source = "synthetic/ordinal-binding.json"
        def feeder(request):
            operation, encoded = request.decode("ascii").strip().split("\t")
            raw = bytes.fromhex(encoded)
            return {"stdout": (raw.lower() if operation == "transform-lowercase" else raw).hex().encode()+b"\n",
                    "stderr": b"", "returncode": 0}
        rows = [replay_bound_entry(source_bytes, source, i, case, feeder)
                for i, case in enumerate(cases)]
        self.assertEqual([r["ordinal"] for r in rows], [0, 1, 2])
        self.assertEqual([r["source_sha256"] for r in rows],
                         [hashlib.sha256(source_bytes).hexdigest()] * 3)
        self.assertEqual([r["actual_output_hex"] for r in rows],
                         [b"apple".hex(), b"apple".hex(), b"PeAr".hex()])
        discovery = {"cases": [{"category": "transformations", "source": source,
            "ordinal": i, "sha256": rows[i]["source_sha256"], "case": case}
            for i, case in enumerate(cases)]}
        projected = project_outcomes.project(discovery, rows)
        self.assertTrue(all(r["measurement_valid"] for r in projected))
        with self.assertRaisesRegex(ValueError, "does not match source occurrence"):
            replay_bound_entry(source_bytes, source, 0, cases[1] | {"input": "Pear"}, feeder)
        with self.assertRaisesRegex(ValueError, "does not match source occurrence"):
            replay_bound_entry(source_bytes, source, 0, {**cases[0], "output": True}, feeder)
        with self.assertRaisesRegex(ValueError, "ordinal"):
            replay_bound_entry(source_bytes, source, True, cases[0], feeder)

    def test_invalid_expectation_echo_types_and_unassertable_equality_fail_closed(self):
        # Exact minimal regression: JSON false must not echo source 0, and
        # producer-declared equality must not become fixture equality absent bytes.
        cases = [
            {"name": "lowercase", "input": "ApPlE", "output": 0},
            {"name": "lowercase", "input": "PeAr", "output": {"nested": [False]}},
            {"name": "lowercase", "input": "PlUm"},
            {"name": "lowercase", "input": "KiWi", "output": "kiwi"},
        ]
        source_bytes = json.dumps(cases, separators=(",", ":")).encode() + b"\n"
        digest = hashlib.sha256(source_bytes).hexdigest()
        source = "synthetic/invalid-expectations.json"
        discovery = {"cases": [{"category": "transformations", "source": source,
            "ordinal": i, "sha256": digest, "case": case} for i, case in enumerate(cases)]}

        def feeder(request):
            _op, encoded = request.decode("ascii").strip().split("\t")
            actual = bytes.fromhex(encoded).lower()
            return {"stdout": actual.hex().encode() + b"\n", "stderr": b"", "returncode": 0}

        replayed = [replay_entry({"source": source, "ordinal": i, "case": case}, feeder,
                                 trusted_source_bytes=source_bytes) for i, case in enumerate(cases)]
        # False/0 and nested false/0 are not interchangeable in JSON metadata.
        replayed[0]["expected_output_raw"] = False
        replayed[1]["expected_output_raw"] = {"nested": [0]}
        replayed[2]["actual_equals_expected"] = True
        replayed[2]["assertion"] = "pass"
        projected = project_outcomes.project(discovery, replayed)
        self.assertTrue(all(row["measurement_valid"] for row in projected))
        self.assertEqual([row["measured_output_hex"] for row in projected],
                         [b"apple".hex(), b"pear".hex(), b"plum".hex(), b"kiwi".hex()])
        self.assertEqual([row["producer_assertion_valid"] for row in projected], [False, False, False, True])
        self.assertEqual([row["actual_equality"] for row in projected], [None, None, None, True])
        self.assertEqual([row["expected_assertion_valid"] for row in projected], [False, False, False, True])
        # An actual-vs-actual observation remains independent of source expectations.
        report = report_module.report(discovery, None, {"side": "rust",
            "producer": report_module.PRODUCERS["rust"], "source_sha256": digest, "rows": replayed})
        self.assertEqual(report["comparisons"][0]["status"], "unavailable")
        self.assertEqual(report["comparisons"][3]["rust"][0]["status"], "comparable")

    def test_authenticated_replay_entry_composes_with_report_and_missing_sibling(self):
        # Locally authored inert data is supplied as trusted bytes; no fixture
        # path is opened. Its digest and ordinal are independently declared.
        case = {"name": "lowercase", "input": "ApPlE"}
        source_bytes = (json.dumps([case], separators=(",", ":")) + "\n").encode()
        digest = hashlib.sha256(source_bytes).hexdigest()
        source = "synthetic/in-memory-fruit.json"
        discovery = {"cases": [{"category": "transformations", "source": source,
            "ordinal": 0, "sha256": digest, "case": case}]}

        def feeder(request):
            operation, encoded = request.decode("ascii").strip().split("\t")
            self.assertEqual(operation, "transform-lowercase")
            actual = bytes.fromhex(encoded).lower()
            return {"stdout": actual.hex().encode() + b"\n", "stderr": b"", "returncode": 0}

        row = replay_entry({"source": source, "ordinal": 0, "case": case}, feeder,
                           trusted_source_bytes=source_bytes)
        self.assertEqual(row["source_sha256"], digest)
        self.assertEqual(row["actual_output_hex"], b"apple".hex())
        self.assertEqual(row["execution_state"], "observed")
        self.assertEqual(row["assertion"], "not_asserted")
        # replay_entry is specifically the Rust producer format. Keep the
        # native stream absent rather than mislabelling a replay row as native.
        stream = {"side": "rust", "producer": report_module.PRODUCERS["rust"],
                  "source_sha256": digest, "rows": [row]}
        result = report_module.report(discovery, None, stream)
        comparison = result["comparisons"][0]
        self.assertEqual(comparison["identity"], ("transformations", source, 0))
        self.assertEqual(comparison["status"], "unavailable")
        projected = comparison["rust"][0]
        self.assertEqual(projected["status"], "comparable")
        self.assertTrue(projected["measurement_valid"])
        self.assertEqual(projected["measured_output_hex"], b"apple".hex())
        self.assertFalse(projected["expected_assertion_valid"])
        self.assertTrue(projected["producer_assertion_valid"])
        self.assertEqual(projected["outcomes"][0]["actual_output_hex"], b"apple".hex())
        self.assertEqual(result["accounting"]["unavailable_cases"], 1)
        self.assertEqual(result["streams"]["rust"]["status"], "available")

    def test_unattested_replay_entry_cannot_be_promoted_to_report_evidence(self):
        # replay_entry deliberately cannot authenticate this in-memory source:
        # preserve its None digest instead of promoting a declared digest.
        cases = [
            {"name": "lowercase", "input": "ApPlE", "output": "apple"},
            {"name": "lowercase", "input": "Pear"},
            {"name": "lowercase", "input": "PlUm", "output": None},
            {"name": "lowercase", "input": "KiWi", "output": "wrong"},
        ]
        source_bytes = json.dumps(cases, separators=(",", ":")).encode() + b"\n"
        digest = hashlib.sha256(source_bytes).hexdigest()
        path = "synthetic/fruit.json"
        discovery = {"cases": [{"category": "transformations", "source": path,
            "ordinal": i, "sha256": digest, "case": case} for i, case in enumerate(cases)]}
        def in_memory_adapter(request):
            operation, encoded = request.decode("ascii").strip().split("\t")
            self.assertEqual(operation, "transform-lowercase")
            return {"stdout": bytes.fromhex(encoded).lower().hex().encode() + b"\n",
                    "stderr": b"", "returncode": 0}
        # Supply the actual locally-authored bytes, but omit the final newline
        # used by the independently declared digest above. This keeps the
        # positive replay authentication real while exercising a detached
        # provenance mismatch without any file access.
        detached_bytes = source_bytes.rstrip(b"\n")
        self.assertNotEqual(hashlib.sha256(detached_bytes).hexdigest(), digest)
        replayed_rows = [replay_entry({"source": path,
            "ordinal": i, "case": case}, in_memory_adapter,
            trusted_source_bytes=detached_bytes) for i, case in enumerate(cases)]
        self.assertTrue(all(row["source_sha256"] == hashlib.sha256(detached_bytes).hexdigest()
                            for row in replayed_rows))
        self.assertEqual([row["actual_output_hex"] for row in replayed_rows],
                         [b"apple".hex(), b"pear".hex(), b"plum".hex(), b"kiwi".hex()])
        # replay_entry emits Rust-producer records: retain truthful attribution
        # even though the detached digest makes their observations unusable.
        # No native producer outcome is supplied or inferred here.
        stream = {"side": "rust", "producer": report_module.PRODUCERS["rust"],
                  "source_sha256": digest, "rows": replayed_rows}
        result = report_module.report(discovery, None, stream)
        self.assertTrue(all(row["status"] != "compared" for row in result["comparisons"]))
        self.assertTrue(all(row["status"] == "unavailable" for row in result["comparisons"]))
        self.assertEqual(result["streams"]["rust"]["status"], "available")
        self.assertTrue(all(not any(item.get("measurement_valid") for item in row["native"]) for row in result["comparisons"]))
        self.assertTrue(all(row["rust"][0]["outcomes"][0]["actual_output_hex"] in
                            {b"apple".hex(), b"pear".hex(), b"plum".hex(), b"kiwi".hex()}
                            for row in result["comparisons"]))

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

    def test_measured_fixed_fruit_rows_bind_source_occurrence_and_wire_output(self):
        """Exercise the paired report's actual Rust producer trust boundary."""
        report = paired_report()
        selected = [row for row in report["rows"] if row["ordinal"] in (0, 1, 2, 13)]
        self.assertEqual([row["ordinal"] for row in selected], [0, 1, 2, 13])
        self.assertEqual([row["rust"]["actual_hex"] for row in selected],
                         [b"apple".hex(), b"PeAr".hex(), "", b"apple".hex()])
        self.assertTrue(selected[2]["producer_validity"]["rust"])  # measured empty, not missing
        self.assertTrue(all(row["producer_validity"]["rust"] for row in selected))
        self.assertTrue(all(row["actuals_equal"] is True for row in selected))

        import paired_transforms
        original_replay = paired_transforms.replay_bound_entry
        def mutate_row(change):
            def replay(*args, **kwargs):
                row = original_replay(*args, **kwargs)
                if row.get("ordinal") == 0:
                    change(row)
                return row
            paired_transforms.replay_bound_entry = replay
            try:
                return paired_report()
            finally:
                paired_transforms.replay_bound_entry = original_replay

        # A self-consistent expected assertion and projected output cannot
        # override contradictory raw producer stdout.
        detached = mutate_row(lambda row: row.update(
            actual_output_hex=b"plum".hex(), actual_equals_expected=True, assertion="pass"))
        self.assertIsNone(detached["rows"][0]["rust"]["actual_hex"])
        self.assertIsNone(detached["rows"][0]["actuals_equal"])
        self.assertEqual(detached["rows"][0]["availability"], "unavailable")

        # The complete source occurrence is independently compared; changing
        # source_case alone cannot transfer a valid wire result to another case.
        wrong_case = mutate_row(lambda row: row.update(source_case={"type": "tfn", "name": "none",
                                                "input": "ApPlE", "output": "apple"}))
        self.assertIsNone(wrong_case["rows"][0]["rust"]["actual_hex"])
        self.assertFalse(wrong_case["rows"][0]["producer_validity"]["rust"])

        # Expected output remains an assertion only: a mismatch neither changes
        # the measured bytes nor makes the measurement unavailable.
        wrong_expected = [b"wrong", *[case[2] for case in CASES[1:]]]
        mismatch = paired_report(expected=wrong_expected)["rows"][0]
        self.assertTrue(mismatch["producer_validity"]["rust"])
        self.assertEqual(mismatch["rust"]["actual_hex"], b"apple".hex())
        self.assertFalse(mismatch["comparisons"]["rust_expectation"])

    def test_same_fixed_inputs_produce_measured_bytes_including_empty(self):
        report = paired_report()
        rows = report["rows"]
        self.assertEqual([r["ordinal"] for r in rows], list(range(len(CASES))))
        self.assertEqual([r["native"]["actual_hex"] for r in rows], [x[2].hex() for x in CASES])
        self.assertEqual([r["rust"]["actual_hex"] for r in rows], [x[2].hex() for x in CASES])
        self.assertTrue(all(r["actuals_equal"] is True for r in rows))
        self.assertTrue(all(r["producer_validity"]["native"] and r["producer_validity"]["rust"] for r in rows))
        self.assertEqual([r["producer_validity"]["entry_ordinal"] for r in rows], list(range(len(CASES))))

    def test_missing_expectation_still_measures_lowercase_identity_and_mixed_case(self):
        # None means the source occurrence genuinely has no `output` member;
        # it is not an expected empty byte string.
        expected = [case[2] for case in CASES]
        expected[0] = expected[1] = expected[13] = None
        rows = paired_report(expected=expected)["rows"]
        for ordinal, actual in ((0, b"apple"), (1, b"PeAr"), (13, b"apple")):
            row = rows[ordinal]
            self.assertEqual(row["native"]["actual_hex"], actual.hex())
            self.assertEqual(row["rust"]["actual_hex"], actual.hex())
            self.assertTrue(row["producer_validity"]["native"])
            self.assertTrue(row["producer_validity"]["rust"])
            self.assertTrue(row["actuals_equal"])
            self.assertEqual(row["expectation"]["native"]["state"], "missing")
            self.assertEqual(row["expectation"]["rust"]["state"], "not_asserted")
            self.assertIsNone(row["comparisons"]["native_expectation"])
            self.assertIsNone(row["comparisons"]["rust_expectation"])

    def test_directional_trims_are_distinct_from_trim_and_preserve_edges(self):
        rows = paired_report()["rows"]
        directional = {r["ordinal"]: r for r in rows if r["ordinal"] >= 5}
        self.assertEqual(directional[5]["native"]["actual_hex"], b"pear  ".hex())
        self.assertEqual(directional[6]["native"]["actual_hex"], b"  pear".hex())
        self.assertNotEqual(directional[5]["native"]["actual_hex"], b"pear".hex())
        self.assertEqual([directional[i]["rust"]["actual_hex"] for i in range(5, 13)],
                         [x[2].hex() for x in CASES[5:13]])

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
