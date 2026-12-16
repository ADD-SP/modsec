import unittest

from receipt_admission import Admission, PositionReceipt, SourceIdentity
from synthetic_aggregation import SyntheticPosition, compare_position, summarize


class SyntheticAggregationTests(unittest.TestCase):
    def setUp(self):
        self.identity = SourceIdentity("fruit/apple", "a" * 64, 0)
        self.receipt = Admission(PositionReceipt(0, 0, 0, self.identity, "declared", ()),
                                 (0,), (0,), True, "admitted_identity_only", True)

    def position(self, side, status, **kw):
        return SyntheticPosition("fruit/apple", "a" * 64, 0, "request_headers", "tx-1", 0,
                                 (("status", status),), **kw)

    def test_equal_different_and_unavailable_totals_measure_fields(self):
        equal = compare_position(self.receipt, {}, self.position("n", "apple"),
                                 self.position("r", "apple"), ["status"])
        different = compare_position(self.receipt, {}, self.position("n", "apple"),
                                     self.position("r", "banana"), ["status"])
        unavailable = compare_position(self.receipt, {}, self.position("n", "apple", reliable=False),
                                       self.position("r", "apple"), ["status"])
        summary = summarize([equal, different, unavailable])
        self.assertEqual([x["actual_fields"][0]["disposition"] for x in
                          (equal, different, unavailable)], ["equal", "different", "not_comparable"])
        self.assertEqual(summary["actual_comparison_count"], 2)
        self.assertEqual(summary["measured_actual_field_count"], 2)
        self.assertFalse(equal["official_compatibility_claim"])

    def test_identity_and_binding_fail_closed(self):
        with self.assertRaisesRegex(ValueError, "identity_mismatch"):
            compare_position(self.receipt, {}, self.position("n", "apple"),
                SyntheticPosition("fruit/apple", "b" * 64, 0, "request_headers", "tx-1", 0,
                                  (("status", "apple"),)), ["status"])
        with self.assertRaisesRegex(ValueError, "stage_binding"):
            compare_position(self.receipt, {}, self.position("n", "apple"),
                SyntheticPosition("fruit/apple", "a" * 64, 0, "request_body", "tx-1", 0,
                                  (("status", "apple"),)), ["status"])


if __name__ == "__main__":
    unittest.main()
