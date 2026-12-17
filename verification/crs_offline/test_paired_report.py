"""Ordinary synthetic fruit-only pairing controls; no corpus or runner access."""
import unittest

from paired_report import native_observations, paired_report, rust_observations


def inventory():
    ident = {"path": "fruit.yaml", "sha256": "source-digest", "ordinal": 0}
    loads = {producer: {"load_instance": f"{producer}:fruit:load-0",
                       "profile_identity": {"logical_profile": "fruit", "sha256": "fruit-profile"}}
             for producer in ("native", "rust")}
    return {"files": [{"path": ident["path"], "sha256": ident["sha256"], "tests": [{
        "identity": ident, "ordinal": 0, "stages": [
            {"ordinal": 0, "identity": {**ident, "stage_ordinal": 0}, "load_identity": loads,
             "expectation": {"log": {"expect_ids": [41], "no_expect_id": 42}}},
            {"ordinal": 1, "identity": {**ident, "stage_ordinal": 1}, "load_identity": loads,
             "expectation": {"log": {"expect_id": 42, "no_expect_ids": [41]}}},
        ]}]}]}


def observation(producer, stage, ids):
    profile = {"logical_profile": "fruit", "sha256": "fruit-profile"}
    return {"path": "fruit.yaml", "sha256": "source-digest", "ordinal": 0,
            "stage_ordinal": stage, "producer": producer,
            "logging_completed": True, "native_stage_boundary": True,
            "stored_channel_observed": True, "actual_ordered_ids": ids,
            "startup_observations": [["ENGINE_STATE", "On"]],
            "transaction_association": {"load_instance": f"{producer}:fruit:load-0",
                                        "profile_identity": profile,
                                        "startup_observations": [["ENGINE_STATE", "On"]]},
            "raw_ref": f"{producer}-record-{stage}"}


