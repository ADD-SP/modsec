"""Offline discovery-only KAT for the fixed synthetic five-case batch."""
import hashlib
import unittest
from pathlib import Path

import fruit_batch_ledger as batch
import project_outcomes


class FruitDiscoveryTests(unittest.TestCase):
    def test_five_rows_bind_exact_bytes_digest_and_identity(self):
        result = batch.discover()
        self.addCleanup(result["_temporary_directory"].cleanup)
        discovery = result["discovery"]
        rows = [row for row in project_outcomes.project(discovery, []) if row.get("identity") is not None]
        self.assertEqual(len(rows), 5)
        self.assertEqual([binding["global_ordinal"] for binding in result["bindings"]], list(range(5)))
        self.assertEqual([r["identity"] for r in rows], [
            {"category": "operators", "path": "operators/fruit.json", "ordinal": 0},
            {"category": "operators", "path": "operators/fruit.json", "ordinal": 1},
            {"category": "transformations", "path": "transformations/fruit.json", "ordinal": 0},
            {"category": "transformations", "path": "transformations/fruit.json", "ordinal": 1},
            {"category": "transformations", "path": "transformations/fruit.json", "ordinal": 2},
        ])
        self.assertEqual([r["status"] for r in rows], ["missing"] * 5)
        self.assertEqual(discovery["counts"]["discovered_cases"], 5)
        self.assertEqual(len(result["bindings"]), 5)
        self.assertEqual(len({(b["identity"]["category"], b["identity"]["path"], b["identity"]["ordinal"])
                              for b in result["bindings"]}), 5)
        for name, source in result["sources"].items():
            self.assertEqual(hashlib.sha256(source["bytes"]).hexdigest(), source["sha256"])
            record = next(f for f in discovery["files"] if f.get("path") == name)
            self.assertEqual(record["sha256"], source["sha256"])
            source_path = Path(discovery["source_root"]) / name
            self.assertTrue(source_path.is_file())
            self.assertEqual(source_path.read_bytes(), source["bytes"])
            self.assertEqual(hashlib.sha256(source_path.read_bytes()).hexdigest(), record["identity"]["sha256"])

    def test_missing_observations_never_compare_or_equal(self):
        result = batch.discover()
        self.addCleanup(result["_temporary_directory"].cleanup)
        report = __import__("paired_report").report(result["discovery"], None, None)
        ledger = report["accounting"]["declared_case_ledger"]
        self.assertEqual(report["accounting"]["declared_cases"], 5)
        self.assertEqual(len(ledger), 5)
        self.assertTrue(all(item["pair_disposition"] == "unavailable" for item in ledger))
        self.assertTrue(all(item["actuals_equal"] is None for item in ledger))
        self.assertEqual(report["accounting"]["paired_cases"], 0)
        self.assertEqual(report["accounting"]["unavailable_cases"], 5)

    def test_changed_bytes_do_not_match_admitted_digest(self):
        result = batch.discover()
        self.addCleanup(result["_temporary_directory"].cleanup)
        source = next(iter(result["sources"].values()))
        changed = source["bytes"] + b" "
        self.assertFalse(batch.accepts_changed_source(source["bytes"], changed, source["sha256"]))


if __name__ == "__main__":
    unittest.main()
