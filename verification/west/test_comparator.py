import unittest

from comparator import compare


def side(transactions=None, accepted=True, rejection_reasons=None):
    load = {"accepted": accepted}
    if rejection_reasons is not None:
        load["rejection_reasons"] = rejection_reasons
    return {"load": load, "transactions": transactions or []}


def pair(a, b):
    return {"schema_version": 1, "case_id": "synthetic-1", "reference": a, "candidate": b}


class ComparatorTests(unittest.TestCase):
    def test_same_records_compatible_and_raw_preserved(self):
        txn = [{"transaction_id": "t1", "observations": {"effects": ["log", "deny"], "status": 403}}]
        p = pair(side(txn), side(txn))
        report = compare(p)
        self.assertEqual(report["status"], "compatible")
        self.assertEqual(report["raw"], p)

    def test_rejection_reasons_compared(self):
        report = compare(pair(side(accepted=False, rejection_reasons=[{"category": "syntax"}]), side(accepted=False, rejection_reasons=[{"category": "directive"}])))
        self.assertEqual(report["status"], "different")
        self.assertTrue(any(d["path"].startswith("/load/rejection_reasons") for d in report["differences"]))

    def test_empty_rejection_reasons_are_inconclusive(self):
        report = compare(pair(
            side(accepted=False, rejection_reasons=[]),
            side(accepted=False, rejection_reasons=[]),
        ))
        self.assertEqual(report["status"], "inconclusive")
        self.assertIn("non-empty", report["reason"])

    def test_malformed_rejection_reason_is_inconclusive(self):
        for malformed in ([{}], [{"category": "  "}], ["syntax"]):
            with self.subTest(malformed=malformed):
                report = compare(pair(
                    side(accepted=False, rejection_reasons=malformed),
                    side(accepted=False, rejection_reasons=[{"category": "syntax"}]),
                ))
                self.assertEqual(report["status"], "inconclusive")

    def test_effect_order_is_significant(self):
        a = [{"transaction_id": "t1", "observations": {"effects": ["set", "log"]}}]
        b = [{"transaction_id": "t1", "observations": {"effects": ["log", "set"]}}]
        self.assertEqual(compare(pair(side(a), side(b)))["status"], "different")

    def test_missing_observations_are_inconclusive(self):
        self.assertEqual(compare({"schema_version": 1})["status"], "inconclusive")
        empty = [{"transaction_id": "t1", "observations": {}}]
        self.assertEqual(compare(pair(side(empty), side(empty)))["status"], "inconclusive")


if __name__ == "__main__":
    unittest.main()
