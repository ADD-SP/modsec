import unittest
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from inventory_report import report


class InventoryReportTests(unittest.TestCase):
    def test_same_basename_is_distinguished_and_failures_preserved(self):
        inventory = {"files": [{"tests": [
            {"identity": {"path": "a/case.json", "sha256": "a" * 64, "ordinal": 0}},
            {"identity": {"path": "b/case.json", "sha256": "b" * 64, "ordinal": 0}},
        ]}]}
        native = [{"relative_path": p, "source_sha256": d, "ordinal": 0,
                   "assertion": "failed", "actual": {"status": 403}}
                  for p, d in (("a/case.json", "a" * 64), ("b/case.json", "b" * 64))]
        rust = [{"path": "a/case.json", "source_file_sha256": "a" * 64,
                 "ordinal": 0, "assertions": [{"disposition": "failed"}]}]
        out = report(inventory, native, rust, {"producer_versions": ["native", "rust"]})
        self.assertEqual([x["disposition"] for x in out["matches"]],
                         ["unique_pair", "missing_or_duplicate"])
        self.assertEqual(out["matches"][0]["native"][0]["actual"]["status"], 403)
        self.assertEqual(out["matches"][1]["native"][0]["assertion"], "failed")

    def test_orphan_and_duplicate_retained(self):
        inv = {"files": [{"tests": [{"identity": {"path": "x", "sha256": "c" * 64, "ordinal": 0}}]}]}
        row = {"relative_path": "x", "source_sha256": "c" * 64, "ordinal": 0}
        out = report(inv, [row, row], [{"path": "else", "source_file_sha256": "d" * 64, "ordinal": 0}], {})
        self.assertEqual(out["matches"][0]["native_count"], 2)
        self.assertEqual(out["native_orphans"], [])
        self.assertEqual(len(out["rust_orphans"]), 1)

    def test_repeated_manifest_identity_is_not_collapsed_or_positionally_paired(self):
        identity = {"path": "a/same.json", "sha256": "e" * 64, "ordinal": 0}
        inv = {"files": [{"tests": [{"identity": identity}, {"identity": identity}]}]}
        native = [{"relative_path": identity["path"], "source_sha256": identity["sha256"],
                   "ordinal": 0, "assertion": "failed", "actual": {"status": 401}}]
        rust = [{"path": identity["path"], "source_file_sha256": identity["sha256"],
                 "ordinal": 0, "assertions": [{"disposition": "failed"}],
                 "actual": {"stages": [{"status": 402}]}}]
        out = report(inv, native, rust, {})
        self.assertEqual(len(out["inventory_entries"]), 1)  # original file entry retained
        self.assertEqual(len(out["matches"]), 2)  # duplicate test declarations remain visible
        self.assertEqual([row["manifest_count"] for row in out["matches"]], [2, 2])
        self.assertTrue(all(row["disposition"] == "missing_or_duplicate" for row in out["matches"]))
        self.assertEqual(out["matches"][0]["native"][0]["actual"]["status"], 401)
        self.assertEqual(out["matches"][0]["rust"][0]["actual"]["stages"][0]["status"], 402)


if __name__ == "__main__":
    unittest.main()
