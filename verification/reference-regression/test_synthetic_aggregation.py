import unittest

from receipt_admission import Admission, PositionReceipt, SourceIdentity
from synthetic_aggregation import SyntheticPosition, compare_position, summarize


class SyntheticAggregationTests(unittest.TestCase):
    def setUp(self):
        self.identity = SourceIdentity("fruit/apple", "a" * 64, 0)
        self.receipt = Admission(PositionReceipt(0, 0, 0, self.identity, "declared", ()),
                                 (0,), (0,), True, "admitted_identity_only", True)

    def position(self, side, status, **kw):
        return SyntheticPosition("fruit/apple", "a" * 64, 0, kw.pop("stage", "request_headers"),
                                 kw.pop("transaction", "tx-1"), kw.pop("source_index", 0),
                                 (("status", status),), **kw)

    def declaration(self, n=None, r=None):
        n = n or self.position("n", "apple")
        r = r or self.position("r", "apple")
        return {"suite": "synthetic-fruit", "revision": "hand-authored", "root": "synthetic",
                "relative_path": "fruit/apple", "source_sha256": "a" * 64,
                "ordinal": 0, "base": "synthetic", "bindings": {
                    "native": {"ordinal": n.ordinal, "stage": n.stage,
                               "transaction": n.transaction, "source_index": n.source_index},
                    "rust": {"ordinal": r.ordinal, "stage": r.stage,
                             "transaction": r.transaction, "source_index": r.source_index}}}

    def test_equal_different_and_unavailable_totals_measure_fields(self):
        n, r = self.position("n", "apple"), self.position("r", "apple")
        equal = compare_position(self.receipt, self.declaration(n, r), n, r, ["status"])
        n, r = self.position("n", "apple"), self.position("r", "banana")
        different = compare_position(self.receipt, self.declaration(n, r), n, r, ["status"])
        n, r = self.position("n", "apple", reliable=False), self.position("r", "apple")
        unavailable = compare_position(self.receipt, self.declaration(n, r), n, r, ["status"])
        summary = summarize([equal, different, unavailable])
        self.assertEqual([x["actual_fields"][0]["disposition"] for x in
                          (equal, different, unavailable)], ["equal", "different", "not_comparable"])
        self.assertEqual(summary["actual_comparison_count"], 2)
        self.assertEqual(summary["measured_actual_field_count"], 2)
        self.assertFalse(equal["official_compatibility_claim"])

    def test_distinct_declared_occurrences_flow_through_projection_and_summary(self):
        # source_index is an explicit occurrence identity, not list order. The
        # declared target is still selected by its unique stage/transaction.
        n = SyntheticPosition("fruit/apple", "a" * 64, 0, "request_headers", "tx-1", 0,
            (("status", "apple"),), stages=(("request_body", "tx-1", (("status", "ignored"),)),))
        r = SyntheticPosition("fruit/apple", "a" * 64, 0, "request_headers", "tx-1", 1,
            (("status", "apple"),), stages=(("response_headers", "tx-1", (("status", "ignored"),)),))
        result = compare_position(self.receipt, self.declaration(n, r), n, r, ["status"])
        self.assertEqual(result["actual_fields"][0]["disposition"], "equal")
        self.assertEqual(result["mapping"]["identity"]["stage"], "request_headers")
        self.assertEqual(summarize([result])["actual_comparison_count"], 1)
        changed = self.position("r", "banana", source_index=1)
        diff = compare_position(self.receipt, self.declaration(n, changed), n, changed, ["status"])
        self.assertEqual(diff["actual_fields"][0]["disposition"], "different")

    def test_source_index_is_not_guessed_and_assertion_is_not_measurement(self):
        n, r = self.position("n", "apple"), self.position("r", "apple", source_index=1)
        d = self.declaration(n, r)
        d["bindings"]["rust"]["source_index"] = 0
        with self.assertRaisesRegex(ValueError, "binding_mismatch"):
            compare_position(self.receipt, d, n, r, ["status"])
        result = compare_position(self.receipt, self.declaration(n, r), n, r, ["status"])
        self.assertIsNone(result["native"]["assertion"])
        self.assertEqual(result["actual_fields"][0]["native"], "apple")

    def test_identity_and_binding_fail_closed(self):
        with self.assertRaisesRegex(ValueError, "identity_mismatch"):
            n = self.position("n", "apple")
            compare_position(self.receipt, self.declaration(n), n,
                SyntheticPosition("fruit/apple", "b" * 64, 0, "request_headers", "tx-1", 0,
                                  (("status", "apple"),)), ["status"])
        with self.assertRaisesRegex(ValueError, "stage_binding"):
            n, r = self.position("n", "apple"), self.position("r", "apple", stage="request_body")
            compare_position(self.receipt, self.declaration(n, r), n, r, ["status"])

    def test_binding_source_index_mutation_stages_and_repeated_ordinal(self):
        n, r = self.position("n", "apple"), self.position("r", "apple")
        self.assertEqual(compare_position(self.receipt, self.declaration(n, r), n, r,
                                          ["status"])["actual_fields"][0]["disposition"], "equal")
        wrong = self.declaration(n, r)
        wrong["bindings"]["native"]["source_index"] = 1
        with self.assertRaisesRegex(ValueError, "binding_mismatch"):
            compare_position(self.receipt, wrong, n, r, ["status"])
        repeated = SyntheticPosition(n.path, n.digest, n.ordinal, n.stage, n.transaction, 0,
                                     n.fields, stages=(("request_body", n.transaction, n.fields),))
        self.assertEqual(compare_position(self.receipt, self.declaration(repeated, r), repeated, r,
                                          ["status"])["actual_fields"][0]["disposition"], "equal")
        mutable = ["apple"]
        captured = SyntheticPosition("fruit/apple", "a" * 64, 0, "request_headers", "tx-1", 0,
                                     (("status", mutable),))
        mutable.append("banana")
        self.assertEqual(captured.fields[0][1], ("__synthetic_array__", ("apple",)))
        changed = compare_position(self.receipt, self.declaration(captured), captured,
                                   self.position("r", "apple"), ["status"])
        self.assertEqual(changed["actual_fields"][0]["disposition"], "invalid_or_missing")

    def test_duplicate_missing_stage_and_repeated_ordinal_controls(self):
        n, r = self.position("n", "apple"), self.position("r", "apple")
        duplicate = SyntheticPosition(n.path, n.digest, n.ordinal, n.stage, n.transaction, 0,
                                      n.fields, stages=((n.stage, n.transaction, n.fields),))
        with self.assertRaisesRegex(ValueError, "duplicate_stage"):
            compare_position(self.receipt, self.declaration(duplicate, r), duplicate, r, ["status"])
        missing = SyntheticPosition(n.path, n.digest, n.ordinal, "response_body", n.transaction, 1,
                                    n.fields, stages=(("request_body", n.transaction, n.fields),))
        with self.assertRaisesRegex(ValueError, "stage_binding"):
            compare_position(self.receipt, self.declaration(missing, r), missing, r, ["status"])
        wrong_ordinal = SyntheticPosition(n.path, n.digest, 1, n.stage, n.transaction, 0, n.fields)
        with self.assertRaisesRegex(ValueError, "identity_mismatch"):
            compare_position(self.receipt, self.declaration(n, r), wrong_ordinal, r, ["status"])

    def test_snapshot_container_kinds_and_false_vs_missing(self):
        captured = SyntheticPosition("fruit/apple", "a" * 64, 0, "request_headers", "tx-1", 0,
                                     (("empty_array", []), ("empty_object", {}),
                                      ("pairs", [["a", "b"]])))
        self.assertEqual(captured.fields[0][1], ("__synthetic_array__", ()))
        self.assertEqual(captured.fields[1][1], ("__synthetic_object__", ()))
        n = SyntheticPosition("fruit/apple", "a" * 64, 0, "request_headers", "tx-1", 0,
                              (("status", "apple"), ("intervention", False)))
        r = SyntheticPosition("fruit/apple", "a" * 64, 0, "request_headers", "tx-1", 0,
                              (("status", "apple"), ("intervention", False)))
        result = compare_position(self.receipt, self.declaration(n, r), n, r, ["intervention"])
        self.assertEqual(result["actual_fields"][0]["disposition"], "equal")
        absent = self.position("n", "apple")
        result = compare_position(self.receipt, self.declaration(absent, r), absent, r, ["intervention"])
        self.assertNotEqual(result["actual_fields"][0]["disposition"], "equal")

    def test_missing_binding_and_stage_are_rejected(self):
        n, r = self.position("n", "apple"), self.position("r", "apple")
        d = self.declaration(n, r)
        del d["bindings"]["rust"]
        with self.assertRaisesRegex(ValueError, "binding_mismatch"):
            compare_position(self.receipt, d, n, r, ["status"])
        invalid_index = SyntheticPosition(n.path, n.digest, n.ordinal, n.stage, n.transaction, -1,
                                           n.fields)
        with self.assertRaisesRegex(ValueError, "invalid_source_index"):
            compare_position(self.receipt, self.declaration(invalid_index, r), invalid_index, r, ["status"])
        absent_stage = SyntheticPosition(n.path, n.digest, n.ordinal, "response_body", n.transaction, 1,
                                         n.fields, stages=(("request_body", n.transaction, n.fields),))
        with self.assertRaisesRegex(ValueError, "stage_binding_mismatch"):
            compare_position(self.receipt, self.declaration(absent_stage, r), absent_stage, r, ["status"])


if __name__ == "__main__":
    unittest.main()
