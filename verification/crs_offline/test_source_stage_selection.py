import hashlib
import tempfile
import unittest
from pathlib import Path

import source_stage_selection


class SourceStageSelectionTests(unittest.TestCase):
    def test_reconciles_ordered_multistage_and_preserves_quarantine(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            raw = b"source yaml fixture\n"
            (root / "source.yaml").write_bytes(raw)
            digest = hashlib.sha256(raw).hexdigest()
            stages = [{"identity": {"path": "source.yaml", "sha256": digest,
                                     "ordinal": 0, "stage_ordinal": i}} for i in range(3)]
            inventory = {"files": [{"path": "source.yaml", "status": "parsed",
                "sha256": digest, "tests": [{"stages": stages}]}]}
            manifest = {"selected_count": 2, "cases": [
                {"identity": {"path": "source.yaml", "test_ordinal": 0, "stage_ordinal": i},
                 "source_sha256": digest} for i in (0, 2)],
                "excluded": [{"identity": {"path": "source.yaml", "test_ordinal": 0,
                    "stage_ordinal": 1}, "reason": "quarantine"}]}
            result = source_stage_selection.reconcile(manifest, inventory, root)
            self.assertEqual([x["identity"][2] for x in result["selected"]], [0, 2])
            self.assertEqual(result["excluded"][0]["reason"], "quarantine")
            self.assertEqual(result["selected_stage_count"], 2)
            self.assertEqual(result["excluded_stage_count"], 1)

    def test_rejects_hash_mismatch_and_selected_excluded_collision(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "source.yaml").write_text("changed")
            identity = {"path": "source.yaml", "test_ordinal": 0, "stage_ordinal": 0}
            digest = hashlib.sha256(b"expected").hexdigest()
            inventory = {"files": [{"path": "source.yaml", "status": "parsed",
                "sha256": digest, "tests": [{"stages": [{"identity": {
                    "path": "source.yaml", "sha256": digest, "ordinal": 0,
                    "stage_ordinal": 0}}]}]}]}
            case = {"identity": identity, "source_sha256": digest}
            with self.assertRaisesRegex(ValueError, "bytes differ"):
                source_stage_selection.reconcile({"selected_count": 1, "cases": [case],
                    "excluded": []}, inventory, root)
            (root / "source.yaml").write_bytes(b"expected")
            with self.assertRaisesRegex(ValueError, "collision"):
                source_stage_selection.reconcile({"selected_count": 1, "cases": [case],
                    "excluded": [{"identity": identity, "reason": "quarantine"}]}, inventory, root)

    def test_rejects_duplicate_selected_stage(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            raw = b"x"
            (root / "source.yaml").write_bytes(raw)
            digest = hashlib.sha256(raw).hexdigest()
            stage = {"identity": {"path": "source.yaml", "sha256": digest,
                                   "ordinal": 0, "stage_ordinal": 0}}
            inventory = {"files": [{"path": "source.yaml", "status": "parsed",
                "sha256": digest, "tests": [{"stages": [stage]}]}]}
            case = {"identity": {"path": "source.yaml", "test_ordinal": 0,
                                  "stage_ordinal": 0}, "source_sha256": digest}
            with self.assertRaisesRegex(ValueError, "duplicate selected"):
                source_stage_selection.reconcile({"selected_count": 2,
                    "cases": [case, case], "excluded": []}, inventory, root)


if __name__ == "__main__":
    unittest.main()