class PairedReportTests(unittest.TestCase):
    def test_native_projection_retains_missing_stage_slot_and_raw_transcript(self):
        replay = {"fixture": "synthetic", "fixture_sha256": "digest", "ordinal": 0,
                  "native_output": "unterminated native fragment", "native_stderr": "decode error",
                  "native_returncode": 2, "prepared_stages": [{}, {}],
                  "stage_observations": [{"stage": 1, "logging_completed": True,
                      "stage_boundary": True, "stored_channel_observed": True,
                      "observed_log_ids": [41]}]}
        rows = native_observations(replay)
        self.assertEqual(len(rows), 2)
        self.assertEqual(rows[0]["actual_ordered_ids"], [41])
        self.assertIsNone(rows[1]["actual_ordered_ids"])
        self.assertEqual(rows[1]["raw_output"], replay["native_output"])
        self.assertEqual(rows[1]["raw_stderr"], "decode error")
        self.assertEqual(rows[1]["process_returncode"], 2)

    def test_startup_load_profile_binding_is_required_and_fail_closed(self):
        inv = inventory()
        stages = inv['files'][0]['tests'][0]['stages']
        expected = {'load_instance': 'native:original:decl',
                    'profile_identity': {'logical_profile': 'original', 'sha256': 'decl'}}
        for stage in stages:
            stage['load_identity'] = {'native': expected}
        good = observation('native', 0, [41])
        good['transaction_association'] = {**expected, 'startup_observations': [['ENGINE_STATE', 'On']]}
        good['transaction_association']['effective_settings'] = {
            'rule_engine': {'status': 'measured', 'value': False},
            'audit_engine': {'status': 'unknown'}}
        good['transaction_association']['declared_settings'] = {
            'rule_engine': {'status': 'explicit', 'value': 'Off'},
            'audit_engine': {'status': 'unset'}}
        row = paired_report(inv, [good], [])['rows'][0]
        self.assertEqual(row['native'][0]['load_binding_status'], 'valid')
        self.assertEqual(row['native'][0]['observation_status'], 'complete')
        raw_association = row['native'][0]['raw']['transaction_association']
        self.assertEqual(raw_association['effective_settings']['rule_engine']['value'], False)
        self.assertEqual(raw_association['effective_settings']['audit_engine']['status'], 'unknown')
        self.assertEqual(raw_association['declared_settings']['audit_engine']['status'], 'unset')
        for mutation in ('wrong_profile', 'missing_startup', 'missing_link'):
            bad = dict(good)
            bad['transaction_association'] = dict(good['transaction_association'])
            if mutation == 'wrong_profile':
                bad['transaction_association']['profile_identity'] = {'logical_profile': 'alternate', 'sha256': 'decl'}
            elif mutation == 'missing_startup':
                bad['transaction_association']['startup_observations'] = []
            else:
                bad.pop('transaction_association')
            result = paired_report(inv, [bad], [])
            observed = result['rows'][0]['native'][0]
            self.assertNotEqual(observed['observation_status'], 'complete')
            self.assertEqual(observed['actual_ordered_ids'], None)
            self.assertEqual(observed['assertions'], [])

    def test_missing_load_receipt_cannot_be_complete_or_comparable(self):
        native = observation("native", 0, [41])
        native.pop("transaction_association")
        rust = observation("rust", 0, [41])
        result = paired_report(inventory(), [native], [rust])
        observed = result["rows"][0]["native"][0]
        self.assertEqual(observed["load_binding_status"], "unavailable")
        self.assertEqual(observed["observation_status"], "load_evidence_unavailable")
        self.assertIsNone(observed["actual_ordered_ids"])
        self.assertEqual(result["rows"][0]["actual_ids_comparison"], "unavailable")

    def test_explicit_declaration_mode_never_falls_back_to_embedded_identity(self):
        inv = inventory()
        native = observation("native", 0, [41])
        # Keep the embedded identity valid: only the independent input is bad.
        declarations = {"entries": [
            {"path": "fruit.yaml", "sha256": "source-digest", "ordinal": 0,
             "stage_ordinal": 1, "producers": {"native": {
                 "load_instance": "native:fruit:load-0",
                 "profile_identity": {"logical_profile": "fruit",
                                      "sha256": "fruit-profile"}}}},
            {"path": "fruit.yaml", "sha256": "source-digest", "ordinal": 0,
             "stage_ordinal": 1, "producers": {"native": {
                 "load_instance": "native:fruit:load-0",
                 "profile_identity": {"logical_profile": "fruit",
                                      "sha256": "fruit-profile"}}}},
        ]}
        for entries in (declarations["entries"][:1], declarations["entries"]):
            with self.subTest(entry_count=len(entries)):
                result = paired_report(inv, [native], [], {"entries": entries})
                observed = result["rows"][0]["native"][0]
                self.assertEqual(observed["load_binding_status"], "unavailable")
                self.assertEqual(observed["observation_status"],
                                 "load_evidence_unavailable")
                self.assertIsNone(observed["actual_ordered_ids"])

    def test_duplicate_inventory_declarations_are_ambiguous_not_extra_credit(self):
        inv = inventory()
        stage = inv["files"][0]["tests"][0]["stages"][0]
        declaration = {"path": "fruit.yaml", "sha256": "source-digest",
                       "ordinal": 0, "stage_ordinal": 0,
                       "producers": {"native": {
                           "load_instance": "native:fruit:load-0",
                           "profile_identity": {"logical_profile": "fruit",
                                                "sha256": "fruit-profile"}}}}
        for duplicate in (dict(declaration), {**declaration, "producers": {
                "native": {"load_instance": "native:other",
                           "profile_identity": {"logical_profile": "other",
                                                "sha256": "other"}}}}):
            with self.subTest(conflicting=duplicate != declaration):
                result = paired_report(inv, [observation("native", 0, [41])], [],
                                       {"entries": [declaration, duplicate]})
                row = result["rows"][0]
                self.assertEqual(row["native"][0]["observation_status"],
                                 "load_declaration_ambiguous")
                self.assertEqual(row["native"][0]["assertions"], [])
                self.assertEqual(row["native_vs_expected"], "unavailable")
                self.assertEqual(result["run_status"], "incomplete")

    def test_distinct_occurrence_declarations_join_in_order(self):
        inv = inventory()
        entry = {"path": "fruit.yaml", "sha256": "source-digest", "ordinal": 0,
                 "stage_ordinal": 0, "producers": {
                     producer: {"load_instance": f"{producer}:fruit:load-0",
                                "profile_identity": {"logical_profile": "fruit",
                                                     "sha256": "fruit-profile"}}
                     for producer in ("native", "rust")}}
        second = {**entry, "stage_ordinal": 1}
        result = paired_report(inv,
            [observation("native", 0, [41]), observation("native", 1, [42])],
            [observation("rust", 0, [41]), observation("rust", 1, [42])],
            {"entries": [second, entry]})
        self.assertEqual([row["actual_ids_comparison"] for row in result["rows"]],
                         ["equal", "equal"])
        self.assertEqual(result["run_status"], "pass")

    def test_boolean_stage_declaration_cannot_alias_numeric_identity(self):
        inv = inventory()
        entry = {"path": "fruit.yaml", "sha256": "source-digest",
                 "ordinal": 0, "stage_ordinal": False, "producers": {
                     "native": {"load_instance": "native:fruit:load-0",
                                "profile_identity": {"logical_profile": "fruit",
                                                     "sha256": "fruit-profile"}}}}
        result = paired_report(inv, [observation("native", 0, [41])], [],
                               {"entries": [entry]})
        row = result["rows"][0]
        self.assertEqual(row["native"][0]["load_binding_status"], "unavailable")
        self.assertEqual(row["native"][0]["observation_status"],
                         "load_evidence_unavailable")
        self.assertEqual(row["native"][0]["assertions"], [])
        self.assertEqual(row["native_vs_expected"], "unavailable")
        self.assertEqual(result["run_status"], "incomplete")

    def test_boolean_identity_ordinal_is_malformed_not_integer_zero(self):
        inv = inventory()
        inv["files"][0]["tests"][0]["identity"]["ordinal"] = False
        entry = {"path": "fruit.yaml", "sha256": "source-digest",
                 "ordinal": 0, "stage_ordinal": 0, "producers": {
                     "native": {"load_instance": "native:fruit:load-0",
                                "profile_identity": {"logical_profile": "fruit",
                                                     "sha256": "fruit-profile"}}}}
        result = paired_report(inv, [observation("native", 0, [41])], [],
                               {"entries": [entry]})
        self.assertEqual(result["rows"][0]["native"][0]["observation_status"],
                         "load_declaration_malformed")
        self.assertEqual(result["run_status"], "incomplete")

    def test_native_marker_integrity_and_process_logging_outcome_gate_assertions(self):
        # Producer-shaped records model mutations in the native runner stream;
        # adaptation must carry the exact outcome/status into the final pair.
        for marker_status, outcome, expected_status in (
                ("valid", 0, "complete"), ("invalid", None, "logging_marker_invalid"),
                ("duplicate", 0, "logging_marker_duplicate")):
            with self.subTest(marker_status=marker_status):
                replay = {"fixture": "fruit.yaml", "fixture_sha256": "source-digest",
                    "ordinal": 0, "callback_observation": "registered", "native_output": "raw transcript",
                    "native_returncode": 0, "transaction_association": observation("native", 0, [41])["transaction_association"], "stage_observations": [{"stage": 1,
                    "logging_completed": True, "startup_observations": [["ENGINE_STATE", "On"]], "logging_outcome": outcome,
                    "logging_marker_status": marker_status, "stage_boundary": True,
                    "stored_channel_observed": True, "observed_log_ids": [41]}]}
                record = native_observations(replay)[0]
                result = paired_report(inventory(), [record], [])
                observed = result["rows"][0]["native"][0]
                self.assertEqual(observed["observation_status"], expected_status)
                self.assertEqual(observed["raw"]["logging_outcome"], outcome)
                self.assertEqual(observed["assertions"] != [], marker_status == "valid")

    def test_actual_producer_adapters_keep_channel_completion_and_raw_transcript(self):
        native = native_observations({"fixture": "fruit.yaml", "fixture_sha256": "source-digest",
            "ordinal": 0, "callback_observation": "registered", "native_output": "raw",
            "native_returncode": 0, "transaction_association": observation("native", 0, [41])["transaction_association"], "stage_observations": [{"stage": 1,
                "logging_completed": True, "startup_observations": [["ENGINE_STATE", "On"]], "stage_boundary": True,
                "stored_channel_observed": True, "observed_log_ids": [41, 41],
                "native_result": "0"}]})
        rust = rust_observations({"path": "fruit.yaml", "sha256": "source-digest", "ordinal": 0},
            {"raw_output": "rust raw", "transaction_association": observation("rust", 0, [41])["transaction_association"], "stage_records": [{"logging_completed": True,
             "stage_boundary": True, "stored_channel_observed": True,
             "actual_ordered_ids": []}]})
        result = paired_report(inventory(), native, rust)
        self.assertEqual(result["rows"][0]["native"][0]["actual_ordered_ids"], [41, 41])
        # The supplied load receipt is not itself observed startup evidence;
        # without producer-side facts the report must withhold comparison.
        self.assertIsNone(result["rows"][0]["rust"][0]["actual_ordered_ids"])
        self.assertEqual(result["rows"][0]["native"][0]["raw"]["callback_observation"], "registered")
        self.assertEqual(result["rows"][0]["rust"][0]["raw"]["raw_output"], "rust raw")

    def test_two_stage_actual_ids_pair_by_digest_ordinal_stage_and_producer(self):
        result = paired_report(inventory(),
            [observation("native", 0, [41, 41]), observation("native", 1, [42])],
            [observation("rust", 0, [41]), observation("rust", 1, [42, 42])])
        self.assertEqual(len(result["rows"]), 2)
        self.assertEqual(result["rows"][0]["native"][0]["actual_ordered_ids"], [41, 41])
        self.assertEqual(result["rows"][0]["rust"][0]["raw"]["producer"], "rust")
        self.assertEqual([p["disposition"] for p in result["rows"][0]["native"][0]["assertions"]], ["passed", "passed"])

    def test_swap_second_stage_changes_actual_and_both_assertions_fail(self):
        result = paired_report(inventory(),
            [observation("native", 0, [41]), observation("native", 1, [42])],
            [observation("rust", 0, [41]), observation("rust", 1, [41])])
        second = result["rows"][1]["rust"][0]
        self.assertEqual(second["actual_ordered_ids"], [41])
        self.assertEqual([p["disposition"] for p in second["assertions"]], ["failed", "failed"])

    def test_empty_completed_is_not_missing_or_callback_empty(self):
        empty = observation("native", 0, [])
        result = paired_report(inventory(), [empty], [])
        native = result["rows"][0]["native"][0]
        self.assertEqual(native["observation_status"], "complete")
        self.assertEqual([x["disposition"] for x in native["assertions"]], ["failed", "passed"])
        self.assertEqual(result["rows"][0]["rust"], [])
        incomplete = observation("rust", 0, [])
        incomplete["logging_completed"] = False
        absent = paired_report(inventory(), [], [incomplete])["rows"][0]["rust"][0]
        self.assertIsNone(absent["actual_ordered_ids"])
        self.assertEqual(absent["assertions"], [])

    def test_same_expected_predicates_do_not_collapse_different_actual_orders(self):
        inv = inventory()
        inv["files"][0]["tests"][0]["stages"][0]["expectation"] = {"log": {"expect_ids": [41]}}
        result = paired_report(inv, [observation("native", 0, [41, 42])],
                               [observation("rust", 0, [42, 41])])
        row = result["rows"][0]
        self.assertNotEqual(row["native"][0]["actual_ordered_ids"], row["rust"][0]["actual_ordered_ids"])
        self.assertEqual(row["native"][0]["assertions"], row["rust"][0]["assertions"])
        self.assertEqual(row["native"][0]["assertions"][0]["disposition"], "passed")

    def test_valid_wrong_digest_and_ordinal_observations_remain_unmatched(self):
        wrong_digest = observation("native", 0, [41])
        wrong_digest["sha256"] = "other-source-digest"
        wrong_ordinal = observation("rust", 1, [42])
        wrong_ordinal["ordinal"] = 9
        result = paired_report(inventory(), [wrong_digest], [wrong_ordinal])
        self.assertEqual(result["rows"][0]["native"], [])
        self.assertEqual(result["rows"][1]["rust"], [])
        self.assertEqual(result["unmatched"]["native"][0]["raw"], wrong_digest)
        self.assertEqual(result["unmatched"]["native"][0]["key"][1], "other-source-digest")
        self.assertEqual(result["unmatched"]["rust"][0]["key"][2], 9)

    def test_missing_unsupported_and_comparison_are_not_assertion_results(self):
        inv = inventory()
        missing = observation("native", 0, [41])
        missing["status"] = "missing"
        unsupported = observation("rust", 0, [41])
        unsupported["status"] = "unsupported"
        result = paired_report(inv, [missing], [unsupported])
        row = result["rows"][0]
        self.assertEqual(row["native"][0]["observation_status"], "missing")
        self.assertEqual(row["rust"][0]["observation_status"], "unsupported")
        self.assertEqual(row["actual_ids_comparison"], "unavailable")
        self.assertEqual(row["native"][0]["assertions"], [])

    def test_actual_comparison_requires_unique_complete_records(self):
        native = observation("native", 0, [41, 42])
        rust = observation("rust", 0, [42, 41])
        row = paired_report(inventory(), [native], [rust])["rows"][0]
        self.assertEqual(row["actual_ids_comparison"], "different")
        row = paired_report(inventory(), [native, native], [rust])["rows"][0]
        self.assertEqual(row["actual_ids_comparison"], "unavailable")

    def test_overlapping_ordinals_are_bound_to_distinct_source_files_and_reordered_rows(self):
        inv = inventory()
        first = inv["files"][0]
        second = {**first, "path": "pear.yaml", "sha256": "pear-digest"}
        second_test = {**first["tests"][0], "identity": {"path": "pear.yaml", "sha256": "pear-digest", "ordinal": 0}}
        second["tests"] = [second_test]
        inv["files"].append(second)
        pear = observation("rust", 0, [99])
        pear.update(path="pear.yaml", sha256="pear-digest")
        apple = observation("rust", 0, [41])
        result = paired_report(inv, [], [pear, apple])
        self.assertEqual(result["rows"][0]["rust"][0]["actual_ordered_ids"], [41])
        self.assertEqual(result["rows"][2]["rust"][0]["actual_ordered_ids"], [99])

    def test_failures_preserve_actuals_even_when_assertion_outcomes_match(self):
        inv = inventory()
        stage = inv["files"][0]["tests"][0]["stages"][0]
        stage["expectation"] = {"log": {"expect_ids": [41, 42]}}
        left, right = observation("native", 0, [99]), observation("rust", 0, [99])
        row = paired_report(inv, [left], [right])["rows"][0]
        self.assertEqual(row["actual_ids_comparison"], "equal")
        self.assertEqual([p["disposition"] for p in row["native"][0]["assertions"]], ["failed", "failed"])
        right["actual_ordered_ids"] = [98]
        row = paired_report(inv, [left], [right])["rows"][0]
        self.assertEqual(row["actual_ids_comparison"], "different")
        self.assertEqual([p["disposition"] for p in row["native"][0]["assertions"]], ["failed", "failed"])

    def test_two_producers_report_independent_wrong_expectation_and_behavior(self):
        inv = inventory()
        inv["files"][0]["tests"][0]["stages"] = [inv["files"][0]["tests"][0]["stages"][0]]
        inv["files"][0]["tests"][0]["stages"][0]["expectation"] = {"log": {"expect_ids": [77]}}
        native, rust = observation("native", 0, [41]), observation("rust", 0, [42])
        result = paired_report(inv, [native], [rust])
        row = result["rows"][0]
        self.assertEqual(row["native_vs_expected"], "fail")
        self.assertEqual(row["rust_vs_expected"], "fail")
        self.assertEqual(row["observed_behavior_agreement"], "different")
        self.assertEqual(result["run_status"], "fail")
        self.assertEqual(row["native"][0]["source_record_index"], 0)
        self.assertEqual(row["rust"][0]["source_record_index"], 0)
        self.assertEqual(row["native"][0]["raw"], native)
        self.assertEqual(row["rust"][0]["raw"], rust)

    def test_sparse_inventory_missing_producer_and_missing_expectation_are_incomplete(self):
        inv = inventory()
        stages = inv["files"][0]["tests"][0]["stages"]
        stages[0]["expectation"] = {}
        result = paired_report(inv, [observation("native", 0, [41])], [])
        self.assertEqual(result["rows"][0]["native_vs_expected"], "unavailable")
        self.assertEqual(result["rows"][0]["rust_vs_expected"], "unavailable")
        self.assertEqual(result["run_status"], "incomplete")
        self.assertEqual(result["rows"][1]["native"], [])

    def test_mixed_supported_and_unrecognized_expectations_are_not_full_pass(self):
        inv = inventory()
        stages = inv["files"][0]["tests"][0]["stages"]
        stages[:] = [stages[0]]
        stages[0]["expectation"] = {"log": {"expect_id": 41}, "headers": {"x": "y"}}
        result = paired_report(inv, [observation("native", 0, [41])], [])
        row = result["rows"][0]
        self.assertEqual(row["native_vs_expected"], "partial_pass")
        self.assertEqual(next(a for a in row["native"][0]["assertions"] if a["predicate"] == "headers")["disposition"], "not_evaluated")
        self.assertEqual(result["run_status"], "incomplete")

    def test_unknown_log_predicate_and_empty_expectation_are_explicit(self):
        inv = inventory()
        stages = inv["files"][0]["tests"][0]["stages"]
        stages[:] = [stages[0]]
        stages[0]["expectation"] = {"log": {"expect_id": 41, "message": "fruit"}}
        row = paired_report(inv, [observation("native", 0, [41])], [])['rows'][0]
        self.assertEqual(row["native_vs_expected"], "partial_pass")
        self.assertEqual(next(a for a in row["native"][0]["assertions"] if a["predicate"] == "message")["reason"], "unsupported_log_predicate")
        stages[0]["expectation"] = {}
        row = paired_report(inv, [observation("native", 0, [41])], [])['rows'][0]
        self.assertEqual(row["native_vs_expected"], "unavailable")

    def test_unaccounted_extra_source_entries_prevent_pass_and_remain_traceable(self):
        inv = inventory()
        inv["files"][0]["tests"][0]["stages"] = [inv["files"][0]["tests"][0]["stages"][0]]
        # The inventory pair itself is wholly successful; extra records must
        # still make the overall run incomplete rather than disappear.
        inv["files"][0]["tests"][0]["stages"][0]["expectation"] = {"log": {"expect_id": 41}}
        for extra, category in (({"raw": "malformed-native"}, "malformed"),
                                ({**observation("native", 8, [41])}, "unmatched")):
            with self.subTest(category=category):
                result = paired_report(inv, [observation("native", 0, [41]), extra],
                                       [observation("rust", 0, [41])])
                self.assertEqual(result["rows"][0]["native_vs_expected"], "pass")
                self.assertEqual(result["rows"][0]["rust_vs_expected"], "pass")
                self.assertEqual(result["rows"][0]["observed_behavior_agreement"], "equal")
                self.assertEqual(result["run_status"], "incomplete")
                accounted = result[category]["native"][0]
                self.assertEqual(accounted["index"], 1)
                self.assertEqual(accounted["raw"], extra)

if __name__ == "__main__":
    unittest.main()
