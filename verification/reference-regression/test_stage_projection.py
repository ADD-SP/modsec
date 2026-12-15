import unittest
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from stage_projection import IDENTITY, project_pair


def records(a=200, b=200, assertions=("pass", "pass")):
    declaration = dict(zip(IDENTITY, ("synthetic-fruit", "r1", "/synthetic", "pear.json", "abc", 0, "base-x", "headers", "txn-1")))
    common = {key: declaration[key] for key in IDENTITY if key not in ("stage", "transaction")}
    native = {**common, "reliability": "reliable", "raw_reference": "native-ref", "original": {"label": "apple"}, "assertion": assertions[0],
              "observation": {"stages": [{"stage": "headers", "transaction": "txn-1", "status": a}]}}
    rust = {**common, "reliability": "reliable", "raw_reference": "rust-ref", "original": {"label": "banana"}, "assertion": assertions[1],
            "actual": {"stages": [{"stage": "headers", "transaction": "txn-1", "status": b}]}}
    return native, rust, declaration


class ProjectionTests(unittest.TestCase):
    def test_pair_and_preserve_references(self):
        n, r, d = records()
        out = project_pair(n, r, d, ["status"])
        self.assertTrue(out["mapping"]["one_to_one"])
        self.assertEqual(out["native"]["raw_reference"], "native-ref")
        self.assertEqual(out["rust"]["original"], r["original"])

    def test_duplicate_stage_is_not_selected(self):
        n, r, d = records()
        n["observation"]["stages"].append(dict(n["observation"]["stages"][0]))
        self.assertEqual(project_pair(n, r, d, ["status"])["mapping"]["reliability"], "unavailable_or_unreliable")

    def test_orphan_mismatch_missing_and_unreliable(self):
        n, r, d = records()
        n["source_sha256"] = "orphan"
        self.assertFalse(project_pair(n, r, d, ["status"])["mapping"]["one_to_one"])
        n, r, d = records(); d["ordinal"] = 1
        self.assertFalse(project_pair(n, r, d, ["status"])["mapping"]["one_to_one"])
        n, r, d = records(); n["observation"]["stages"] = []
        self.assertFalse(project_pair(n, r, d, ["status"])["mapping"]["one_to_one"])
        n, r, d = records(); r["reliability"] = "unreliable"
        self.assertEqual(project_pair(n, r, d, ["status"])["actual_fields"][0]["disposition"], "not_comparable")

    def test_assertions_do_not_substitute_for_actuals(self):
        n, r, d = records(200, 201)
        self.assertEqual(n["assertion"], r["assertion"])
        self.assertEqual(project_pair(n, r, d, ["status"])["actual_fields"][0]["disposition"], "different")

    def test_failed_assertions_and_equal_actuals_stay_separate(self):
        n, r, d = records(200, 200, ("fail", "fail"))
        out = project_pair(n, r, d, ["status"])
        self.assertEqual(out["native"]["assertion"], "fail")
        self.assertEqual(out["actual_fields"][0]["disposition"], "equal")

    def test_bool_is_not_integer(self):
        n, r, d = records(True, 1)
        self.assertEqual(project_pair(n, r, d, ["status"])["actual_fields"][0]["disposition"], "invalid_or_missing")


if __name__ == "__main__":
    unittest.main()
