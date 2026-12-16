"""Narrow synthetic KAT for the converter-to-inventory admission boundary."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "crs_offline"))
from inventory_report import report
from producer_conversion import _identity


class CrossAdapterAdmissionKat(unittest.TestCase):
    def test_converted_side_row_is_orphan_without_inventory_receipt_contract(self):
        # All values are inert, hand-authored synthetic fruit data.
        source = {"path": "fruit.json", "sha256": "a" * 64, "ordinal": 0}
        converted_identity = _identity(source, 0, "native")
        self.assertEqual(converted_identity["stage_ordinal"], 0)
        native = [{"path": "fruit.json", "source_file_sha256": "a" * 64,
                   "ordinal": 0, "stage_ordinal": 0, "producer": "native",
                   "observation": {"stages": []}, "actual": {"stages": []}}]
        inv = {"files": [{"tests": [{"identity": {"path": "fruit.json",
                "sha256": "a" * 64, "ordinal": 0}}]}]}
        out = report(inv, native, [], {"pairs": {}})
        self.assertEqual(out["native_orphans"][0]["key"],
                         (None, None, 0))
        self.assertEqual(len(out["receipt_admissions"]), 1)
        self.assertFalse(out["receipt_admissions"][0]["paired"])
        self.assertEqual(out["paired_comparisons"][0]["disposition"],
                         "positional_ambiguity_or_missing")


if __name__ == "__main__":
    unittest.main()
