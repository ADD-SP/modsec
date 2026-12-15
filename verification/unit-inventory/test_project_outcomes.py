import unittest
import tempfile
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import project_outcomes as projection
import extract


class ProjectionTests(unittest.TestCase):
    def setUp(self):
        self.discovery = {"cases": [
            {"category": "operators", "source": "operators/fruit.json", "ordinal": 0,
             "sha256": "digest", "case": {"input": "apple", "ret": 1}},
            {"category": "operators", "source": "operators/fruit.json", "ordinal": 1,
             "sha256": "digest", "case": {"input": "pear", "ret": 0}},
            {"category": "transformations", "source": "transformations/fruit.json", "ordinal": 0,
             "sha256": "other", "case": {"input": "plum"}},
        ]}

    def outcome(self, ordinal, expected=True, observation=True, **extra):
        row = {"category": "operators", "source": "operators/fruit.json", "ordinal": ordinal,
               "source_sha256": "digest", "expected": expected, "observation": observation,
               "effective_input": b"apple".hex(), "conversion_evidence": b"apple".hex(),
               "adapter_error": None, "assertion": "pass" if expected == observation else "fail"}
        row.update(extra)
        return row

    def test_real_extractor_nested_ledger_projects_cases_and_preserves_unresolved(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "operators").mkdir()
            (root / "transformations").mkdir()
            (root / "operators" / "fruit.json").write_text('[{"input":"apple","ret":1}, 7]', encoding="utf-8")
            (root / "operators" / "broken.json").write_text('{bad', encoding="utf-8")
            _, _, ledger = extract.extract(root)
        discovered = next(
            f for f in ledger["files"] if f.get("path") == "operators/fruit.json")
        row = {"category":"operators", "source":"operators/fruit.json", "ordinal":0,
               "source_sha256":discovered["sha256"], "expected":True, "observation":True,
               "effective_input":"hex", "conversion_evidence":"hex", "adapter_error":None,
               "assertion":"pass"}
        result = projection.project(ledger, [row])
        projected = next(r for r in result if r["identity"] and r["identity"]["ordinal"] == 0)
        self.assertEqual(projected["status"], "comparable")
        self.assertEqual(projected["source"]["discovery_case"], discovered["cases"][0])
        self.assertTrue(any(r["status"] == "unresolved_source" and
                            r["source"].get("case", {}).get("original_value") == 7 for r in result))
        self.assertTrue(any(r["status"] == "unresolved_source" and
                            r["source"].get("failure_category") == "malformed_json" for r in result))

    def test_reordered_and_duplicate_rows_preserve_identity_and_label(self):
        rows = projection.project(self.discovery, [self.outcome(1, False, False), self.outcome(0), self.outcome(0)])
        by_ord = {r["identity"]["ordinal"]: r for r in rows if r["identity"] and r["identity"]["category"] == "operators"}
        self.assertEqual(by_ord[0]["status"], "duplicate")
        self.assertEqual(by_ord[1]["status"], "comparable")
        self.assertEqual(len(by_ord[0]["outcomes"]), 2)

    def test_malformed_missing_binding_conflicting_conversion_and_negative_kats(self):
        for row in (self.outcome(0, observation=1), self.outcome(0, source_sha256="stale"),
                    self.outcome(0, conversion_evidence="different"),
                    self.outcome(0, conversion_evidence=None),
                    self.outcome(0, conversion_evidence=None, effective_input=None),
                    self.outcome(0, conversion_evidence="", effective_input=""),
                    self.outcome(0, adapter_error="unavailable"),
                    {k: v for k, v in self.outcome(0).items() if k != "adapter_error"}):
            result = projection.project(self.discovery, [row])
            self.assertNotEqual(result[0]["status"], "comparable")
        missing_digest = self.outcome(0)
        del missing_digest["source_sha256"]
        self.assertNotEqual(projection.project(self.discovery, [missing_digest])[0]["status"], "comparable")
        bound = projection.project(self.discovery, [missing_digest], {missing_digest.get("id"): "operators/fruit.json"})
        self.assertNotEqual(bound[0]["status"], "comparable")
        rows = projection.project(self.discovery, [{"category":"operators", "source":"elsewhere.json", "ordinal":0}])
        self.assertEqual(rows[-1]["status"], "orphan")
        self.assertTrue(any(r["status"] == "missing" for r in rows))

    def test_duplicate_discovery_identities_are_both_retained_and_flagged(self):
        duplicate = dict(self.discovery["cases"][0])
        result = projection.project({"cases": self.discovery["cases"] + [duplicate]},
                                    [self.outcome(0)])
        sources = [r for r in result if r["source"] is not None and
                   r["identity"] and r["identity"]["category"] == "operators" and
                   r["identity"]["ordinal"] == 0]
        self.assertEqual(len(sources), 2)
        self.assertTrue(all(r["status"] == "duplicate_source" for r in sources))
        self.assertTrue(any(r["status"] == "orphan" for r in result))


if __name__ == "__main__":
    unittest.main()
