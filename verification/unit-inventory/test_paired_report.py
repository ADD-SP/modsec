import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import paired_report


class PairedReportTests(unittest.TestCase):
    def setUp(self):
        self.discovery = {"cases": [{"category": "operators", "source": "operators/fruit.json", "ordinal": 0,
            "sha256": "fruit-hash", "case": {"name": "contains", "input": "apple", "param": "pear", "ret": 1}},
            {"category": "transformations", "source": "transformations/fruit.json", "ordinal": 0,
             "sha256": "transform-hash", "case": {"name": "lowercase", "input": "APPLE", "output": "apple"}}]}

    def stream(self, side, obs=True):
        operator = {"id": "operators:operators/fruit.json#0", "category": "operators", "source": "operators/fruit.json", "ordinal": 0,
            "expected_raw": 1, "expected": True, "observation": obs, "assertion": "pass" if obs else "fail",
            "effective_input_hex": b"apple".hex(), "effective_param_hex": b"pear".hex(),
            "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1", "adapter_error": None}
        trans = {"id": "transformations:transformations/fruit.json#0", "category": "transformations", "source": "transformations/fruit.json", "ordinal": 0,
            "input_hex": b"APPLE".hex(), "input_sha256": __import__("hashlib").sha256(b"APPLE").hexdigest(),
            "conversion_evidence": "upstream_json2bin_v1", "expected_output_hex": b"apple".hex(), "expected_output_raw": "apple",
            "expected_output_state": "assertable", "actual_output_hex": b"apple".hex(), "actual_equals_expected": True,
            "assertion": "pass", "adapter_error": None}
        return {"side": side, "producer": paired_report.PRODUCERS[side], "source_sha256": "fruit-hash",
                "rows": [operator, trans]}

    def test_two_independently_attested_sides(self):
        n, r = self.stream("native"), self.stream("rust")
        n["rows"][1]["source_sha256"] = "transform-hash"
        r["rows"][1]["source_sha256"] = "transform-hash"
        result = paired_report.report(self.discovery, n, r)
        self.assertEqual([x["status"] for x in result["comparisons"]], ["compared", "compared"])
        # Both failed the same fixture assertion but their actuals differ.
        n["rows"][0]["observation"] = False
        n["rows"][0]["assertion"] = "fail"
        r["rows"][0]["observation"] = False
        r["rows"][0]["assertion"] = "fail"
        result = paired_report.report(self.discovery, n, r)
        op = next(x for x in result["comparisons"] if x["identity"][0] == "operators")
        self.assertTrue(op["actuals_equal"])
        r["rows"][0]["observation"] = True
        r["rows"][0]["assertion"] = "pass"
        self.assertFalse(next(x for x in paired_report.report(self.discovery, n, r)["comparisons"] if x["identity"][0] == "operators")["actuals_equal"])

    def test_side_attestation_missing_duplicate_stale_and_malformed(self):
        n, r = self.stream("native"), self.stream("rust")
        n["rows"][1]["source_sha256"] = r["rows"][1]["source_sha256"] = "transform-hash"
        r["side"] = "native"
        self.assertTrue(all(x["status"] != "compared" for x in paired_report.report(self.discovery, n, r)["comparisons"]))
        r["side"] = "rust"
        r["rows"][0]["source_sha256"] = "stale"
        self.assertEqual(next(x for x in paired_report.report(self.discovery, n, r)["comparisons"] if x["identity"][0] == "operators")["status"], "unavailable")
        r["rows"][0]["ordinal"] = "zero"
        self.assertTrue(any(x["status"] in ("unavailable", "missing_sibling") for x in paired_report.report(self.discovery, n, r)["comparisons"]))
        r["rows"][0]["ordinal"] = 0
        r["rows"].append(dict(r["rows"][0]))
        self.assertTrue(any(x["status"] == "ambiguous" for x in paired_report.report(self.discovery, n, r)["comparisons"]))


if __name__ == "__main__":
    unittest.main()
