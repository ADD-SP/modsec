"""Ordinary synthetic fruit-only pairing controls; no corpus or runner access."""
import unittest

from paired_report import paired_report


def inventory():
    ident = {"path": "fruit.yaml", "sha256": "source-digest", "ordinal": 0}
    return {"files": [{"path": ident["path"], "sha256": ident["sha256"], "tests": [{
        "identity": ident, "ordinal": 0, "stages": [
            {"ordinal": 0, "identity": {**ident, "stage_ordinal": 0},
             "expectation": {"log": {"expect_ids": [41], "no_expect_id": 42}}},
            {"ordinal": 1, "identity": {**ident, "stage_ordinal": 1},
             "expectation": {"log": {"expect_id": 42, "no_expect_ids": [41]}}},
        ]}]}]}


def observation(producer, stage, ids):
    return {"path": "fruit.yaml", "sha256": "source-digest", "ordinal": 0,
            "stage_ordinal": stage, "producer": producer,
            "logging_completed": True, "native_stage_boundary": True,
            "stored_channel_observed": True, "actual_ordered_ids": ids,
            "raw_ref": f"{producer}-record-{stage}"}


class PairedReportTests(unittest.TestCase):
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


if __name__ == "__main__":
    unittest.main()
