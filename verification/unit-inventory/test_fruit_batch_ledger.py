"""Offline discovery-only KAT for the fixed synthetic five-case batch."""
import hashlib
import unittest

import fruit_batch_ledger as batch
import project_outcomes


class FruitDiscoveryTests(unittest.TestCase):
    def test_five_rows_bind_exact_bytes_digest_and_global_ordinal(self):
        result = batch.discover()
        discovery = result["discovery"]
        rows = [row for row in project_outcomes.project(discovery, []) if row.get("identity") is not None]
        self.assertEqual(len(rows), 5)
        self.assertEqual([r["identity"]["ordinal"] for r in rows], [0, 1, 2, 3, 4])
        self.assertEqual([r["identity"]["path"] for r in rows],
                         ["operators/fruit-mixed.json"] * 5)
        self.assertEqual([r["status"] for r in rows], ["missing"] * 5)
        self.assertEqual(discovery["counts"]["discovered_cases"], 5)
        self.assertEqual(len(result["bindings"]), 5)
        for name, source in result["sources"].items():
            self.assertEqual(hashlib.sha256(source["bytes"]).hexdigest(), source["sha256"])
            record = next(f for f in discovery["files"] if f.get("path") == name)
            self.assertEqual(record["sha256"], source["sha256"])

    def test_missing_observations_never_compare_or_equal(self):
        result = batch.discover()
        report = __import__("paired_report").report(result["discovery"], None, None)
        self.assertEqual(report["accounting"]["declared_cases"], 5)
        ledger = report["accounting"]["declared_case_ledger"]
        self.assertEqual(len(ledger), 5)
        self.assertTrue(all(item["pair_disposition"] == "unavailable" for item in ledger))
        self.assertTrue(all(item["actuals_equal"] is None for item in ledger))
        self.assertEqual(report["accounting"]["paired_cases"], 0)

    def test_changed_bytes_do_not_match_admitted_digest(self):
        source = next(iter(batch.discover()["sources"].values()))
        changed = source["bytes"] + b" "
        self.assertFalse(batch.accepts_changed_source(source["bytes"], changed, source["sha256"]))


if __name__ == "__main__":
    unittest.main()
