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
        self.assertTrue(all(row["discovery_disposition"] == "discovered" for row in ledger))
        self.assertTrue(all(row["disposition"] == "compared" for row in ledger))
        self.assertTrue(all(row["expectation_availability"] == "assertable" for row in ledger))
        self.assertEqual(report["results"]["report"]["accounting"]["paired_cases"], 28)
        physical = {f"operators/{name}.json": (admission.ROOT / f"{name}.json").read_bytes()
                    for name in admission.NAMES}
        import base64
        self.assertEqual(report["results"]["source_bytes_base64"], {
            path: base64.b64encode(raw).decode("ascii") for path, raw in physical.items()})
        identities = {(row["identity"]["category"], row["identity"]["path"], row["identity"]["ordinal"])
                      for row in ledger}
        self.assertEqual(len(identities), 28)
        for side in ("native", "rust"):
            rows = report["results"][side]["rows"]
            self.assertEqual(len(rows), 28)
            observed = {(row["category"], row["source"], row["ordinal"]): row for row in rows}
            self.assertEqual(set(observed), identities)
            for item in ledger:
                key = (item["identity"]["category"], item["identity"]["path"], item["identity"]["ordinal"])
                self.assertEqual(observed[key]["source_sha256"], item["identity"]["sha256"])
                self.assertIn(observed[key]["assertion"], ("pass", "not_asserted"))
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

    def test_declared_missing_observation_is_not_a_pair(self):
        import paired_report
        discovery = {"files": [{"category": "operators", "path": "operators/x.json",
            "status": "discovered", "sha256": "a" * 64,
            "cases": [{"ordinal": 0, "status": "discovered", "identity": {
                "relative_path": "operators/x.json", "sha256": "a" * 64, "ordinal": 0},
                "case": {"input": "x", "param": "x", "name": "x", "type": "op", "ret": 1}}]}]}
        native = {"side": "native", "producer": paired_report.PRODUCERS["native"],
                  "source_sha256": "a" * 64, "rows": []}
        rust = {"side": "rust", "producer": paired_report.PRODUCERS["rust"],
                "source_sha256": "a" * 64, "rows": []}
        result = paired_report.report(discovery, native, rust)
        row = result["accounting"]["declared_case_ledger"][0]
        self.assertEqual(row["discovery_disposition"], "discovered")
        self.assertEqual(row["disposition"], "missing_sibling")
        self.assertEqual(row["expectation_availability"], "assertable")
        self.assertEqual(result["accounting"]["paired_cases"], 0)


if __name__ == "__main__":
    unittest.main()
