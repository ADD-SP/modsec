import sys
import hashlib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import paired_report
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "unit-replay"))
import replay


class PairedReportTests(unittest.TestCase):
    def setUp(self):
        self.discovery = {"cases": [{"category": "operators", "source": "operators/fruit.json", "ordinal": 0,
            "sha256": "fruit-hash", "case": {"name": "contains", "input": "apple", "param": "pear", "ret": 1}},
            {"category": "transformations", "source": "transformations/fruit.json", "ordinal": 0,
             "sha256": "transform-hash", "case": {"name": "lowercase", "input": "APPLE", "output": "apple"}}]}

    def test_report_retains_detached_source_expectations_and_occurrence_order(self):
        native, rust = self.stream("native"), self.stream("rust")
        native["rows"][1]["source_sha256"] = "transform-hash"
        rust["rows"][1]["source_sha256"] = "transform-hash"
        result = paired_report.report(self.discovery, native, rust)
        expected = result["streams"]["native"]["rows"][1]["source"]["case"]["output"]
        self.assertEqual(expected, "apple")
        self.assertIsNone(result["streams"]["native"]["rows"][0]["source"]["case"].get("output"))
        self.discovery["cases"][1]["case"]["output"] = "plum"
        native["rows"][1]["expected_output_raw"] = "plum"
        rust["rows"].reverse()
        self.assertEqual(result["streams"]["native"]["rows"][1]["source"]["case"]["output"], "apple")
        self.assertEqual(result["streams"]["native"]["rows"][1]["outcomes"][0]["expected_output_raw"], "apple")
        self.assertEqual([row["identity"]["ordinal"] for row in result["streams"]["native"]["rows"]], [0, 0])

    def test_transform_expectation_denominator_is_source_bound_at_report_assembly(self):
        discovery = {"cases": [
            {"category": "transformations", "source": "transformations/fruit.json", "ordinal": 0,
             "sha256": "fruit-digest", "case": {"name": "lowercase", "input": "Apple"}},
            {"category": "transformations", "source": "transformations/fruit.json", "ordinal": 1,
             "sha256": "fruit-digest", "case": {"name": "lowercase", "input": "Pear", "output": None}}]}
        def side(name, producer):
            rows = []
            for ordinal, word in enumerate(("Apple", "Pear")):
                raw = word.encode()
                rows.append({"category": "transformations", "source": "transformations/fruit.json",
                    "ordinal": ordinal, "id": f"transformations:transformations/fruit.json#{ordinal}",
                    "source_sha256": "fruit-digest", "input_hex": raw.hex(),
                    "input_sha256": hashlib.sha256(raw).hexdigest(),
                    "conversion_evidence": "upstream_json2bin_v1",
                    "expected_output_state": "missing" if ordinal == 0 else "invalid_expected_output",
                    "expected_output_raw": None, "expected_output_hex": None,
                    "actual_output_hex": word.lower().encode().hex(), "actual_equals_expected": None,
                    "assertion": "not_asserted" if ordinal == 0 else "invalid_expectation",
                    "adapter_error": None})
            return {"side": name, "producer": producer, "source_sha256": "fruit-digest", "rows": rows}
        result = paired_report.report(discovery, side("native", "modsecurity-unit-test-v1"),
                                      side("rust", "modsec-unit-replay-v1"))
        transforms = [row for row in result["comparisons"]]
        self.assertEqual([row["status"] for row in transforms], ["compared", "compared"])
        self.assertTrue(all(row["actuals_equal"] for row in transforms))
        for producer_side in ("native", "rust"):
            ledger = result["streams"][producer_side]["rows"]
            self.assertTrue(all(not row["expected_assertion_valid"] for row in ledger))
            self.assertTrue(all(row["measurement_valid"] for row in ledger))

    def test_registration_receipt_is_separate_complete_and_fail_closed(self):
        self.discovery["archive_sha256"] = "archive-fruit"
        receipt = {"schema_version": 1, "complete": True, "archive_sha256": "archive-fruit",
            "harness": "modsecurity-unit-test-v1", "binary": "modsecurity-unit-tests",
            "feature_flags": [], "invocation": ["unit-tests"], "discovery_status": "complete",
            "registered_count": 1,
            "memberships": [
                {"category": "operators", "path": "operators/fruit.json", "ordinal": 0,
                 "source_sha256": "fruit-hash", "registered": True},
                {"category": "transformations", "path": "transformations/fruit.json", "ordinal": 0,
                 "source_sha256": "transform-hash", "registered": False}]}
        result = paired_report.report(self.discovery, None, None, registration=receipt)
        ledger = result["accounting"]["declared_case_ledger"]
        self.assertEqual([row["registration_disposition"] for row in ledger],
                         ["registered", "unregistered"])
        self.assertEqual([row["disposition"] for row in ledger],
                         ["missing_sibling", "missing_sibling"])
        self.assertEqual(paired_report.report(self.discovery, None, None)["accounting"]
                         ["declared_case_ledger"][0]["registration_disposition"], "unknown")
        for mutation in (
            lambda r: r.update(complete=False),
            lambda r: r["memberships"][0].update(source_sha256="wrong-fruit"),
            lambda r: r["memberships"].append(dict(r["memberships"][0])),
            lambda r: r.update(discovery_status="partial"),
            lambda r: r.update(archive_sha256="other-archive"),
            lambda r: r.update(registered_count=2),
            lambda r: r["memberships"].pop(),
        ):
            changed = __import__("copy").deepcopy(receipt)
            mutation(changed)
            bad = paired_report.report(self.discovery, None, None, registration=changed)
            self.assertEqual(bad["registration"]["status"], "unavailable")
            self.assertEqual({row["registration_disposition"] for row in
                              bad["accounting"]["declared_case_ledger"]}, {"unknown"})

    def test_duplicate_declared_identity_invalidates_membership(self):
        self.discovery["archive_sha256"] = "archive-fruit"
        duplicate = dict(self.discovery["cases"][0])
        duplicate["case"] = dict(duplicate["case"], name="contains-again")
        self.discovery["cases"].append(duplicate)
        receipt = {"schema_version": 1, "complete": True, "archive_sha256": "archive-fruit",
            "harness": "modsecurity-unit-test-v1", "binary": "modsecurity-unit-tests",
            "feature_flags": [], "invocation": ["unit-tests"], "discovery_status": "complete",
            "registered_count": 1,
            "memberships": [{"category": "operators", "path": "operators/fruit.json", "ordinal": 0,
                "source_sha256": "fruit-hash", "registered": True},
                {"category": "transformations", "path": "transformations/fruit.json", "ordinal": 0,
                "source_sha256": "transform-hash", "registered": False}]}
        result = paired_report.report(self.discovery, None, None, registration=receipt)
        self.assertEqual(result["registration"]["status"], "unavailable")
        rows = result["accounting"]["declared_case_ledger"]
        self.assertEqual([row["registration_disposition"] for row in rows],
                         ["unknown", "unknown", "unknown"])

    def stream(self, side, obs=True):
        operator = {"id": "operators:operators/fruit.json#0", "category": "operators", "source": "operators/fruit.json", "ordinal": 0,
            "expected_raw": 1, "expected": True, "observation": obs, "assertion": "pass" if obs else "fail",
            "effective_input_hex": b"apple".hex(), "effective_param_hex": b"pear".hex(),
            "effective_input_sha256": hashlib.sha256(b"apple").hexdigest(),
            "source_sha256": "fruit-hash",
            "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1", "adapter_error": None}
        trans = {"id": "transformations:transformations/fruit.json#0", "category": "transformations", "source": "transformations/fruit.json", "ordinal": 0,
            "input_hex": b"APPLE".hex(), "input_sha256": __import__("hashlib").sha256(b"APPLE").hexdigest(),
            "conversion_evidence": "upstream_json2bin_v1", "expected_output_hex": b"apple".hex(), "expected_output_raw": "apple",
            "expected_output_state": "assertable", "actual_output_hex": b"apple".hex(), "actual_equals_expected": True,
            "assertion": "pass", "adapter_error": None}
        return {"side": side, "producer": paired_report.PRODUCERS[side], "source_sha256": "fruit-hash",
                "rows": [operator, trans]}

    def test_two_independently_attested_sides(self):
        n, r = self.stream("native"), self.stream("rust")
        n["rows"][1]["source_sha256"] = "transform-hash"
        r["rows"][1]["source_sha256"] = "transform-hash"
        result = paired_report.report(self.discovery, n, r)
        self.assertEqual([x["status"] for x in result["comparisons"]], ["compared", "compared"])
        # Both failed the same fixture assertion but their actuals differ.
        n["rows"][0]["observation"] = False
        n["rows"][0]["assertion"] = "fail"
        r["rows"][0]["observation"] = False
        r["rows"][0]["assertion"] = "fail"
        result = paired_report.report(self.discovery, n, r)
        op = next(x for x in result["comparisons"] if x["identity"][0] == "operators")
        self.assertTrue(op["actuals_equal"])
        r["rows"][0]["observation"] = True
        r["rows"][0]["assertion"] = "pass"
        self.assertFalse(next(x for x in paired_report.report(self.discovery, n, r)["comparisons"] if x["identity"][0] == "operators")["actuals_equal"])

    def test_empty_discovery_and_producer_streams_have_zero_unmatched_records(self):
        import json
        import fruit_operator_batch
        snapshots = {"operators/empty-fruit.json": b"[]",
                     "transformations/empty-fruit.json": b"[]"}
        batch = fruit_operator_batch.measure(snapshots)
        try:
            accounting = batch["report"]["accounting"]
            self.assertEqual(accounting["declared_cases"], 0)
            self.assertEqual(accounting["paired_cases"], 0)
            self.assertEqual(accounting["unmatched_records"], 0)
            self.assertEqual(batch["native"]["rows"], [])
            self.assertEqual(batch["rust"]["rows"], [])
        finally:
            batch["_temporary_directory"].cleanup()

    def test_missing_truncated_and_source_mismatched_records_fail_closed(self):
        native, rust = self.stream("native"), self.stream("rust")
        # An empty side is unavailable against the expected discovery inventory;
        # the projection emits explicit unavailable outcomes for missing rows.
        rust["rows"].clear()
        report = paired_report.report(self.discovery, native, rust)
        self.assertEqual([item["status"] for item in report["comparisons"]], ["unavailable", "unavailable"])
        # project_outcomes preserves the discovered position as `missing`;
        # paired_report then marks the pair unavailable.  Keep both facts
        # rather than manufacturing an unavailable producer record.
        self.assertTrue(all(item["rust"].get("status") == "missing" for item in report["comparisons"]))
        self.assertTrue(all(item["rust"].get("outcomes") == [] for item in report["comparisons"]))
        self.assertTrue(all(item["actuals_equal"] is None for item in report["comparisons"]))
        # A present record with stale source bytes is retained but cannot compare.
        rust = self.stream("rust")
        rust["rows"][0]["source_sha256"] = "different-source-digest"
        report = paired_report.report(self.discovery, native, rust)
        operator = next(item for item in report["comparisons"] if item["identity"][0] == "operators")
        self.assertEqual(operator["status"], "unavailable")
        self.assertIsNone(operator["actuals_equal"])

    def test_side_attestation_missing_duplicate_stale_and_malformed(self):
        n, r = self.stream("native"), self.stream("rust")
        n["rows"][1]["source_sha256"] = r["rows"][1]["source_sha256"] = "transform-hash"
        r["side"] = "native"
        self.assertTrue(all(x["status"] != "compared" for x in paired_report.report(self.discovery, n, r)["comparisons"]))
        r["side"] = "rust"
        r["rows"][0]["source_sha256"] = "stale"
        self.assertEqual(next(x for x in paired_report.report(self.discovery, n, r)["comparisons"] if x["identity"][0] == "operators")["status"], "unavailable")
        r["rows"][0]["ordinal"] = "zero"
        self.assertTrue(any(x["status"] in ("unavailable", "missing_sibling") for x in paired_report.report(self.discovery, n, r)["comparisons"]))
        r["rows"][0]["ordinal"] = 0
        r["rows"].append(dict(r["rows"][0]))
        self.assertTrue(any(x["status"] == "ambiguous" for x in paired_report.report(self.discovery, n, r)["comparisons"]))

    def test_duplicate_on_native_left_is_ambiguous(self):
        n, r = self.stream("native"), self.stream("rust")
        n["rows"][1]["source_sha256"] = r["rows"][1]["source_sha256"] = "transform-hash"
        n["rows"].append(dict(n["rows"][0]))
        op = next(x for x in paired_report.report(self.discovery, n, r)["comparisons"] if x["identity"][0] == "operators")
        self.assertEqual(op["status"], "ambiguous")

    def test_invalid_whole_stream_is_side_specific_unavailable(self):
        n, r = self.stream("native"), self.stream("rust")
        r["producer"] = "wrong-producer"
        result = paired_report.report(self.discovery, n, r)
        self.assertEqual(result["streams"]["rust"]["status"], "unavailable")
        self.assertIn("producer_mismatch", result["streams"]["rust"]["reasons"])
        self.assertEqual(result["streams"]["native"]["status"], "available")
        self.assertTrue(all(x["status"] == "unavailable" and "rust" in x["unavailable_sides"] for x in result["comparisons"]))

    def test_discovery_denominator_survives_both_missing_or_rejected_streams(self):
        for native, rust in ((None, None), (self.stream("native"), self.stream("rust"))):
            if native is not None:
                native["source_sha256"] = None
                rust["producer"] = "invalid"
            result = paired_report.report(self.discovery, native, rust)
            self.assertEqual(result["accounting"]["declared_cases"], 2)
            self.assertEqual(len(result["comparisons"]), 2)
            self.assertTrue(all(item["status"] == "unavailable" for item in result["comparisons"]))
            self.assertTrue(all(all(row["status"] == "missing" for row in item["native"]) for item in result["comparisons"]))
            self.assertTrue(all(all(row["status"] == "missing" for row in item["rust"]) for item in result["comparisons"]))

    def test_duplicate_discovery_positions_are_counted_as_rows_and_identity(self):
        duplicate = {"category": "operators", "source": "operators/fruit.json", "ordinal": 0,
                     "sha256": "different-fruit-digest", "case": {"name": "duplicate", "input": "x", "param": "x", "ret": 1}}
        discovery = {"cases": [self.discovery["cases"][0], duplicate]}
        result = paired_report.report(discovery, None, None)
        self.assertEqual(result["accounting"]["declared_cases"], 2)
        self.assertEqual(result["accounting"]["unique_declared_identities"], 1)
        self.assertEqual(result["accounting"]["duplicate_declared_case_rows"], 1)
        self.assertEqual(result["accounting"]["discovered_case_dispositions"], {"duplicate_source": 2})
        ledger = result["accounting"]["declared_case_ledger"]
        self.assertEqual([row["identity"]["sha256"] for row in ledger],
                         ["fruit-hash", "different-fruit-digest"])
        self.assertEqual([row["disposition"] for row in ledger], ["duplicate_source"] * 2)
        self.assertTrue(all(row["pair_disposition"] == "unavailable" for row in ledger))
        self.assertTrue(all(len(row["native_observations"]) == len(row["rust_observations"]) == 2 for row in ledger))
        self.assertTrue(all(all(obs["status"] == "duplicate_source" for obs in row["native_observations"] + row["rust_observations"]) for row in ledger))
        self.assertEqual(result["comparisons"][0]["status"], "unavailable")

    def test_failed_discovery_source_and_unexpected_records_remain_accounted(self):
        discovery = {"files": [
            {"category": "operators", "path": "operators/failed.json", "status": "failed",
             "failure_category": "read_error", "cases": []},
            {"category": "operators", "path": "operators/fruit.json", "status": "discovered",
             "sha256": "fruit-hash", "cases": [{"status": "discovered", "identity": {
                 "relative_path": "operators/fruit.json", "ordinal": 0, "sha256": "fruit-hash"},
                 "case": {"name": "contains", "input": "apple", "param": "pear", "ret": 1}}]}]}
        n, r = self.stream("native"), self.stream("rust")
        unexpected = dict(n["rows"][0], source="operators/unexpected.json",
                          id="operators:operators/unexpected.json#9", ordinal=9)
        n["rows"] = [unexpected]
        result = paired_report.report(discovery, n, r)
        self.assertEqual(result["accounting"]["declared_cases"], 1)
        self.assertEqual(result["accounting"]["unmatched_records"], 0)
        self.assertTrue(any(row["status"] == "unresolved_source" for side in ("native", "rust")
                            for row in result["streams"][side]["rows"]))
        self.assertTrue(any(row["status"] == "orphan" for row in result["streams"]["native"]["rows"]))
        self.assertEqual(len(result["comparisons"]), 1)
        self.assertNotEqual(result["comparisons"][0]["status"], "compared")
        case = result["accounting"]["declared_case_ledger"][0]
        self.assertEqual(case["pair_disposition"], result["comparisons"][0]["status"])
        self.assertEqual([row["status"] for row in case["native_observations"]], ["missing"])
        self.assertEqual([row["status"] for row in case["rust_observations"]], ["comparable"])

    def test_non_object_rows_are_preserved_as_invalid_not_missing(self):
        n, r = self.stream("native"), self.stream("rust")
        n["rows"][1]["source_sha256"] = r["rows"][1]["source_sha256"] = "transform-hash"
        n["rows"].append("malformed fruit row")
        result = paired_report.report(self.discovery, n, r)
        self.assertEqual(result["streams"]["native"]["status"], "available")
        invalid = result["malformed_rows"]["native"]
        self.assertEqual(invalid, [{"row_index": 2, "value": "malformed fruit row", "status": "invalid_non_object_row"}])
        self.assertTrue(any(row.get("status") == "invalid_non_object_row" for row in result["streams"]["native"]["rows"]))
        self.assertEqual([row["status"] for row in result["comparisons"]], ["compared", "compared"])

    def test_literal_operator_input_must_match_converted_fixture_bytes(self):
        n, r = self.stream("native"), self.stream("rust")
        n["rows"][1]["source_sha256"] = r["rows"][1]["source_sha256"] = "transform-hash"
        n["rows"][0]["effective_input_hex"] = b"\\x61pple".hex()
        n["rows"][0]["observation"] = r["rows"][0]["observation"] = False
        n["rows"][0]["assertion"] = r["rows"][0]["assertion"] = "fail"
        op = next(x for x in paired_report.report(self.discovery, n, r)["comparisons"] if x["identity"][0] == "operators")
        self.assertEqual(op["status"], "unavailable")
        self.assertIsNone(op["actuals_equal"])

    def test_empty_transformation_output_is_distinct_from_absent_output(self):
        discovery = {"cases": [{"category": "transformations", "source": "transformations/empty.json", "ordinal": 0,
            "sha256": "empty-hash", "case": {"name": "identity", "input": "x", "output": ""}}]}
        def stream(side):
            row = {"id": "transformations:transformations/empty.json#0", "category": "transformations",
                "source": "transformations/empty.json", "ordinal": 0, "input_hex": b"x".hex(),
                "input_sha256": __import__("hashlib").sha256(b"x").hexdigest(),
                "conversion_evidence": "upstream_json2bin_v1", "expected_output_hex": "", "expected_output_raw": "",
                "expected_output_state": "assertable", "actual_output_hex": "", "actual_equals_expected": True,
                "assertion": "pass", "adapter_error": None}
            return {"side": side, "producer": paired_report.PRODUCERS[side], "source_sha256": "empty-hash", "rows": [row]}
        n, r = stream("native"), stream("rust")
        compared = paired_report.report(discovery, n, r)["comparisons"][0]
        self.assertEqual(compared["status"], "compared")
        self.assertEqual(compared["native_actual"], "")
        del r["rows"][0]["actual_output_hex"]
        absent = paired_report.report(discovery, n, r)["comparisons"][0]
        self.assertEqual(absent["status"], "unavailable")
        self.assertIsNone(absent["actuals_equal"])

    def test_missing_expectation_keeps_measured_empty_output_comparable(self):
        discovery = {"cases": [{"category": "transformations", "source": "transformations/missing.json", "ordinal": 0,
            "sha256": "missing-hash", "case": {"name": "identity", "input": "", "type": "tfn"}}]}
        def stream(side):
            row = {"id": "transformations:transformations/missing.json#0", "category": "transformations",
                "source": "transformations/missing.json", "ordinal": 0, "input_hex": "",
                "input_sha256": __import__("hashlib").sha256(b"").hexdigest(),
                "conversion_evidence": "upstream_json2bin_v1", "expected_output_hex": None,
                "expected_output_raw": None, "expected_output_state": "missing", "actual_output_hex": "",
                "actual_equals_expected": None, "assertion": "not_asserted", "adapter_error": None}
            return {"side": side, "producer": paired_report.PRODUCERS[side], "source_sha256": "missing-hash", "rows": [row]}
        result = paired_report.report(discovery, stream("native"), stream("rust"))
        pair = result["comparisons"][0]
        self.assertEqual(pair["status"], "compared")
        self.assertEqual(pair["native_actual"], "")
        self.assertEqual(pair["rust_actual"], "")
        self.assertTrue(pair["actuals_equal"])
        self.assertEqual(pair["native"]["expected_assertion_valid"], False)

    def test_fruit_files_overlap_ordinals_and_reordered_rows_keep_source_identity(self):
        # Two files intentionally reuse ordinal zero; stream order is unrelated
        # to discovery order and must not become the join key.
        discovery = {"cases": [
            {"category": "operators", "source": "operators/pear.json", "ordinal": 0,
             "sha256": "pear-digest", "case": {"name": "contains", "input": "ripe pear", "param": "pear", "ret": 1}},
            {"category": "operators", "source": "operators/apple.json", "ordinal": 0,
             "sha256": "apple-digest", "case": {"name": "contains", "input": "ripe apple", "param": "pear", "ret": 0}}]}
        def row(path, digest, observed, expected):
            return {"id": f"operators:{path}#0", "category": "operators", "source": path,
                "ordinal": 0, "source_sha256": digest, "expected_raw": expected,
                "expected": bool(expected), "observation": observed,
                "assertion": "pass" if observed == bool(expected) else "fail",
                "effective_input_hex": ("ripe pear" if path.endswith("pear.json") else "ripe apple").encode().hex(),
                "effective_input_sha256": hashlib.sha256(("ripe pear" if path.endswith("pear.json") else "ripe apple").encode()).hexdigest(),
                "effective_param_hex": b"pear".hex(),
                "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1", "adapter_error": None}
        streams = {}
        for side in ("native", "rust"):
            # Both assertions fail against expectation: same actual remains
            # comparable, while a changed right-side actual is measurable.
            streams[side] = {"side": side, "producer": paired_report.PRODUCERS[side],
                "source_sha256": "stream-attestation", "rows": [
                    row("operators/apple.json", "apple-digest", True, 0),
                    row("operators/pear.json", "pear-digest", False, 1)]}
        result = paired_report.report(discovery, streams["native"], streams["rust"])
        self.assertEqual([item["status"] for item in result["comparisons"]], ["compared", "compared"])
        self.assertTrue(all(item["actuals_equal"] for item in result["comparisons"]))
        ledger = result["accounting"]["declared_case_ledger"]
        self.assertEqual(result["accounting"]["unique_declared_identities"], 2)
        self.assertEqual([item["identity"]["path"] for item in ledger],
                         ["operators/pear.json", "operators/apple.json"])
        self.assertEqual([item["pair_disposition"] for item in ledger], ["compared", "compared"])
        self.assertTrue(all(len(item["native_observations"]) == len(item["rust_observations"]) == 1
                            for item in ledger))
        streams["rust"]["rows"][0]["observation"] = False
        streams["rust"]["rows"][0]["assertion"] = "pass"
        comparison = next(item for item in paired_report.report(discovery, streams["native"], streams["rust"])["comparisons"]
                          if item["identity"][1] == "operators/apple.json")
        self.assertEqual(comparison["status"], "compared")
        self.assertFalse(comparison["actuals_equal"])

    def test_truncated_prepared_jsonl_is_retained_as_unavailable_not_comparable(self):
        n, r = self.stream("native"), self.stream("rust")
        n["rows"][1]["source_sha256"] = r["rows"][1]["source_sha256"] = "transform-hash"
        # A truncated JSON record is represented by the loader's explicit
        # invalid-line row and must never disappear into a missing/pass.
        from project_outcomes import load_jsonl
        import tempfile
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "truncated.jsonl"
            path.write_text('{"category":"operators",', encoding="utf-8")
            malformed = load_jsonl(path)
        r["rows"] = malformed
        report = paired_report.report(self.discovery, n, r)
        self.assertTrue(any(item.get("status") == "orphan" for item in report["streams"]["rust"]["rows"]))
        self.assertFalse(any(item["status"] == "compared" for item in report["comparisons"]))
    def test_operator_cstr_v2_projection_binds_conversion_version_and_bytes(self):
        cases = [("apple\0pear", "app\0le", b"apple", b"app"),
                 (r"apple\x00pear", r"app\x00le", b"apple\0pear", b"app\\x00le"),
                 ("", "", b"", b"")]
        for raw_input, param, converted, literal_param in cases:
            with self.subTest(raw_input=raw_input):
                discovery = {"cases": [{"category": "operators", "source": "operators/fruit.json",
                    "ordinal": 0, "sha256": "fruit-digest",
                    "case": {"input": raw_input, "param": param, "ret": 1}}]}
                row = {"id": "operators:operators/fruit.json#0", "category": "operators",
                    "source": "operators/fruit.json", "ordinal": 0, "source_sha256": "fruit-digest",
                    "expected_raw": 1, "expected": True, "observation": True, "assertion": "pass",
                    "adapter_error": None, "effective_input_hex": converted.hex(),
                    "effective_input_sha256": hashlib.sha256(converted).hexdigest(),
                    "effective_param_hex": literal_param.hex(),
                    "conversion_evidence": "unit_test_upstream_input_cstr_v2+utf8_param_cstr_v2"}
                project = paired_report.project_outcomes.project
                self.assertEqual(project(discovery, [row])[0]["status"], "comparable")
                for corrupt in ({"conversion_evidence": "unknown"},
                                {"effective_input_hex": b"wrong".hex()},
                                {"effective_input_sha256": hashlib.sha256(b"wrong").hexdigest()},
                                {"effective_param_hex": b"wrong".hex()}):
                    self.assertEqual(project(discovery, [row | corrupt])[0]["status"], "unreliable")
                if "\0" in raw_input:
                    legacy = row | {"conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1"}
                    self.assertEqual(project(discovery, [legacy])[0]["status"], "unreliable")

    def test_producer_operator_rows_accept_converted_bytes_and_literal_param(self):
        cases = [(r"A\x41\u0042", "\u00e9", b"AA\x42", b"\xc3\xa9"),
                 (r"\x80", r"\x41", b"\x80", b"\\x41"),
                 ("", "", b"", b"")]
        for index, (raw_input, param, converted, literal_param) in enumerate(cases):
            self.assertEqual(bytes.fromhex(replay.upstream_input(raw_input)), converted)
            self.assertEqual(bytes.fromhex(replay.encode(param)), literal_param)
            path = "operators/bytes.json"
            digest = "synthetic-digest"
            discovery = {"cases": [{"category": "operators", "source": path, "ordinal": index,
                "sha256": digest, "case": {"input": raw_input, "param": param, "ret": 1}}]}
            row = {"id": f"operators:{path}#{index}", "category": "operators", "source": path,
                "ordinal": index, "source_sha256": digest, "expected_raw": 1, "expected": True,
                "observation": True, "assertion": "pass", "adapter_error": None,
                "effective_input_hex": converted.hex(),
                "effective_input_sha256": hashlib.sha256(converted).hexdigest(),
                "effective_param_hex": (literal_param.encode("utf-8") if isinstance(literal_param, str) else literal_param).hex(),
                "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1"}
            projected = paired_report.project_outcomes.project(discovery, [row])
            self.assertEqual(projected[0]["status"], "comparable")
            self.assertEqual(projected[0]["operator_comparison"]["observation"], True)
            if not converted:
                self.assertEqual(row["effective_input_sha256"], hashlib.sha256(b"").hexdigest())
                self.assertEqual(projected[0]["operator_comparison"]["valid"], True)
                self.assertNotEqual(projected[0]["status"], "missing")
            for broken in ({k: v for k, v in row.items() if k != "effective_input_sha256"},
                           row | {"effective_input_sha256": hashlib.sha256(b"wrong").hexdigest()},
                           row | {"effective_input_sha256": None},
                           row | {"effective_input_hex": None},
                           row | {"effective_input_hex": "" if converted else None}):
                invalid = paired_report.project_outcomes.project(discovery, [broken])
                self.assertNotEqual(invalid[0]["status"], "comparable")
        malformed_case = {"input": r"\xZZ", "param": "literal", "ret": 1}
        self.assertIsNone(replay.upstream_input(malformed_case["input"]))
        malformed_discovery = {"cases": [{"category": "operators", "source": "operators/bad.json", "ordinal": 0,
            "sha256": "bad", "case": malformed_case}]}
        malformed_row = row | {"source": "operators/bad.json", "id": "operators:operators/bad.json#0",
            "ordinal": 0, "source_sha256": "bad", "effective_input_hex": None, "effective_input_sha256": None}
        self.assertEqual(paired_report.project_outcomes.project(malformed_discovery, [malformed_row])[0]["status"], "unreliable")


if __name__ == "__main__":
    unittest.main()
