"""Known-answer tests for the quarantined inventory comparator."""
import json
import tempfile
import unittest
from pathlib import Path

from compare_disputed_inventory import _MISSING, compare, field_result, get_at


class FieldClassificationTests(unittest.TestCase):
    def test_exact_value(self):
        self.assertEqual(field_result(7, 7)["disposition"], "equal")

    def test_whitespace_is_separate_from_scalar_difference(self):
        self.assertEqual(field_result("GET ", "GET")["disposition"], "whitespace_only")
        self.assertEqual(field_result("GET", "POST")["disposition"], "scalar_mismatch")

    def test_unknown_and_type_mismatch_remain_evidence(self):
        self.assertEqual(field_result(_MISSING, "GET")["disposition"], "unknown")
        literal = {"$missing": True}
        result = field_result(literal, literal)
        self.assertEqual(result["disposition"], "equal")
        self.assertEqual(result["inventory"], {"present": True, "value": literal})
        self.assertEqual(field_result(get_at({}, "absent"), "GET")["inventory"], {"present": False})
        self.assertEqual(field_result(1, "1")["disposition"], "scalar_type_mismatch")

    def test_reordered_or_stale_inventory_identity_is_not_compared(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "fixture.yaml"
            source.write_text("rule_id: 1\ntests:\n  - test_id: sample\n    stages:\n      - input: {method: GET}\n")
            import hashlib
            digest = hashlib.sha256(source.read_bytes()).hexdigest()
            identity = {"path": "fixture.yaml", "ordinal": 0, "sha256": digest, "stage_ordinal": 0}
            (root / "ids.json").write_text(json.dumps({"identities": [identity]}))
            test_identity = {"path": "fixture.yaml", "ordinal": 0, "sha256": digest}
            stage_identity = {**test_identity, "stage_ordinal": 0}
            valid = {"files": [{"path": "fixture.yaml", "sha256": digest,
                "identity": {"path": "fixture.yaml", "sha256": digest}, "tests": [{
                    "ordinal": 0, "identity": test_identity, "source_sha256": digest,
                    "rule_id": 1, "test_id": "sample", "stages": [{
                        "ordinal": 0, "identity": stage_identity, "source_sha256": digest,
                        "input": {"method": "GET"}, "expectation_present": False,
                    }]}]}]}
            stale = json.loads(json.dumps(valid))
            stale["files"][0]["tests"][0]["identity"]["ordinal"] = 4
            for name, value in (("valid.json", valid), ("stale.json", stale)):
                (root / name).write_text(json.dumps(value))
            result = compare(root / "ids.json", [root / "valid.json", root / "stale.json"], root)
            case = result["cases"][0]
            self.assertEqual(case["evidence"]["inventory_1"]["disposition"], "comparable")
            self.assertEqual(case["evidence"]["inventory_2"]["disposition"], "held_inventory_identity_mismatch")
            self.assertFalse(case["evidence"]["inventory_2"]["identity_checks"]["test"])

    def test_source_hash_mismatch_holds_every_inventory_without_field_comparison(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "fixture.yaml"
            source.write_text("rule_id: 1\ntests:\n  - test_id: sample\n    stages:\n      - input: {method: GET}\n")
            import hashlib
            digest = hashlib.sha256(source.read_bytes()).hexdigest()
            identity = {"path": "fixture.yaml", "ordinal": 0, "sha256": digest, "stage_ordinal": 0}
            (root / "ids.json").write_text(json.dumps({"identities": [identity]}))
            test_identity = {"path": "fixture.yaml", "ordinal": 0, "sha256": digest}
            stage_identity = {**test_identity, "stage_ordinal": 0}
            valid = {"files": [{"path": "fixture.yaml", "sha256": digest,
                "identity": {"path": "fixture.yaml", "sha256": digest}, "tests": [{
                    "ordinal": 0, "identity": test_identity, "source_sha256": digest,
                    "rule_id": 1, "test_id": "sample", "stages": [{
                        "ordinal": 0, "identity": stage_identity, "source_sha256": digest,
                        "input": {"method": "GET"}, "expectation_present": False,
                    }]}]}]}
            (root / "left.json").write_text(json.dumps(valid))
            (root / "right.json").write_text(json.dumps(valid))
            source.write_text(source.read_text() + "# changed source\n")

            case = compare(root / "ids.json", [root / "left.json", root / "right.json"], root)["cases"][0]
            self.assertFalse(case["source_hash_matches_identity"])
            self.assertEqual(case["disposition"], "held_source_hash_mismatch")
            self.assertEqual(set(case["evidence"]), {"inventory_1", "inventory_2"})
            for evidence in case["evidence"].values():
                self.assertEqual(evidence["disposition"], "held_source_hash_mismatch")
                self.assertFalse(evidence["identity_checks"]["source_hash"])
                self.assertNotIn("fields", evidence)


if __name__ == "__main__":
    unittest.main()
