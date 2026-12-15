"""Synthetic lifecycle coverage KATs; no suite files or runner execution."""
import unittest

from lifecycle_coverage import view


class LifecycleCoverageTests(unittest.TestCase):
    def setUp(self):
        self.identity = {"path": "fruit.yaml", "sha256": "a" * 64,
                         "ordinal": 0, "stage_ordinal": 0}

    def row(self, status=None, *, stage="HEADERS", **extra):
        result = {"identity": dict(self.identity), "stage_name": stage, **extra}
        if status is not None:
            result["status"] = status
        return result

    def test_success_is_passive_and_identity_joined(self):
        result = view([self.row("scheduled")], [self.row("called")],
                      [self.row("observed", return_value=0)])
        self.assertEqual(result["schema"], "lifecycle-coverage-v1")
        self.assertIsNone(result["verdict"])
        self.assertEqual([result["rows"][0][part]["status"]
                          for part in ("plan", "call", "measurement")],
                         ["present"] * 3)
        self.assertEqual(result["rows"][0]["measurement"]["rows"][0]["return_value"], 0)

    def test_omitted_and_failure_are_not_promoted(self):
        omitted = self.row("omitted")
        omitted["identity"]["stage_ordinal"] = 1
        result = view([self.row("scheduled"), omitted], [self.row("failed")], [])
        self.assertEqual(result["rows"][0]["measurement"]["status"], "missing")
        self.assertEqual(result["rows"][0]["call"]["rows"][0]["status"], "failed")
        self.assertEqual(result["rows"][1]["measurement"]["status"], "missing")

    def test_partial_and_malformed_and_orphan_preserved(self):
        evidence = self.row("partial", partial=True)
        malformed = {"identity": {}, "stage_name": "BODY"}
        orphan = self.row("observed", stage="LOGGING")
        result = view([self.row("scheduled")], [evidence, malformed], [orphan])
        self.assertTrue(result["malformed"]["call"])
        self.assertTrue(result["orphan"]["measurement"])
        self.assertEqual(result["rows"][0]["call"]["rows"][0]["partial"], True)

    def test_load_failure_has_separate_channel(self):
        result = view([], [], [], [{"status": "failure", "error": "load rejected"}])
        self.assertEqual(result["load"][0]["status"], "failure")
        self.assertEqual(result["rows"], [])

    def test_duplicate_source_stage_is_ambiguous_and_index_is_not_case_position(self):
        other = dict(self.identity, ordinal=4)
        rows = [dict(self.row("p"), identity=other)]
        duplicate = [dict(self.row("one"), identity=other), dict(self.row("two"), identity=other)]
        result = view(rows, duplicate, [])
        self.assertEqual(result["rows"][0]["identity"]["ordinal"], 4)
        self.assertEqual(result["rows"][0]["call"]["status"], "ambiguous")


if __name__ == "__main__":
    unittest.main()
