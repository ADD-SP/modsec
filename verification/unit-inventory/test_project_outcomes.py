import unittest
import tempfile
import json
import hashlib
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import project_outcomes as projection
import extract


class ProjectionTests(unittest.TestCase):
    def test_projection_is_a_snapshot_of_typed_source_and_outcome_metadata(self):
        discovery = {"cases": [
            {"category": "transformations", "source": "fruit.json", "ordinal": 0,
             "sha256": "synthetic", "case": {"input": "APPLE", "output": "apple"}},
            {"category": "transformations", "source": "fruit.json", "ordinal": 1,
             "sha256": "synthetic", "case": {"input": "PEAR"}}]}
        outcomes = [{"category": "transformations", "source": "fruit.json", "ordinal": 0,
                     "source_sha256": "synthetic", "expected_output_state": "assertable",
                     "expected_output_raw": "apple", "adapter_error": None},
                    {"category": "transformations", "source": "fruit.json", "ordinal": 1,
                     "source_sha256": "synthetic", "expected_output_state": "not_asserted",
                     "expected_output_raw": None, "adapter_error": None}]
        rows = projection.project(discovery, outcomes)
        control = projection.project(
            {"cases": [{"category": "transformations", "source": "fruit.json", "ordinal": 0,
                        "sha256": "synthetic", "case": {"input": "APPLE", "output": "apple"}}]}, [])
        discovery["cases"][0]["case"]["output"] = "plum"
        outcomes[0]["expected_output_raw"] = "plum"
        outcomes[1]["expected_output_state"] = "assertable"
        outcomes.reverse()
        self.assertEqual(rows[0]["source"]["case"]["output"], "apple")
        self.assertEqual(rows[0]["outcomes"][0]["expected_output_raw"], "apple")
        self.assertEqual(rows[1]["source"]["case"], {"input": "PEAR"})
        self.assertEqual(rows[1]["outcomes"][0]["expected_output_state"], "not_asserted")
        self.assertEqual(control[0]["source"]["case"]["output"], "apple")

    def test_json_echo_comparison_is_recursive_and_type_sensitive(self):
        equal = projection._typed_json_equal
        self.assertFalse(equal(False, 0))
        self.assertFalse(equal(True, 1))
        self.assertFalse(equal({"x": [False]}, {"x": [0]}))
        self.assertTrue(equal({"x": [True, None]}, {"x": [True, None]}))
        self.assertFalse(equal({}, {"x": None}))  # absent differs from explicit null
        self.assertFalse(equal("", None))          # empty differs from absence/null
        self.assertTrue(equal("", ""))

    def test_known_unsupported_ordinal_remains_in_declaration_view(self):
        discovery = {"ordinal_base": 0, "files": [{"category": "operators", "path": "operators/fruit.json",
            "status": "discovered", "sha256": "immutable", "cases": [
                {"ordinal": 2, "identity": {"relative_path": "operators/fruit.json", "sha256": "immutable", "ordinal": 2},
                 "status": "unsupported", "original_value": "plum"},
                {"ordinal": 7, "identity": {"relative_path": "operators/fruit.json", "sha256": "immutable", "ordinal": 7},
                 "status": "discovered", "case": {"input": "pear", "ret": 1}}]}]}
        view = projection.declaration_view(discovery)
        self.assertEqual([row["identity"]["ordinal"] for row in view["rows"] if row["identity"]], [2, 7])
        self.assertEqual(view["rows"][0]["status"], "unresolved_source")
        self.assertEqual(view["rows"][0]["identity"]["ordinal"], 2)
        self.assertEqual(view["rows"][1]["identity"]["ordinal"], 7)
        self.assertEqual(view["denominators"]["declared_positions"], 2)

    def test_upstream_byte_conversion_known_answers_and_unresolved_escape(self):
        self.assertEqual(projection._upstream_bytes(r"A\x41\u0042"), b"AAB")
        self.assertEqual(projection._upstream_bytes(r"\x80"), b"\x80")
        self.assertEqual(projection._upstream_bytes(""), b"")
        self.assertIsNone(projection._upstream_bytes(r"\xG1"))

    def setUp(self):
        self.discovery = {"cases": [
            {"category": "operators", "source": "operators/fruit.json", "ordinal": 0,
             "sha256": "digest", "case": {"input": "apple", "ret": 1}},
            {"category": "operators", "source": "operators/fruit.json", "ordinal": 1,
             "sha256": "digest", "case": {"input": "pear", "ret": 0}},
            {"category": "transformations", "source": "transformations/fruit.json", "ordinal": 0,
             "sha256": "other", "case": {"input": "plum"}},
        ]}

    def outcome(self, ordinal, expected=True, observation=True, **extra):
        case = self.discovery["cases"][ordinal]["case"]
        raw = int(expected)
        row = {"category": "operators", "source": "operators/fruit.json", "ordinal": ordinal,
               "id": f"operators:operators/fruit.json#{ordinal}", "source_sha256": "digest",
               "expected_raw": raw, "expected": expected, "observation": observation,
               "effective_input_hex": case["input"].encode().hex(),
               "effective_input_sha256": hashlib.sha256(case["input"].encode()).hexdigest(), "effective_param_hex": "",
               "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1",
               "adapter_error": None, "assertion": "pass" if expected == observation else "fail"}
        row.update(extra)
        return row

    def test_real_extractor_nested_ledger_projects_cases_and_preserves_unresolved(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "operators").mkdir()
            (root / "transformations").mkdir()
            (root / "operators" / "fruit.json").write_text('[{"input":"apple","ret":1}, 7]', encoding="utf-8")
            (root / "operators" / "broken.json").write_text('{bad', encoding="utf-8")
            _, _, ledger = extract.extract(root)
        discovered = next(
            f for f in ledger["files"] if f.get("path") == "operators/fruit.json")
        row = {"category":"operators", "source":"operators/fruit.json", "ordinal":0,
               "id":"operators:operators/fruit.json#0", "expected_raw":1,
               "source_sha256":discovered["sha256"], "expected":True, "observation":True,
               "effective_input_hex":"apple".encode().hex(), "effective_input_sha256":hashlib.sha256(b"apple").hexdigest(), "effective_param_hex":"",
               "conversion_evidence":"unit_test_upstream_input_v1+utf8_param_v1", "adapter_error":None,
               "assertion":"pass"}
        result = projection.project(ledger, [row])
        projected = next(r for r in result if r["identity"] and r["identity"]["ordinal"] == 0)
        self.assertEqual(projected["status"], "comparable")
        self.assertEqual(projected["source"]["discovery_case"], discovered["cases"][0])
        self.assertTrue(any(r["status"] == "unresolved_source" and
                            r["source"].get("case", {}).get("original_value") == 7 for r in result))
        self.assertTrue(any(r["status"] == "unresolved_source" and
                            r["source"].get("failure_category") == "malformed_json" for r in result))

    def test_reordered_and_duplicate_rows_preserve_identity_and_label(self):
        rows = projection.project(self.discovery, [self.outcome(1, False, False), self.outcome(0), self.outcome(0)])
        by_ord = {r["identity"]["ordinal"]: r for r in rows if r["identity"] and r["identity"]["category"] == "operators"}
        self.assertEqual(by_ord[0]["status"], "duplicate")
        self.assertEqual(by_ord[1]["status"], "comparable")
        self.assertEqual(len(by_ord[0]["outcomes"]), 2)

    def test_malformed_missing_binding_conflicting_conversion_and_negative_kats(self):
        for row in (self.outcome(0, observation=1), self.outcome(0, source_sha256="stale"),
                    self.outcome(0, conversion_evidence="different"),
                    self.outcome(0, conversion_evidence=None),
                    self.outcome(0, effective_input_hex=None),
                    self.outcome(0, effective_input_hex=""),
                    self.outcome(0, adapter_error="unavailable"),
                    {k: v for k, v in self.outcome(0).items() if k != "adapter_error"}):
            result = projection.project(self.discovery, [row])
            self.assertNotEqual(result[0]["status"], "comparable")
        missing_digest = self.outcome(0)
        del missing_digest["source_sha256"]
        self.assertNotEqual(projection.project(self.discovery, [missing_digest])[0]["status"], "comparable")
        bound = projection.project(self.discovery, [missing_digest], {missing_digest.get("id"): "operators/fruit.json"})
        self.assertNotEqual(bound[0]["status"], "comparable")
        rows = projection.project(self.discovery, [{"category":"operators", "source":"elsewhere.json", "ordinal":0}])
        self.assertEqual(rows[-1]["status"], "orphan")
        self.assertTrue(any(r["status"] == "missing" for r in rows))

    def test_source_bound_conversion_digest_and_indeterminate_escape(self):
        discovered = {"cases": [{"category": "operators", "source": "operators/fruit.json", "ordinal": 0,
            "sha256": "digest", "case": {"input": r"p\x65ar", "param": "pear", "ret": 1}}]}
        effective = b"pear"
        row = {"category": "operators", "source": "operators/fruit.json", "ordinal": 0,
            "id": "operators:operators/fruit.json#0", "source_sha256": "digest", "expected_raw": 1,
            "expected": True, "observation": True, "assertion": "pass", "adapter_error": None,
            "effective_input_hex": effective.hex(), "effective_input_sha256": hashlib.sha256(effective).hexdigest(),
            "effective_param_hex": b"pear".hex(),
            "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1"}
        self.assertEqual(projection.project(discovered, [row])[0]["status"], "comparable")
        bad_digest = row | {"effective_input_sha256": hashlib.sha256(b"not pear").hexdigest()}
        self.assertNotEqual(projection.project(discovered, [bad_digest])[0]["status"], "comparable")
        malformed_source = {"cases": [{**discovered["cases"][0],
            "case": {"input": r"p\xG1", "param": "pear", "ret": 1}}]}
        self.assertNotEqual(projection.project(malformed_source, [row])[0]["status"], "comparable")

    def test_denominators_keep_measurement_and_fixture_assertability_independent(self):
        # No producer means no measurement, but an ordinary declared 0/1
        # expectation remains assertable in the immutable fixture denominator.
        view = projection.declaration_view(self.discovery)
        self.assertEqual(view["denominators"]["measurement_valid"], 0)
        self.assertEqual(view["denominators"]["expected_assertion_valid"], 2)

        discovered = {"cases": [{"category": "transformations", "source": "transformations/fruit.json",
            "ordinal": 0, "sha256": "digest", "case": {"name": "lowercase", "input": "APPLE", "output": "apple"}}]}
        producer = {"category": "transformations", "source": "transformations/fruit.json",
            "ordinal": 0, "source_sha256": "digest", "id": "transformations:transformations/fruit.json#0",
            "input_hex": b"APPLE".hex(), "input_sha256": hashlib.sha256(b"APPLE").hexdigest(),
            "conversion_evidence": "upstream_json2bin_v1", "expected_output_hex": None,
            "expected_output_raw": "mismatch", "expected_output_state": "invalid_expected_output",
            "actual_output_hex": b"apple".hex(), "actual_equals_expected": None,
            "assertion": "invalid_expectation", "adapter_error": None}
        row = projection.declaration_view(discovered, [producer])["rows"][0]
        self.assertTrue(row["measurement_valid"])
        self.assertTrue(row["expected_assertion_valid"])
        self.assertFalse(row["producer_assertion_valid"])
        self.assertEqual(row["status"], "unreliable")
        self.assertEqual(row["measured_output_hex"], b"apple".hex())
        self.assertTrue(row["actual_equality"])

    def test_transform_observations_cannot_change_source_assertion_denominator(self):
        discovery = {"cases": [
            {"category": "transformations", "source": "transformations/fruit.json", "ordinal": 0,
             "sha256": "digest", "case": {"name": "lowercase", "input": "Apple"}},
            {"category": "transformations", "source": "transformations/fruit.json", "ordinal": 1,
             "sha256": "digest", "case": {"name": "lowercase", "input": "Pear", "output": None}},
        ]}
        before = projection.declaration_view(discovery)
        self.assertEqual(before["denominators"]["expected_assertion_valid"], 0)
        def observation(ordinal, word):
            input_bytes = word.encode()
            return {"category": "transformations", "source": "transformations/fruit.json",
                "ordinal": ordinal, "id": f"transformations:transformations/fruit.json#{ordinal}",
                "source_sha256": "digest", "input_hex": input_bytes.hex(),
                "input_sha256": hashlib.sha256(input_bytes).hexdigest(),
                "conversion_evidence": "upstream_json2bin_v1", "expected_output_state": "missing" if ordinal == 0 else "invalid_expected_output",
                "expected_output_raw": None if ordinal == 0 else None,
                "expected_output_hex": None, "actual_output_hex": word.lower().encode().hex(),
                "actual_equals_expected": None, "assertion": "not_asserted" if ordinal == 0 else "invalid_expectation",
                "adapter_error": None}
        after = projection.declaration_view(discovery, [observation(0, "Apple"), observation(1, "Pear")])
        self.assertEqual(after["denominators"]["expected_assertion_valid"], 0)
        self.assertEqual(after["denominators"]["measurement_valid"], 2)
        self.assertTrue(all(not row["expected_assertion_valid"] for row in after["rows"]))
        self.assertEqual(after["rows"][0]["measured_output_hex"], b"apple".hex())
        self.assertEqual(after["rows"][1]["measured_output_hex"], b"pear".hex())

    def test_paired_operator_actual_verdicts_survive_two_failed_assertions(self):
        discovery = {"cases": [
            {"category": "operators", "source": "operators/fruit.json", "ordinal": 0,
             "sha256": "digest", "case": {"name": "streq", "input": "apple", "param": "pear", "ret": 1}},
            {"category": "operators", "source": "operators/fruit.json", "ordinal": 1,
             "sha256": "digest", "case": {"name": "streq", "input": "pear", "param": "apple", "ret": 0}}]}
        def row(i, observation):
            expected = bool(discovery["cases"][i]["case"]["ret"])
            return {"id": f"operators:operators/fruit.json#{i}", "category": "operators",
                    "source": "operators/fruit.json", "ordinal": i, "source_sha256": "digest",
                    "expected_raw": int(expected), "expected": expected, "observation": observation,
                    "assertion": "pass" if observation == expected else "fail", "adapter_error": None,
                    "effective_input_hex": discovery["cases"][i]["case"]["input"].encode().hex(),
                    "effective_input_sha256": hashlib.sha256(discovery["cases"][i]["case"]["input"].encode()).hexdigest(),
                    "effective_param_hex": discovery["cases"][i]["case"]["param"].encode().hex(),
                    "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1"}
        projected = projection.project(discovery, [row(0, False), row(1, True)])
        self.assertTrue(all(p["status"] == "comparable" and p["operator_comparison"]["valid"] for p in projected))
        self.assertEqual([p["operator_comparison"]["observation_agrees_with_fixture"] for p in projected], [False, False])
        self.assertEqual([p["operator_comparison"]["assertion_consistent_with_observation"] for p in projected], [True, True])
        self.assertEqual([p["outcomes"][0]["observation"] for p in projected], [False, True])
        for broken in (row(0, False) | {"source_sha256": "wrong"},
                       row(0, False) | {"ordinal": 1},
                       row(0, False) | {"effective_input_hex": "00"}):
            self.assertNotEqual(projection.project(discovery, [broken])[0]["status"], "comparable")

    def test_duplicate_discovery_identities_are_both_retained_and_flagged(self):
        duplicate = dict(self.discovery["cases"][0])
        result = projection.project({"cases": self.discovery["cases"] + [duplicate]},
                                    [self.outcome(0)])
        sources = [r for r in result if r["source"] is not None and
                   r["identity"] and r["identity"]["category"] == "operators" and
                   r["identity"]["ordinal"] == 0]
        self.assertEqual(len(sources), 2)
        self.assertTrue(all(r["status"] == "duplicate_source" for r in sources))
        self.assertTrue(any(r["status"] == "orphan" for r in result))

    def test_transformation_bytes_are_separate_from_assertion_and_fail_closed(self):
        discovery = {"cases": [{"category": "transformations", "source": "transformations/fruit.json",
                                 "ordinal": 0, "sha256": "digest",
                                 "case": {"name": "lowercase", "input": "APPLE", "output": "apple"}}]}
        def outcome(actual=b"apple", expected=b"apple", **changes):
            row = {"category": "transformations", "source": "transformations/fruit.json",
                   "ordinal": 0, "source_sha256": "digest", "id": "transformations:transformations/fruit.json#0",
                   "input_hex": b"APPLE".hex(), "input_sha256": __import__("hashlib").sha256(b"APPLE").hexdigest(),
                   "conversion_evidence": "upstream_json2bin_v1", "expected_output_hex": expected.hex(),
                   "expected_output_raw": expected.decode("ascii"), "expected_output_state": "assertable",
                   "actual_output_hex": actual.hex(), "actual_equals_expected": actual == expected,
                   "assertion": "pass" if actual == expected else "fail", "adapter_error": None}
            row.update(changes)
            return row
        def projected(row):
            return projection.project(discovery, [row])[0]
        same_wrong = projected(outcome(actual=b"pear", expected=b"apple", assertion="fail"))
        different_wrong = projected(outcome(actual=b"plum", expected=b"apple", assertion="fail"))
        self.assertEqual(same_wrong["status"], "comparable")
        self.assertFalse(same_wrong["actual_equality"])
        self.assertEqual(same_wrong["assertion"], "fail")
        self.assertEqual(different_wrong["status"], "comparable")
        self.assertFalse(different_wrong["actual_equality"])
        self.assertEqual(different_wrong["outcomes"][0]["expected_output_hex"], b"apple".hex())
        for broken in (outcome(expected=b""), outcome(input_sha256="stale"), outcome(source_sha256="stale"),
                       outcome(expected_output_hex="zz"), outcome(adapter_error="adapter_timeout"),
                       outcome(actual_equals_expected=False), outcome(assertion="fail"),
                       outcome(id="transformations:other#0")):
            row = projected(broken)
            self.assertNotEqual(row["status"], "comparable")
            if broken in (outcome(expected=b""), outcome(actual_equals_expected=False),
                          outcome(assertion="fail")):
                self.assertTrue(row["measured_output_valid"])
                self.assertEqual(row["measured_output_hex"], b"apple".hex())
        absent = outcome()
        del absent["actual_output_hex"]
        self.assertNotEqual(projected(absent)["status"], "comparable")
        empty_discovery = {"cases": [{**discovery["cases"][0], "case": {"name": "none", "input": "", "output": ""}}]}
        empty_outcome = outcome(actual=b"", expected=b"")
        empty_outcome["input_hex"] = ""
        empty_outcome["input_sha256"] = __import__("hashlib").sha256(b"").hexdigest()
        self.assertEqual(projection.project(empty_discovery, [empty_outcome])[0]["status"], "comparable")
        duplicated = projection.project(discovery, [outcome(), outcome(actual=b"pear", expected=b"apple")])
        self.assertEqual(duplicated[0]["status"], "duplicate")
        self.assertEqual(len(duplicated[0]["outcomes"]), 2)
        # An invalid row cannot poison a subsequent sibling identity.
        sibling_discovery = {"cases": discovery["cases"] + [{"category": "transformations",
            "source": "transformations/fruit.json", "ordinal": 1, "sha256": "digest",
            "case": {"name": "lowercase", "input": "PEAR", "output": "pear"}}]}
        sibling = outcome()
        sibling["ordinal"] = 1
        sibling["id"] = "transformations:transformations/fruit.json#1"
        sibling["input_hex"] = b"PEAR".hex()
        sibling["input_sha256"] = __import__("hashlib").sha256(b"PEAR").hexdigest()
        sibling["expected_output_raw"] = "pear"
        sibling["expected_output_hex"] = b"pear".hex()
        sibling["actual_output_hex"] = b"pear".hex()
        rows = projection.project(sibling_discovery, [outcome(adapter_error="bad"), sibling])
        self.assertEqual([r["status"] for r in rows], ["unreliable", "comparable"])

    def test_project_retains_measured_bytes_when_expectation_is_unavailable(self):
        # The measured result remains attributable to these exact synthetic source
        # bytes even though malformed/indeterminate fixture expectations cannot
        # support an assertion.
        with tempfile.TemporaryDirectory() as directory:
            source_bytes = b"synthetic immutable lowercase projection KAT\n"
            source_file = Path(directory) / "synthetic.json"
            source_file.write_bytes(source_bytes)
            source_hash = hashlib.sha256(source_file.read_bytes()).hexdigest()
            cases = [
                {"name": "lowercase", "input": "APPLE", "output": 7},
                {"name": "lowercase", "input": "PEAR", "output": r"\xG1"},
            ]
            discovery = {"cases": [
                {"category": "transformations", "source": "transformations/synthetic.json",
                 "ordinal": i, "sha256": source_hash, "case": case}
                for i, case in enumerate(cases)]}

            def result(i, **changes):
                case = cases[i]
                row = {"category": "transformations", "source": "transformations/synthetic.json",
                       "ordinal": i, "id": f"transformations:transformations/synthetic.json#{i}",
                       "source_sha256": source_hash,
                       "input_hex": case["input"].encode().hex(),
                       "input_sha256": hashlib.sha256(case["input"].encode()).hexdigest(),
                       "conversion_evidence": "upstream_json2bin_v1",
                       "expected_output_raw": case["output"],
                       "expected_output_state": ("invalid_expected_output" if i == 0 else "indeterminate_expected_output"),
                       "expected_output_hex": None, "actual_output_hex": b"apple".hex(),
                       "actual_equals_expected": None,
                       "assertion": ("invalid_expectation" if i == 0 else "indeterminate_expectation"),
                       "adapter_error": None}
                row.update(changes)
                return row

            projected = projection.project(discovery, [result(0), result(1)])
            self.assertEqual([row["status"] for row in projected], ["comparable", "comparable"])
            self.assertEqual([row["measured_output_hex"] for row in projected],
                             [b"apple".hex(), b"apple".hex()])
            self.assertTrue(all(row["measured_output_valid"] for row in projected))
            self.assertEqual([row["actual_equality"] for row in projected], [None, None])
            self.assertEqual([row["assertion"] for row in projected],
                             ["invalid_expectation", "indeterminate_expectation"])
            for i, stale in enumerate((result(0, source_sha256="stale"),
                                       result(1, input_sha256="stale"),
                                       result(0, actual_output_hex="zz"))):
                row = projection.project(discovery, [stale])[i if i < 2 else 0]
                self.assertNotEqual(row["status"], "comparable")
                self.assertIsNone(row["measured_output_hex"])


if __name__ == "__main__":
    unittest.main()
