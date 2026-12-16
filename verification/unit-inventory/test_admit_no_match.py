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


if __name__ == "__main__":
    unittest.main()
