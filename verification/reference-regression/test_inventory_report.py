import unittest
import copy
import hashlib
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from inventory_report import report
from stage_projection import project_pair


class InventoryReportTests(unittest.TestCase):
    def test_declaration_totals_exist_without_observations(self):
        inv = {"files": [{"tests": [{"identity": {"path": "fruit.json", "sha256": "a"*64,
                    "ordinal": 0}, "raw_case": {"expected": {"apple": 1, "pear": 2}}}]}]}
        out = report(inv, [], [], {"pairs": {}})
        totals = out["declaration_summary"]
        self.assertEqual(totals["case_position_count"], 1)
        self.assertEqual(totals["expectation_count"], 2)
        self.assertEqual(totals["actual_comparison_count"], 0)
        self.assertEqual(totals["paired_declaration_count"], 1)
        self.assertEqual(totals["native_assertion_count"], 0)

    def test_synthetic_two_case_two_stage_two_key_matrix_and_780_positions(self):
        # Ordinary synthetic fruit labels; declarations, not available rows,
        # establish every denominator. Keep source order and independent keys.
        files = [{"tests": []}]
        pairs = {}
        for ordinal in range(2):
            path, digest = f"fruit-{ordinal}.json", str(ordinal) * 64
            files[0]["tests"].append({"identity": {"path": path, "sha256": digest,
                "ordinal": ordinal}, "raw_case": {"expected": {"apple": 1, "pear": 2}}})
            stages = [{"source_index": i, "source_stage": label, "stage": label,
                       "transaction": f"fruit-tx-{ordinal}"}
                      for i, label in enumerate(("phase-apple", "phase-pear"))]
            pairs[f"{path}|{digest}|{ordinal}"] = {
                side: {"stage_bindings": copy.deepcopy(stages)}
                for side in ("native_manifest", "rust_manifest")}
        inv = {"files": files}
        totals = report(inv, [], [], {"pairs": pairs})["declaration_summary"]
        self.assertEqual((totals["case_position_count"], totals["stage_position_count"],
                          totals["expectation_count"], totals["expectation_known_count"]),
                         (2, 8, 4, 4))
        self.assertEqual(totals["actual_comparison_count"], 0)
        self.assertEqual(totals["native_assertion_count"], 0)
        # Generated synthetic ledger demonstrates arithmetic at a larger size;
        # it does not load fixture files or run either producer.
        ledger = {"files": [{"tests": [
            {"identity": {"path": f"synthetic/{i}.json", "sha256": f"{i:064x}",
                           "ordinal": i}, "raw_case": {"expected": {"apple": 1, "pear": 2}}}
            for i in range(780)]}]}
        large = report(ledger, [], [], {"pairs": {}})["declaration_summary"]
        self.assertEqual(large["case_position_count"], 780)
        self.assertEqual(large["expectation_count"], 1560)
        self.assertEqual(large["actual_comparison_count"], 0)

    def test_one_sided_wrong_digest_duplicate_orphan_and_unresolved_are_not_passes(self):
        inv = {"files": [{"tests": [{"identity": {"path": "fruit.json", "sha256": "a"*64,
            "ordinal": 0}, "raw_case": {"expected": {"apple": 1, "pear": 2}}}]}]}
        native = [{"relative_path": "fruit.json", "source_sha256": "a"*64, "ordinal": 0,
                   "http_assertion": {"apple": {"assertion": "matched"}}},
                  {"relative_path": "fruit.json", "source_sha256": "b"*64, "ordinal": 0}]
        rust = [{"path": "orphan.json", "source_file_sha256": "c"*64, "ordinal": 0}]
        out = report(inv, native, rust, {"pairs": {}})
        totals = out["declaration_summary"]
        self.assertEqual(totals["actual_comparison_count"], 0)
        self.assertEqual(totals["native_assertion_count"], 1)
        self.assertEqual(totals["native_orphan_count"], 1)
        self.assertEqual(totals["rust_orphan_count"], 1)
        self.assertEqual(totals["manifest_missing_or_duplicate_count"], 1)
        inv["files"][0]["tests"][0]["raw_case"] = {"expected": None}
        unresolved = report(inv, [], [], {"pairs": {}})["declaration_summary"]
        self.assertEqual(unresolved["expectation_count"], 1)
        self.assertEqual(unresolved["expectation_unresolved_count"], 1)
        self.assertEqual(unresolved["actual_comparison_count"], 0)

    def test_declaration_channels_are_independent_and_fail_closed(self):
        ident = {"suite":"synthetic", "revision":"r1", "root":"/fruit", "relative_path":"fruit.json",
                 "source_sha256":"a"*64, "ordinal":0, "base":"kat", "stage":"phase1", "transaction":"first"}
        declaration = {**ident, "bindings": {side:{"ordinal":0,"stage":"phase1","transaction":"first"}
                                               for side in ("native","rust")}}
        native = {**{k:v for k,v in ident.items() if k != "stage" and k != "transaction"}, "reliability":"reliable",
                  "observation":{"stages":[{"stage":"phase1","transaction":"first","status":403}]},
                  "assertion":{"expected":200,"actual":403,"disposition":"failed"}}
        rust = {**{k:v for k,v in ident.items() if k != "stage" and k != "transaction"}, "reliability":"reliable",
                "actual":{"stages":[{"stage":"phase1","transaction":"first","status":403}]},
                "assertions":[{"expected":200,"actual":403,"disposition":"failed"}]}
        out = project_pair(native, rust, declaration, ["status", "host_effect", "future_field"])
        fields = {row["field"]:row for row in out["actual_fields"]}
        self.assertEqual(fields["status"]["disposition"], "equal")
        self.assertEqual(fields["host_effect"]["availability"], "unavailable")
        self.assertEqual(fields["future_field"]["availability"], "unknown_mapping")
        self.assertEqual(out["expected_assertions"]["native"]["expected"], 200)
        self.assertEqual(out["native"]["assertion"]["actual"], 403)
        self.assertNotEqual(out["expected_assertions"]["native"]["expected"], fields["status"]["native"])
        del rust["actual"]["stages"][0]["status"]
        out = project_pair(native, rust, declaration, ["status"])
        self.assertEqual(out["actual_fields"][0]["availability"], "unavailable")
        declaration["bindings"]["rust"]["ordinal"] = 1
        out = project_pair(native, rust, declaration, ["status"])
        self.assertEqual(out["actual_fields"][0]["availability"], "untrusted_binding")

    def _bound_case(self, *, native_status=403, rust_status=403, native_execution="child_result_valid",
                    rust_disposition="all_phases_observed_incomplete"):
        """Actual v1 batch producer envelopes; declarations pin the synthetic slice."""
        path, digest, root = "suite/a/case.json", "a" * 64, "/synthetic/root"
        base = Path(__file__).resolve().parent
        native_producer = hashlib.sha256((base / "run_batch.py").read_bytes()).hexdigest()
        rust_producer = hashlib.sha256((base / "run_rust_batch.py").read_bytes()).hexdigest()
        runner_digest = hashlib.sha256((base / "run_fixture.py").read_bytes()).hexdigest()
        runtime_path = sys.executable
        native_runner = Path("/usr/local/lib/libmodsecurity.so").resolve()
        runtime_identity = {"runner_path": runtime_path,
                            "runner_sha256": hashlib.sha256(Path(runtime_path).read_bytes()).hexdigest(),
                            "modsecurity_library": str(native_runner),
                            "modsecurity_sha256": hashlib.sha256(native_runner.read_bytes()).hexdigest(),
                            "modsecurity_pkg_version": "3.0.17"}
        rust_binary = base.parents[1] / "target" / "debug" / "modsec-reference-regression-replay"
        rust_runtime_identity = {"binary_path": str(rust_binary),
                                 "binary_sha256": hashlib.sha256(rust_binary.read_bytes()).hexdigest()}
        inventory = {"files": [{"tests": [{"identity": {"path": path, "sha256": digest, "ordinal": 0}}]}]}
        native = [{"source_root": root, "relative_path": path, "source_sha256": digest,
                   "ordinal": 0, "execution": "child_result_valid", "child_exit_code": 0,
                   "producer_scope": {"schema": "native-batch-scope-v2", "producer": "run_batch.py", "producer_sha256": native_producer,
                       "runner_sha256": runner_digest, "runtime_identity": runtime_identity, "load_evidence": "observed", "initial_state": "fresh",
                       "configuration": {"kind": "fixture_rules_only", "explicit_engine_configuration": False},
                       "transaction_order": [0], "phase_order": ["phase1"], "fixture_identity": {"source_root": root,
                           "relative_path": path, "source_sha256": digest, "ordinal": 0}},
                   "http_assertion": {"disposition": "failed", "actual": 401},
                   "observation": {"stages": [{"stage": "request_headers", "status": native_status,
                                                "intervention": True}], "phase_calls": [
                       {"stage": "request_headers", "state": "called", "return_code": 0, "return_code_availability": "available"},
                       {"stage": "request_body", "state": "omitted", "return_code": None, "return_code_availability": "unavailable"},
                       {"stage": "response_headers", "state": "called", "return_code": 0, "return_code_availability": "available"},
                       {"stage": "response_body", "state": "called", "return_code": 0, "return_code_availability": "available"},
                       {"stage": "logging", "state": "called", "return_code": None, "return_code_availability": "unavailable"}]}}]
        rust = [{"root": root, "path": path, "source_file_sha256": digest, "ordinal": 0,
                 "disposition": rust_disposition,
                 "producer_scope": {"schema": "rust-batch-scope-v2", "producer": "run_rust_batch.py", "producer_sha256": rust_producer,
                     "crate_manifest": str(base / "rust-replay" / "Cargo.toml"),
                     "crate_manifest_sha256": hashlib.sha256((base / "rust-replay" / "Cargo.toml").read_bytes()).hexdigest(),
                     "runtime_identity": rust_runtime_identity,
                     "load_evidence": "observed", "initial_state": "fresh", "phase_order": ["phase1"],
                     "configuration": {"engine": "On"}, "transaction_order": [0],
                     "fixture_identity": {"root": root, "path": path,
                         "source_file_sha256": digest, "ordinal": 0}},
                 "assertions": [{"disposition": "failed", "actual": 402}],
                 "actual": {"kind": "acceptance", "stages": [{"stage": "request_headers", "status": rust_status,
                                         "intervention": True}]}}]
        common = {"suite": "synthetic", "revision": "fixture-v1", "root": root,
                  "relative_path": path, "source_sha256": digest, "ordinal": 0,
                  "base": "synthetic-base", "raw_reference": "fixture"}
        native[0]["producer_scope"]["initial_state"] = {"kind": "fresh_child_process_per_fixture_record"}
        rust[0]["producer_scope"]["initial_state"] = {"kind": "fresh_transaction_per_fixture_record"}
        common["verification_context"] = None
        binding = {"producer_versions": {"native": "run_batch.py", "rust": "run_rust_batch.py"},
                   "configuration": {"native": native[0]["producer_scope"]["configuration"], "rust": rust[0]["producer_scope"]["configuration"]},
                   "initial_state": {"native": native[0]["producer_scope"]["initial_state"], "rust": rust[0]["producer_scope"]["initial_state"]},
                   "transaction_order": {"native": [0], "rust": [0]}, "phase_order": {"native": ["phase1"], "rust": ["phase1"]},
                   "native_manifest": {**common, "producer_schema": "modsec-reference-run-batch/v1",
                       "source_root": root, "stage_bindings": [{"source_index": 0, "source_stage": "request_headers", "stage": "request_headers", "transaction": "tx0"}]},
                   "rust_manifest": {**common, "producer_schema": "modsec-rust-reference-run-batch/v1",
                       "stage_bindings": [{"source_index": 0, "source_stage": "request_headers", "stage": "request_headers", "transaction": "tx0"}]},
                   "correspondence": {**common, "stage": "request_headers", "transaction": "tx0",
                       "bindings": {"native": {"ordinal": 0, "stage": "request_headers", "transaction": "tx0"},
                                    "rust": {"ordinal": 0, "stage": "request_headers", "transaction": "tx0"}}},
                   "fields": ["status", "intervention"]}
        return inventory, native, rust, {"pairs": {"|".join((path, digest, "0")): binding}}

    def test_end_to_end_real_batch_shapes_compare_actual_despite_failed_assertions(self):
        out = report(*self._bound_case())
        comparison = out["paired_comparisons"][0]
        self.assertEqual(comparison["disposition"], "compared")
        self.assertEqual(comparison["execution_disposition"], "compared")
        self.assertEqual(comparison["actual_fields"][0]["disposition"], "equal")
        self.assertEqual(comparison["identity"], ("suite/a/case.json", "a" * 64, 0))
        self.assertEqual(out["matches"][0]["native"][0]["http_assertion"]["actual"], 401)
        self.assertEqual(out["matches"][0]["rust"][0]["assertions"][0]["actual"], 402)

    def test_strict_public_report_does_not_promote_legacy_rust_row(self):
        """Strict opt-in refuses rows without the measured source occurrence."""
        inventory, native, rust, declarations = self._bound_case()
        inventory["files"][0]["tests"][0]["raw_case"] = {
            "label": "apple", "expected": {"status": 403}}
        legacy = report(inventory, native, rust, declarations)
        strict = report(inventory, native, rust, declarations,
                        strict_rust_source_binding=True)
        self.assertEqual(legacy["paired_comparisons"][0]["disposition"], "compared")
        row = strict["paired_comparisons"][0]
        self.assertEqual(row["disposition"], "invalid_binding_or_evidence")
        self.assertEqual(row["reason"], "rust_source_case_mismatch")
        self.assertNotIn("actual_fields", row)
        self.assertEqual(strict["declaration_summary"]["actual_comparison_count"], 0)

    def test_strict_public_report_binds_exact_duplicate_occurrence_and_fails_closed(self):
        """Caller controls: source occurrence, identity, digest and result are independent."""
        inventory, native, rust, declarations = self._bound_case()
        source = {"label": "apple", "expected": {"status": 403}}
        test = inventory["files"][0]["tests"][0]
        test["raw_case"] = source
        row = rust[0]
        row["original_record"] = copy.deepcopy(source)
        # The actual producer's strict row shape is accepted when bound to the
        # exact source occurrence, without upgrading assertions to observations.
        good = report(inventory, native, rust, declarations,
                      strict_rust_source_binding=True)
        self.assertEqual(good["paired_comparisons"][0]["disposition"], "compared")
        self.assertEqual(good["paired_comparisons"][0]["identity"],
                         ("suite/a/case.json", "a" * 64, 0))

        # Duplicate occurrence has a distinct ordinal and declaration key;
        # the first producer row cannot be reused as evidence for it.
        duplicate = copy.deepcopy(test)
        duplicate["identity"]["ordinal"] = 1
        inventory["files"][0]["tests"].append(duplicate)
        rejected = report(inventory, native, rust, declarations,
                          strict_rust_source_binding=True)
        self.assertEqual(rejected["declaration_summary"]["actual_comparison_count"], 0)

        for field, wrong in (("original_record", {"label": "pear"}),
                             ("original_record", None)):
            altered = copy.deepcopy(row)
            altered[field] = wrong
            result = report({"files": [{"tests": [test]}]}, native,
                            [altered], declarations,
                            strict_rust_source_binding=True)
            self.assertEqual(result["paired_comparisons"][0]["disposition"],
                             "invalid_binding_or_evidence")
            self.assertEqual(result["declaration_summary"]["actual_comparison_count"], 0)

        wrong_digest = copy.deepcopy(rust[0])
        wrong_digest["source_file_sha256"] = "b" * 64
        result = report({"files": [{"tests": [test]}]}, native,
                        [wrong_digest], declarations,
                        strict_rust_source_binding=True)
        self.assertEqual(result["declaration_summary"]["actual_comparison_count"], 0)

        # A contradictory observation/raw stream is not a valid measured result.
        contradictory = copy.deepcopy(rust[0])
        contradictory["observation"] = "observed\\t{}"
        result = report({"files": [{"tests": [test]}]}, native,
                        [contradictory], declarations,
                        strict_rust_source_binding=True)
        self.assertNotEqual(result["declaration_summary"]["actual_comparison_count"], 1)

    def test_summary_keeps_native_and_rust_verdicts_separate_from_measured_stages(self):
        inv, native, rust, decl = self._bound_case(native_status=451, rust_status=453)
        native[0]["expected_assertions"] = {"status": {"expected": 452, "disposition": "mismatch"}}
        before = report(inv, native, rust, decl)["paired_comparisons"][0]
        self.assertEqual([row["native"] for row in before["actual_fields"] if row["field"] == "status"], [451])
        self.assertEqual([row["rust"] for row in before["actual_fields"] if row["field"] == "status"], [453])
        self.assertEqual(before["disposition"], "compared")
        self.assertEqual(report(inv, native, rust, decl)["matches"][0]["native"][0]["expected_assertions"], native[0]["expected_assertions"])
        self.assertEqual(report(inv, native, rust, decl)["matches"][0]["rust"][0]["assertions"], rust[0]["assertions"])
        native[0]["http_assertion"]["actual"] = 999
        rust[0]["assertions"][0]["actual"] = 999
        after = report(inv, native, rust, decl)["paired_comparisons"][0]
        self.assertEqual([row["native"] for row in after["actual_fields"] if row["field"] == "status"], [451])
        self.assertEqual([row["rust"] for row in after["actual_fields"] if row["field"] == "status"], [453])


    def test_end_to_end_different_actuals_and_unavailable_status_stay_visible(self):
        inv, native, rust, decl = self._bound_case(native_status=401, rust_status=403)
        changed = report(inv, native, rust, decl)["paired_comparisons"][0]
        self.assertEqual(changed["disposition"], "compared")
        self.assertEqual(changed["actual_fields"][0]["disposition"], "different")
        inv, native, rust, decl = self._bound_case()
        del native[0]["observation"]["stages"][0]["status"]
        missing = report(inv, native, rust, decl)["paired_comparisons"][0]
        self.assertEqual(missing["disposition"], "compared")
        self.assertEqual(missing["actual_fields"][0]["availability"], "prerequisite_failure")
        self.assertEqual(missing["identity"][0], "suite/a/case.json")

    def test_equal_rejection_is_not_execution_and_unavailable_load_is_explicit(self):
        inv, native, rust, decl = self._bound_case()
        native[0]["execution_disposition"] = "load_rejected"
        rust[0]["actual"] = {"kind": "load_rejection"}
        rejected = report(inv, native, rust, decl)["paired_comparisons"][0]
        self.assertEqual(rejected["disposition"], "load_only_no_execution_comparison")
        self.assertEqual(rejected["load_acceptance"]["disposition"], "equal_rejection_not_execution")
        self.assertTrue(all(f["disposition"] == "not_executed_or_unverified" for f in rejected["actual_fields"]))
        rust[0]["producer_scope"].pop("load_evidence")
        unavailable = report(inv, native, rust, decl)["paired_comparisons"][0]
        self.assertEqual(unavailable["load_acceptance"]["disposition"], "unavailable_evidence")

    def test_declared_scope_must_match_both_producer_records(self):
        inv, native, rust, decl = self._bound_case()
        native[0]["producer_scope"]["fixture_identity"]["ordinal"] = 7
        outcome = report(inv, native, rust, decl)["paired_comparisons"][0]
        self.assertEqual(outcome["disposition"], "scope_unavailable")
        self.assertIn("scope_identity_mismatch", outcome["reason"])

    def test_scope_binding_mismatch_is_rejected(self):
        inv, native, rust, decl = self._bound_case()
        decl["pairs"]["|".join(("suite/a/case.json", "a" * 64, "0"))]["transaction_order"]["rust"] = [9]
        outcome = report(inv, native, rust, decl)["paired_comparisons"][0]
        self.assertEqual(outcome["disposition"], "scope_unavailable")
        self.assertIn("binding_mismatch:transaction_order", outcome["reason"])

    def test_rust_crate_manifest_hash_must_identify_runtime_manifest(self):
        inv, native, rust, decl = self._bound_case()
        rust[0]["producer_scope"]["crate_manifest_sha256"] = "c" * 64
        outcome = report(inv, native, rust, decl)["paired_comparisons"][0]
        self.assertEqual(outcome["disposition"], "scope_unavailable")
        self.assertIn("crate_manifest_hash_mismatch", outcome["reason"])

    def test_missing_or_mismatched_measured_runtime_withholds_comparison(self):
        inv, native, rust, decl = self._bound_case()
        native[0]["producer_scope"].pop("runtime_identity")
        result = report(inv, native, rust, decl)["paired_comparisons"][0]
        self.assertEqual(result["disposition"], "scope_unavailable")
        self.assertIn("runtime_identity_unavailable", result["reason"])
        inv, native, rust, decl = self._bound_case()
        rust[0]["producer_scope"]["runtime_identity"]["binary_sha256"] = "0" * 64
        result = report(inv, native, rust, decl)["paired_comparisons"][0]
        self.assertEqual(result["disposition"], "scope_unavailable")
        self.assertIn("runtime_identity_unverified", result["reason"])

    def test_scope_hash_must_identify_local_producer_artifact(self):
        inv, native, rust, decl = self._bound_case()
        native[0]["producer_scope"]["producer_sha256"] = "b" * 64
        outcome = report(inv, native, rust, decl)["paired_comparisons"][0]
        self.assertEqual(outcome["disposition"], "scope_unavailable")
        self.assertIn("producer_artifact_hash_mismatch", outcome["reason"])

    def test_end_to_end_same_basename_sources_and_later_sibling(self):
        inv, n1, r1, d1 = self._bound_case()
        # Two source files with the same basename are carried through inventory,
        # native and Rust batches; one unavailable channel cannot swallow its sibling.
        left_path, right_path = "suite/a/case.json", "suite/b/case.json"
        for rows, key, digest_key in ((inv["files"][0]["tests"], "identity", "sha256"),):
            sibling = dict(rows[0]["identity"], path=right_path, sha256="b" * 64)
            rows.append({"identity": sibling})
        def clone(row, path, digest, rust_side=False):
            row = copy.deepcopy(row); row["path" if rust_side else "relative_path"] = path
            row["source_file_sha256" if rust_side else "source_sha256"] = digest
            fact = row["producer_scope"]["fixture_identity"]
            fact["path" if rust_side else "relative_path"] = path
            fact["source_file_sha256" if rust_side else "source_sha256"] = digest
            return row
        n1.append(clone(n1[0], right_path, "b" * 64)); r1.append(clone(r1[0], right_path, "b" * 64, True))
        del n1[0]["observation"]["stages"][0]["status"]
        original = d1["pairs"].pop("|".join((left_path, "a" * 64, "0")))
        sibling = copy.deepcopy(original)
        for manifest in (sibling["native_manifest"], sibling["rust_manifest"], sibling["correspondence"]):
            manifest["relative_path"] = right_path; manifest["source_sha256"] = "b" * 64
        d1["pairs"]["|".join((left_path, "a" * 64, "0"))] = original
        d1["pairs"]["|".join((right_path, "b" * 64, "0"))] = sibling
        out = report(inv, n1, r1, d1)
        self.assertEqual([x["identity"][0] for x in out["paired_comparisons"]], [left_path, right_path])
        self.assertEqual([x["disposition"] for x in out["paired_comparisons"]], ["compared", "compared"])
        self.assertEqual(out["matches"][0]["native"][0]["observation"]["stages"][0].get("status"), None)
        self.assertEqual(out["matches"][1]["native"][0]["observation"]["stages"][0]["status"], 403)

    def test_same_basename_is_distinguished_and_failures_preserved(self):
        inventory = {"files": [{"tests": [
            {"identity": {"path": "a/case.json", "sha256": "a" * 64, "ordinal": 0}},
            {"identity": {"path": "b/case.json", "sha256": "b" * 64, "ordinal": 0}},
        ]}]}
        native = [{"relative_path": p, "source_sha256": d, "ordinal": 0,
                   "assertion": "failed", "actual": {"status": 403}}
                  for p, d in (("a/case.json", "a" * 64), ("b/case.json", "b" * 64))]
        rust = [{"path": "a/case.json", "source_file_sha256": "a" * 64,
                 "ordinal": 0, "assertions": [{"disposition": "failed"}]}]
        out = report(inventory, native, rust, {"producer_versions": ["native", "rust"]})
        self.assertEqual([x["disposition"] for x in out["matches"]],
                         ["unique_pair", "missing_or_duplicate"])
        self.assertEqual(out["matches"][0]["native"][0]["actual"]["status"], 403)
        self.assertEqual(out["matches"][1]["native"][0]["assertion"], "failed")

    def test_orphan_and_duplicate_retained(self):
        inv = {"files": [{"tests": [{"identity": {"path": "x", "sha256": "c" * 64, "ordinal": 0}}]}]}
        row = {"relative_path": "x", "source_sha256": "c" * 64, "ordinal": 0}
        out = report(inv, [row, row], [{"path": "else", "source_file_sha256": "d" * 64, "ordinal": 0}], {})
        self.assertEqual(out["matches"][0]["native_count"], 2)
        self.assertEqual(out["native_orphans"], [])
        self.assertEqual(len(out["rust_orphans"]), 1)

    def test_repeated_manifest_identity_is_not_collapsed_or_positionally_paired(self):
        identity = {"path": "a/same.json", "sha256": "e" * 64, "ordinal": 0}
        inv = {"files": [{"tests": [{"identity": identity}, {"identity": identity}]}]}
        native = [{"relative_path": identity["path"], "source_sha256": identity["sha256"],
                   "ordinal": 0, "assertion": "failed", "actual": {"status": 401}}]
        rust = [{"path": identity["path"], "source_file_sha256": identity["sha256"],
                 "ordinal": 0, "assertions": [{"disposition": "failed"}],
                 "actual": {"stages": [{"status": 402}]}}]
        out = report(inv, native, rust, {})
        self.assertEqual(len(out["inventory_entries"]), 1)  # original file entry retained
        self.assertEqual(len(out["matches"]), 2)  # duplicate test declarations remain visible
        self.assertEqual([row["manifest_count"] for row in out["matches"]], [2, 2])
        self.assertTrue(all(row["disposition"] == "missing_or_duplicate" for row in out["matches"]))
        self.assertEqual(out["matches"][0]["native"][0]["actual"]["status"], 401)
        self.assertEqual(out["matches"][0]["rust"][0]["actual"]["stages"][0]["status"], 402)


