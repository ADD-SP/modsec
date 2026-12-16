import unittest
from unittest.mock import patch
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import admit_string_units as admission


class AdmissionTests(unittest.TestCase):
    def test_official_complete_sources_reach_both_real_producers(self):
        report = admission.admit_and_measure()
        self.assertEqual(report["status"], "admitted", report.get("reason"))
        self.assertEqual(sum(row["count"] for row in report["files"].values()), 28)
        discovery = report["results"]["discovery"]
        self.assertEqual(discovery["source_revision"], report["release_archive_sha256"])
        self.assertEqual(discovery["source_root"], str(admission.ROOT.parent))
        self.assertEqual(discovery["source_revision"], admission.ARCHIVE_SHA256)
        ledger = report["results"]["report"]["accounting"]["declared_case_ledger"]
        self.assertEqual(len(ledger), 28)
        self.assertTrue(all(row["disposition"] and row["discovery_disposition"] for row in ledger))
        for side in ("native", "rust"):
            rows = report["results"][side]["rows"]
            self.assertEqual(len(rows), 28)
            self.assertEqual([row["ordinal"] for row in rows if row["source"].endswith("streq.json")], list(range(7)))
            self.assertTrue(all(row["source_sha256"] for row in rows))

    def test_identity_mismatch_fails_before_measurement(self):
        real_read_bytes = Path.read_bytes

        def substituted_read(path):
            if path == admission.ROOT / "beginsWith.json":
                return real_read_bytes(path) + b" "
            return real_read_bytes(path)

        with patch.object(admission, "measure") as measure:
            with patch.object(Path, "read_bytes", substituted_read):
                report = admission.admit_and_measure()
        self.assertEqual(report["status"], "not_admitted")
        self.assertIn("beginsWith", report["reason"])
        self.assertIsNone(report["results"])
        measure.assert_not_called()


if __name__ == "__main__":
    unittest.main()
