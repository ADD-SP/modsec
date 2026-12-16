"""Scoped KATs for the fixed original noMatch admission."""
import json
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import admit_no_match as admission


class NoMatchAdmissionTests(unittest.TestCase):
    def test_original_file_reaches_both_producers_with_all_ordinals(self):
        report = admission.admit_and_measure()
        self.assertEqual(report["status"], "admitted", report.get("reason"))
        self.assertEqual(report["files"]["operators/noMatch.json"],
                         {"sha256": admission.SOURCE_SHA256, "count": 3})
        result = report["results"]
        ledger = result["report"]["accounting"]["declared_case_ledger"]
        self.assertEqual(len(ledger), 3)
        self.assertEqual([row["identity"]["ordinal"] for row in ledger], [0, 1, 2])
        self.assertTrue(all(row["disposition"] == "compared" for row in ledger))
        self.assertTrue(all(row["expectation_availability"] == "assertable" for row in ledger))
        for side in ("native", "rust"):
            rows = result[side]["rows"]
            self.assertEqual([row["ordinal"] for row in rows], [0, 1, 2])
            self.assertTrue(all(row["source_sha256"] == admission.SOURCE_SHA256 for row in rows))
        self.assertEqual(result["report"]["accounting"]["paired_cases"], 3)
        self.assertEqual(result["source_bytes_base64"]["operators/noMatch.json"],
                         __import__("base64").b64encode((admission.ROOT / "noMatch.json").read_bytes()).decode())

    def test_preflight_positive_and_rejects_unsafe_shapes(self):
        good = [{"input": "A 9", "param": "", "name": "noMatch", "type": "op", "ret": 0}] * 3
        self.assertEqual(len(admission._preflight(json.dumps(good).encode())), 3)
        mutations = [
            json.dumps(good[:2]).encode(),
            json.dumps([{**x, "ret": True} for x in good]).encode(),
            json.dumps([{**x, "extra": 0} for x in good]).encode(),
            json.dumps([{**x, "input": "A\\n"} for x in good]).encode(),
            b'[{"input":"","input":"","param":"","name":"noMatch","type":"op","ret":0}]',
        ]
        for raw in mutations:
            with self.subTest(raw=raw), self.assertRaises((ValueError, json.JSONDecodeError)):
                admission._preflight(raw)

    def test_guard_failure_never_dispatches(self):
        real_read = Path.read_bytes

        def altered(path):
            if path == admission.ROOT / "noMatch.json":
                return real_read(path) + b" "
            return real_read(path)

        with patch.object(admission, "measure") as measure, patch.object(Path, "read_bytes", altered):
            report = admission.admit_and_measure()
        self.assertEqual(report["status"], "not_admitted")
        self.assertIsNone(report["results"])
        measure.assert_not_called()

    def _fake_result(self, native_ordinals=(0, 1, 2), rust_ordinals=(0, 1, 2)):
        def rows(ordinals):
            return [{"category": "operators", "source": "operators/noMatch.json",
                     "ordinal": ordinal} for ordinal in ordinals]
        ledger = [{"identity": {"category": "operators", "path": "operators/noMatch.json",
                                 "ordinal": ordinal}} for ordinal in range(3)]
        return {"native": {"rows": rows(native_ordinals)},
                "rust": {"rows": rows(rust_ordinals)},
                "report": {"accounting": {"declared_case_ledger": ledger}}}

    def test_injected_producer_failure_is_reported_not_silently_passed(self):
        with patch.object(admission, "measure", side_effect=RuntimeError("synthetic producer error")):
            report = admission.admit_and_measure()
        self.assertEqual(report["status"], "measurement_failed")
        self.assertIn("synthetic producer error", report["reason"])
        self.assertIsNone(report["results"])

    def test_incomplete_and_duplicate_producer_identities_fail_closed(self):
        for bad in (self._fake_result(native_ordinals=(0, 1)),
                    self._fake_result(rust_ordinals=(0, 1, 1))):
            with self.subTest(bad=bad), patch.object(admission, "measure", return_value=bad):
                report = admission.admit_and_measure()
            self.assertEqual(report["status"], "measurement_failed")
            self.assertIsNone(report["results"])


if __name__ == "__main__":
    unittest.main()
