import unittest

from join_ledger import join_inventory


def fixture_inventory():
    ident = {"path": "a.yaml", "ordinal": 0, "sha256": "abc"}
    stage = {"identity": {**ident, "stage_ordinal": 0}, "ordinal": 0,
             "expectation": {"status": 403}}
    return {"files": [{"path": "a.yaml", "sha256": "abc", "status": "parsed",
                       "tests": [{"identity": ident, "ordinal": 0, "stages": [stage]}]}]}


def report():
    ident = {"path": "a.yaml", "ordinal": 0, "sha256": "abc"}
    sid = {**ident, "stage_ordinal": 0}
    return {"identity": ident, "stage_output_raw_base64": "UkFX", "returncode": 0,
            "stage_output_assessment": {"complete": True},
            "invocation_ledger": [{"identity": sid, "phase": "HEADERS", "status": "outcome"}],
            "prepared_stages": [{"identity": sid, "assertion_status": "not_evaluated"}]}


class JoinLedgerTests(unittest.TestCase):
    def test_empty_and_missing_keep_inventory_and_unevaluated(self):
        result = join_inventory(fixture_inventory(), [])
        row = result["test_rows"][0]
        self.assertEqual(row["transport_reliability"], "missing")
        self.assertEqual(row["stages"][0]["assertion_status"], "unevaluated")
        self.assertEqual(result["predicate_evaluation"], "not_performed")

    def test_exact_join_preserves_raw_and_separates_assessment(self):
        r = report()
        result = join_inventory(fixture_inventory(), [r])
        row = result["test_rows"][0]
        self.assertEqual(row["reports"][0]["stage_output_raw_base64"], "UkFX")
        self.assertEqual(row["completeness"], [True])
        self.assertEqual(row["stages"][0]["assertion_status"], "not_evaluated")

    def test_duplicate_inventory_and_reports_reordered_and_failure_preserved(self):
        inv = fixture_inventory()
        inv["files"][0]["tests"].append(inv["files"][0]["tests"][0])
        first, second = report(), report()
        second["timed_out"] = True
        second["stage_output_raw_base64"] = ""
        result = join_inventory(inv, [second, first])
        self.assertTrue(result["test_rows"][0]["duplicate_inventory_identity"])
        self.assertTrue(result["test_rows"][0]["duplicate_reports"])
        self.assertEqual(result["test_rows"][0]["transport_reliability"], "failure")

    def test_extra_and_malformed_reports_are_not_dropped(self):
        extra = report()
        extra["identity"]["path"] = "extra.yaml"
        result = join_inventory(fixture_inventory(), [extra, {}])
        self.assertEqual(len(result["extra_reports"]), 1)
        self.assertEqual(result["malformed_report_indexes"][0]["index"], 1)
        self.assertEqual(result["malformed_report_indexes"][0]["report"], {})

    def test_non_object_reports_and_non_object_identities_are_preserved(self):
        malformed = [None, {"identity": None}, {"identity": "not-an-object"}]
        result = join_inventory(fixture_inventory(), malformed)
        self.assertEqual([row["index"] for row in result["malformed_report_indexes"]], [0, 1, 2])
        self.assertEqual([row["report"] for row in result["malformed_report_indexes"]], malformed)
        self.assertEqual(result["files"][0]["reports"], [])
        self.assertEqual(result["test_rows"][0]["report_count"], 0)

    def test_malformed_nested_rows_and_containers_do_not_abort_join(self):
        malformed_rows = report()
        malformed_rows["invocation_ledger"] = [None, "bad", {"identity": None}]
        malformed_rows["prepared_stages"] = [None, "bad", {"identity": None}]
        malformed_container = report()
        malformed_container["invocation_ledger"] = None
        malformed_container["prepared_stages"] = {"not": "a list"}
        result = join_inventory(fixture_inventory(), [malformed_rows, malformed_container])
        row = result["test_rows"][0]
        self.assertEqual(row["report_count"], 2)
        self.assertEqual(row["stages"][0]["assertion_status"], "unevaluated")
        self.assertEqual(row["reports"], [malformed_rows, malformed_container])


if __name__ == "__main__":
    unittest.main()
