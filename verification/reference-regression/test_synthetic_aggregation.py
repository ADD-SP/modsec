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
        n, r = self.position("n", "apple", source_index=1), self.position("r", "apple", source_index=1)
        n = SyntheticPosition(n.path, n.digest, n.ordinal, n.stage, n.transaction, 1,
                              n.fields, stages=((n.stage, "tx-1", (("status", "apple"),)),))
        r = SyntheticPosition(r.path, r.digest, r.ordinal, r.stage, r.transaction, 1,
                              r.fields, stages=((r.stage, "tx-1", (("status", "apple"),)),))
        self.assertEqual(compare_position(self.receipt, self.declaration(n, r), n, r,
                                          ["status"])["actual_fields"][0]["disposition"], "equal")
        wrong = self.declaration(n, r)
        wrong["bindings"]["native"]["source_index"] = 0
        with self.assertRaisesRegex(ValueError, "binding_mismatch"):
            compare_position(self.receipt, wrong, n, r, ["status"])
        repeated = SyntheticPosition(n.path, n.digest, n.ordinal, n.stage, n.transaction, 2,
                                     n.fields, stages=n.stages + ((n.stage, n.transaction, n.fields),))
        self.assertEqual(compare_position(self.receipt, self.declaration(repeated, r), repeated, r,
                                          ["status"])["actual_fields"][0]["disposition"], "equal")
        mutable = ["apple"]
        captured = SyntheticPosition("fruit/apple", "a" * 64, 0, "request_headers", "tx-1", 0,
                                     (("status", mutable),))
        mutable.append("banana")
        self.assertEqual(captured.fields[0][1], ("apple",))
        changed = compare_position(self.receipt, self.declaration(captured), captured,
                                   self.position("r", "apple"), ["status"])
        self.assertEqual(changed["actual_fields"][0]["disposition"], "invalid_or_missing")

    def test_missing_binding_and_stage_are_rejected(self):
        n, r = self.position("n", "apple"), self.position("r", "apple")
        d = self.declaration(n, r)
        del d["bindings"]["rust"]
        with self.assertRaisesRegex(ValueError, "binding_mismatch"):
            compare_position(self.receipt, d, n, r, ["status"])
        absent = SyntheticPosition(n.path, n.digest, n.ordinal, n.stage, n.transaction, 1,
                                   n.fields)
        with self.assertRaisesRegex(ValueError, "source_index_missing"):
            compare_position(self.receipt, self.declaration(absent, r), absent, r, ["status"])


if __name__ == "__main__":
    unittest.main()
