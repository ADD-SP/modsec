"""Synthetic metadata controls for the exact-instance association."""
import copy
import json
from pathlib import Path
import unittest
from same_load import same_load

BASE = Path(__file__).parent

class SameLoadTests(unittest.TestCase):
    def setUp(self):
        self.inventory = json.loads((BASE / "initial-profile-manifest.json").read_text())
        self.profile = BASE / "fixed-startup-profile.conf"
        self.root = str(Path(self.inventory["source_root"]).resolve())
        self.receipts = [{"producer":"rust", "run_id":"kat-run", "root":self.root,
            "declaration_sha256":"0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165",
            "load_instance":"rust-instance-A", "observations":[{"kind":"load","value":"ok"}],
            "native_read_receipts":None}]

    def complete_receipts(self):
        native = copy.deepcopy(self.receipts[0])
        native.update(producer="native", load_instance="native-instance-A",
                      observations=[{"kind":"load","value":"loaded"}])
        return self.receipts + [native]

    def test_real_fixed_declaration_attaches_one_observed_instance(self):
        result = same_load(self.profile, self.inventory, "kat-run", self.complete_receipts())
        instance = result["instances"][("rust", "rust-instance-A")]
        self.assertEqual(instance["observations"], [{"kind":"load","value":"ok"}])
        self.assertEqual(instance["native_source_reads"], "unavailable")

    def test_rejects_wrong_run_root_digest_and_partial_identity(self):
        for field, value in (("run_id", "other"), ("root", "/wrong"),
                             ("declaration_sha256", "0"*64), ("load_instance", ""),
                             ("observations", None), ("observations", []),
                             ("observations", [{}])):
            rows = copy.deepcopy(self.receipts)
            rows[0][field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                same_load(self.profile, self.inventory, "kat-run", rows)

    def test_same_profile_distinct_instances_remain_separate(self):
        rows = self.complete_receipts()
        other = copy.deepcopy(rows[0]); other["load_instance"] = "rust-instance-B"
        result = same_load(self.profile, self.inventory, "kat-run", rows + [other])
        self.assertEqual(len(result["instances"]), 3)

    def test_rejects_unknown_producer_even_with_complete_pair(self):
        rows = self.complete_receipts()
        unknown = copy.deepcopy(rows[0])
        unknown.update(producer="other", load_instance="other-instance")
        with self.assertRaisesRegex(ValueError, "mixed run, root, declaration or missing instance"):
            same_load(self.profile, self.inventory, "kat-run", rows + [unknown])

    def test_reject_duplicate_instance_receipt(self):
        with self.assertRaises(ValueError):
            same_load(self.profile, self.inventory, "kat-run", self.complete_receipts() * 2)

    def test_rejects_partial_single_implementation_evidence(self):
        with self.assertRaisesRegex(ValueError, "both rust and native"):
            same_load(self.profile, self.inventory, "kat-run", self.receipts)

    def test_rejects_unverifiable_native_receipt_claim(self):
        rows = copy.deepcopy(self.complete_receipts())
        rows[0]["native_read_receipts"] = [{"receipt_count": 29,
            "root_read_matches_declaration": True}]
        with self.assertRaisesRegex(ValueError, "native source-read receipt unavailable"):
            same_load(self.profile, self.inventory, "kat-run", rows)

if __name__ == "__main__": unittest.main()
