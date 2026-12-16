"""Synthetic fruit-label KATs for typed declaration receipt admission."""
import copy
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from receipt_admission import admit


class ReceiptAdmissionTests(unittest.TestCase):
    def setup_case(self):
        path, digest = "fruit.json", "a" * 64
        inv = {"files": [{"tests": [
            {"identity": {"path": path, "sha256": digest, "ordinal": 0}, "label": "apple"},
            {"identity": {"path": path, "sha256": digest, "ordinal": 1}, "label": "pear"}]}]}
        native = [{"relative_path": path, "source_sha256": digest, "ordinal": n} for n in range(2)]
        rust = [{"path": path, "source_file_sha256": digest, "ordinal": n} for n in range(2)]
        declarations = {"pairs": {f"{path}|{digest}|{n}": {"scope": "synthetic"} for n in range(2)}}
        return inv, native, rust, declarations

    def test_success_reorder_incomplete_wrong_identity_and_type(self):
        inv, native, rust, decl = self.setup_case()
        good = admit(inv, native, rust, decl)
        self.assertTrue(all(x.paired for x in good))
        self.assertEqual([x.receipt.identity.ordinal for x in good], [0, 1])
        # Reordered manifest positions violate its per-source ordinal convention.
        reordered = copy.deepcopy(inv)
        reordered["files"][0]["tests"].reverse()
        self.assertFalse(any(x.paired for x in admit(reordered, native, rust, decl)))
        self.assertFalse(all(x.paired for x in admit(inv, native[:1], rust, decl)))
        wrong = copy.deepcopy(native)
        wrong[0]["source_sha256"] = "b" * 64
        self.assertFalse(admit(inv, wrong, rust, decl)[0].paired)
        wrong_type = copy.deepcopy(rust)
        wrong_type[0]["ordinal"] = True
        self.assertFalse(admit(inv, native, wrong_type, decl)[0].paired)

    def test_duplicate_occurrence_missing_unknown_and_duplicate_rows_fail_closed(self):
        inv, native, rust, decl = self.setup_case()
        inv["files"][0]["tests"].append(copy.deepcopy(inv["files"][0]["tests"][0]))
        receipts = admit(inv, native, rust, decl)
        self.assertEqual([x.receipt.occurrence for x in receipts], [0, 0, 1])
        self.assertFalse(receipts[0].paired)
        unknown = copy.deepcopy(inv)
        unknown["files"][0]["tests"][0]["identity"] = {"path": None, "sha256": None}
        self.assertEqual(admit(unknown, native, rust, decl)[0].receipt.status, "unknown_or_invalid")
        native.append(copy.deepcopy(native[0]))
        self.assertFalse(admit(inv, native, rust, decl)[0].paired)


if __name__ == "__main__":
    unittest.main()