class StrictMeasuredReportKats(unittest.TestCase):
    """Synthetic caller KATs, not native measurements or suite compatibility."""

    _bound_case = InventoryReportTests._bound_case

    @classmethod
    def setUpClass(cls):
        import subprocess
        from run_rust_batch import frame, parse_observation
        base = Path(__file__).resolve().parent
        binary = base.parents[1] / "target/debug/modsec-reference-regression-replay"
        cls.samples = []
        for transform, fruit in (("lowercase", "Apple"), ("none", "pear")):
            case = {"label": fruit, "rules": ["SecRuleEngine On",
                'SecRule REQUEST_HEADERS:X-Fruit "@streq apple" '
                f'"id:7101,phase:1,pass,log,msg:\'apple\',t:{transform}"'],
                "request": {"method": "GET", "uri": "/fruit/apple",
                            "headers": {"X-Fruit": fruit}},
                "expected": {"fruit_label": "deliberately-wrong-pear"}}
            completed = subprocess.run([str(binary)], input=frame(case) + "\n",
                                       text=True, capture_output=True, check=True, timeout=30)
            stdout = completed.stdout.rstrip("\n")
            observation = stdout.partition("\t")[2]
            actual = parse_observation(observation)
            if actual != {"kind": "acceptance", "stages": [
                    {"stage": stage, "result": "continue"} for stage in
                    ("request_headers", "request_body", "response_headers", "response_body", "logging")]}:
                raise AssertionError((stdout, actual))
            cls.samples.append((case, stdout, observation, actual))

    def measured_case(self):
        inv, native, rust, decl = self._bound_case()
        tests = inv["files"][0]["tests"]
        first_native, first_rust = copy.deepcopy(native[0]), copy.deepcopy(rust[0])
        first_binding = copy.deepcopy(next(iter(decl["pairs"].values())))
        native.clear(); rust.clear(); tests.clear(); decl["pairs"].clear()
        for ordinal, (case, stdout, observation, actual) in enumerate(self.samples):
            n, r, binding = copy.deepcopy((first_native, first_rust, first_binding))
            n["ordinal"] = r["ordinal"] = ordinal
            for row in (n, r):
                row["producer_scope"]["fixture_identity"]["ordinal"] = ordinal
            for key in ("native_manifest", "rust_manifest", "correspondence"):
                binding[key]["ordinal"] = ordinal
            for side in ("native", "rust"):
                binding["correspondence"]["bindings"][side]["ordinal"] = ordinal
            # These native envelopes are synthetic controls, NOT native execution.
            n["observation"]["stages"] = [{"stage": "request_headers", "messages": []}]
            r.update(original_record=copy.deepcopy(case), stdout=stdout,
                     observation=observation, actual=copy.deepcopy(actual))
            r["assertions"] = [{"disposition": "failed", "expected": "pear", "actual": "apple"}]
            binding["fields"] = ["messages"]
            identity = {"path": r["path"], "sha256": r["source_file_sha256"], "ordinal": ordinal}
            tests.append({"identity": identity, "raw_case": copy.deepcopy(case)})
            decl["pairs"]["|".join((r["path"], r["source_file_sha256"], str(ordinal)))] = binding
            native.append(n); rust.append(r)
        return inv, native, rust, decl

    def strict(self, args):
        return report(*args, strict_rust_source_binding=True)

    def test_receipt_admission_and_actual_load_acceptance_negative_control(self):
        args = self.measured_case()
        out = self.strict(args)
        self.assertEqual([a["reason"] for a in out["receipt_admissions"]],
                         ["admitted_identity_only"] * 2)
        self.assertEqual([a["receipt"]["identity"]["ordinal"]
                          for a in out["receipt_admissions"]], [0, 1])
        self.assertEqual(out["declaration_summary"]["receipt_admitted_count"], 2)
        for row in out["paired_comparisons"]:
            self.assertEqual(row["load_acceptance"], {
                "native": "acceptance", "rust": "acceptance",
                "disposition": "equal_acceptance"})
        # An inert synthetic reference rejection MUST differ from measured Rust
        # acceptance. This is a report KAT, not an observed native rejection.
        args[1][0]["execution_disposition"] = "load_rejected"
        changed = self.strict(args)
        first, sibling = changed["paired_comparisons"]
        self.assertEqual(first["load_acceptance"], {
            "native": "rejection", "rust": "acceptance", "disposition": "different"})
        self.assertEqual(first["disposition"], "load_only_no_execution_comparison")
        self.assertEqual(first["actual_fields"][0]["disposition"],
                         "not_executed_or_unverified")
        self.assertEqual(sibling["load_acceptance"]["disposition"], "equal_acceptance")
        self.assertEqual(sibling["mapping"]["reliability"], "reliable")

    def test_real_producer_and_failed_assertions_remain_unmeasured(self):
        args = self.measured_case()
        out = self.strict(args)
        self.assertEqual([r["disposition"] for r in out["paired_comparisons"]], ["compared"] * 2)
        for row in out["paired_comparisons"]:
            field = row["actual_fields"][0]
            self.assertEqual(field["disposition"], "invalid_or_missing")
            self.assertEqual(field["availability"], "unavailable")
            self.assertEqual(row["mapping"]["reliability"], "reliable")
        self.assertEqual(out["declaration_summary"]["actual_comparison_count"], 0)
        self.assertEqual(out["matches"][0]["rust"][0]["assertions"], args[2][0]["assertions"])
        self.assertEqual(out["matches"][0]["native"][0]["http_assertion"]["disposition"], "failed")
        self.assertEqual(out["matches"][0]["native"][0]["observation"]["stages"][0]["messages"], [])

    def test_missing_duplicate_digest_and_shuffled_occurrences(self):
        for mode in ("missing", "duplicate", "digest", "shuffle", "missing_native"):
            with self.subTest(mode=mode):
                args = self.measured_case(); rust = args[2]
                if mode == "missing": rust.pop(0)
                elif mode == "duplicate": rust.append(copy.deepcopy(rust[0]))
                elif mode == "digest": rust[0]["source_file_sha256"] = "b" * 64
                elif mode == "shuffle": rust.reverse()
                else: args[1].pop(0)
                out = self.strict(args)
                self.assertEqual(out["paired_comparisons"][0]["disposition"],
                    "compared" if mode == "shuffle" else "positional_ambiguity_or_missing")
                self.assertEqual(out["paired_comparisons"][1]["disposition"], "compared")
                self.assertEqual(out["declaration_summary"]["actual_comparison_count"], 0)
                if mode == "digest": self.assertEqual(len(out["rust_orphans"]), 1)

    def test_source_association_controls_do_not_swallow_sibling(self):
        for mode in ("missing_source", "wrong_source", "malformed_source", "swapped_record"):
            with self.subTest(mode=mode):
                args = self.measured_case(); source = args[0]["files"][0]["tests"][0]
                if mode == "missing_source": source.pop("raw_case")
                elif mode == "wrong_source": source["raw_case"]["label"] = "plum"
                elif mode == "malformed_source": source["raw_case"] = []
                else: args[2][0]["original_record"] = copy.deepcopy(args[2][1]["original_record"])
                out = self.strict(args)
                row = out["paired_comparisons"][0]
                self.assertEqual(row["disposition"], "invalid_binding_or_evidence")
                self.assertEqual(row["reason"], {
                    "missing_source": "inventory_source_case_unavailable",
                    "malformed_source": "source_case_must_be_object"}.get(mode, "rust_source_case_mismatch"))
                self.assertEqual(out["paired_comparisons"][1]["disposition"], "compared")

    def test_raw_missing_empty_and_contradictory_controls_are_detected(self):
        for mode in ("missing", "empty", "malformed", "wrong_stdout", "invented_empty", "wrong_actual"):
            with self.subTest(mode=mode):
                args = self.measured_case(); r = args[2][0]
                if mode == "missing": r.pop("stdout"); r.pop("observation")
                elif mode == "empty": r.update(stdout="observed\t", observation="")
                elif mode == "malformed": r.update(stdout="observed\tpear", observation="pear")
                elif mode == "wrong_stdout": r["stdout"] = "observed\tpear"
                elif mode == "invented_empty": r["actual"]["stages"][0]["messages"] = []
                else: r["actual"]["stages"][0]["result"] = "pear"
                out = self.strict(args)
                row = out["paired_comparisons"][0]
                self.assertEqual(row["disposition"], "compared")
                self.assertTrue(all(f["disposition"] not in ("equal", "different") for f in row["actual_fields"]))
                # Strict rejection is observable as unreliable prerequisites,
                # not a catch-all error or successful empty-stream comparison.
                self.assertEqual(row["actual_fields"][0]["availability"], "untrusted_binding")
                self.assertEqual(row["actual_fields"][0]["disposition"], "not_comparable")
                self.assertEqual(out["paired_comparisons"][1]["disposition"], "compared")
                self.assertEqual(out["paired_comparisons"][1]["actual_fields"][0]["availability"], "unavailable")
                self.assertEqual(out["declaration_summary"]["actual_comparison_count"], 0)


    def test_no_result_and_assertion_only_never_count_as_execution(self):
        for mode in ("no_actual", "null_actual", "assertion_only"):
            with self.subTest(mode=mode):
                args = self.measured_case(); r = args[2][0]
                if mode == "null_actual": r["actual"] = None
                else: r.pop("actual")
                if mode == "assertion_only":
                    r.pop("stdout"); r.pop("observation")
                out = self.strict(args)
                row = out["paired_comparisons"][0]
                self.assertEqual(row["disposition"], "load_only_no_execution_comparison")
                self.assertEqual(row["execution_disposition"], "not_executed_or_unverified")
                self.assertEqual(row["load_acceptance"]["disposition"], "unavailable_evidence")
                self.assertEqual(row["actual_fields"][0]["disposition"], "not_executed_or_unverified")
                self.assertEqual(out["declaration_summary"]["actual_comparison_count"], 0)
                self.assertEqual(out["paired_comparisons"][1]["mapping"]["reliability"], "reliable")
                self.assertEqual(out["matches"][0]["rust"][0]["assertions"], r["assertions"])

    def test_wrong_expectation_does_not_replace_observation(self):
        args = self.measured_case()
        before = self.strict(args)
        for source, row in zip(args[0]["files"][0]["tests"], args[2]):
            source["raw_case"]["expected"]["fruit_label"] = "orange"
            row["original_record"] = copy.deepcopy(source["raw_case"])
            row["assertions"][0]["expected"] = "orange"
        after = self.strict(args)
        self.assertEqual(before["paired_comparisons"], after["paired_comparisons"])


if __name__ == "__main__":
    unittest.main()
