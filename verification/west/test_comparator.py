import unittest

from comparator import REQUIRED_OBSERVATIONS, compare


def side(transactions=None, accepted=True, rejection_reasons=None):
    load = {"accepted": accepted}
    if rejection_reasons is not None:
        load["rejection_reasons"] = rejection_reasons
    normalized = []
    for txn in transactions or []:
        txn = dict(txn)
        txn.setdefault("coverage", list(REQUIRED_OBSERVATIONS))
        observations = dict(txn.get("observations", {}))
        for key in REQUIRED_OBSERVATIONS:
            observations.setdefault(key, [])
        txn["observations"] = observations
        normalized.append(txn)
    return {"load": load, "transactions": normalized}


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
        p = pair(side(), side())
        p["reference"]["transactions"] = empty
        p["candidate"]["transactions"] = empty
        self.assertEqual(compare(p)["status"], "inconclusive")

    def test_partial_nonempty_observations_are_inconclusive(self):
        txn = [{"transaction_id": "t1", "observations": {"status": 403}}]
        p = pair(side(), side())
        p["reference"]["transactions"] = txn
        p["candidate"]["transactions"] = txn
        report = compare(p)
        self.assertEqual(report["status"], "inconclusive")
        self.assertIn("§5.4", report["reason"])

    def test_incomplete_coverage_is_inconclusive(self):
        txn = [{"transaction_id": "t1", "coverage": ["lifecycle"], "observations": {"lifecycle": []}}]
        p = pair(side(), side())
        p["reference"]["transactions"] = txn
        p["candidate"]["transactions"] = txn
        self.assertEqual(compare(p)["status"], "inconclusive")

    def test_boolean_schema_version_is_malformed(self):
        p = pair(side(), side())
        p["schema_version"] = True
        self.assertEqual(compare(p)["status"], "inconclusive")

    def test_transaction_ids_must_be_nonempty_and_unique(self):
        for ids in ([""], ["t1", "t1"]):
            txns = [{"transaction_id": value} for value in ids]
            self.assertEqual(compare(pair(side(txns), side(txns)))["status"], "inconclusive")


if __name__ == "__main__":
    unittest.main()
