"""Synthetic fruit-label KATs for typed declaration receipt admission."""
import copy
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from receipt_admission import admit
from receipt_admission import FrozenArray, FrozenObject


class ReceiptAdmissionTests(unittest.TestCase):
    def setup_case(self):
        path, digest = "fruit.json", "a" * 64
        inv = {"files": [{"tests": [
            {"identity": {"path": path, "sha256": digest, "ordinal": 0}, "label": "apple"},
            {"identity": {"path": path, "sha256": digest, "ordinal": 1}, "label": "pear"}]}]}
        native = [{"relative_path": path, "source_sha256": digest, "ordinal": n} for n in range(2)]
        rust = [{"path": path, "source_file_sha256": digest, "ordinal": n} for n in range(2)]
        def binding(n):
            common = {"relative_path": path, "source_sha256": digest, "ordinal": n}
            return {"producer_versions": {"native": "x", "rust": "y"},
                    "configuration": {"native": "fruit", "rust": "fruit"},
                    "initial_state": {"native": "fresh", "rust": "fresh"},
                    "transaction_order": {"native": [0], "rust": [0]},
                    "phase_order": {"native": ["fruit"], "rust": ["fruit"]},
                    "native_manifest": {**common, "producer_schema": "modsec-reference-run-batch/v1"},
                    "rust_manifest": {**common, "producer_schema": "modsec-rust-reference-run-batch/v1"}}
        declarations = {"pairs": {f"{path}|{digest}|{n}": binding(n) for n in range(2)}}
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

    def test_scope_binding_must_be_complete_and_identity_bound(self):
        inv, native, rust, decl = self.setup_case()
        for bad in ({}, {"producer_versions": {"native": "x"}},
                    {**decl["pairs"][f"fruit.json|{'a' * 64}|0"], "configuration": {}}):
            decl["pairs"][f"fruit.json|{'a' * 64}|0"] = bad
            self.assertFalse(admit(inv, native, rust, decl)[0].paired)
        inv, native, rust, decl = self.setup_case()
        decl["pairs"][f"fruit.json|{'a' * 64}|0"]["native_manifest"]["ordinal"] = 7
        self.assertFalse(admit(inv, native, rust, decl)[0].paired)

    def test_admitted_synthetic_receipt_is_a_immutable_snapshot(self):
        inv, native, rust, decl = self.setup_case()
        test = inv["files"][0]["tests"][0]
        test["raw_case"] = {"expected": {"fruit": "apple"}, "labels": ["apple"]}
        receipt = admit(inv, native, rust, decl)[0]
        self.assertTrue(receipt.paired)
        before = dict(receipt.receipt.fields)
        test["raw_case"]["expected"]["fruit"] = "pear"
        test["raw_case"]["labels"].append("pear")
        self.assertEqual(dict(receipt.receipt.fields), before)
        self.assertIn("apple", repr(before["raw_case"]))
        self.assertNotIn("pear", repr(before["raw_case"]))

    def test_json_kinds_nested_order_repeated_records_empty_and_scalars_survive(self):
        inv, native, rust, decl = self.setup_case()
        metadata = {"stage": [{"label": "apple", "empty": [], "object": {},
                              "values": [1, True, None, 1.0, "1"]},
                             {"label": "apple"}], "empty-object": {}}
        inv["files"][0]["tests"][0]["metadata"] = metadata
        receipt = admit(inv, native, rust, decl)[0].receipt
        stored = dict(receipt.fields)["metadata"][1]
        stage = stored.items[0][1]
        self.assertIsInstance(stage, FrozenArray)
        self.assertEqual(stage.items[0].items[0], ("label", "apple"))
        self.assertIsInstance(stage.items[0].items[1][1], FrozenArray)
        self.assertIsInstance(stage.items[0].items[2][1], FrozenObject)
        scalars = stage.items[0].items[3][1].items
        self.assertEqual(scalars, (1, True, None, 1.0, "1"))
        # Python equality aliases bool/int and int/float; assert JSON scalar kinds too.
        self.assertIs(type(scalars[0]), int)
        self.assertIs(type(scalars[1]), bool)
        self.assertIsNone(scalars[2])
        self.assertIs(type(scalars[3]), float)
        self.assertIs(type(scalars[4]), str)
        self.assertIs(type(stage.items[0].items[0][1]), str)
        self.assertIs(type(stage.items[0].items[1][1]), FrozenArray)
        self.assertIs(type(stage.items[0].items[2][1]), FrozenObject)
        self.assertEqual(stage.items[0].items[0], stage.items[1].items[0])
        metadata["stage"][0]["label"] = "pear"
        metadata["stage"].append({"label": "plum"})
        self.assertEqual(stage.items[0].items[0], ("label", "apple"))
        self.assertEqual(len(stage.items), 2)

    def test_non_json_metadata_rejected_instead_of_coerced(self):
        inv, native, rust, decl = self.setup_case()
        inv["files"][0]["tests"][0]["label"] = {1, 2}
        with self.assertRaises(TypeError):
            admit(inv, native, rust, decl)

    def test_non_string_object_keys_rejected_as_non_json(self):
        inv, native, rust, decl = self.setup_case()
        inv["files"][0]["tests"][0]["metadata"] = {"nested": {1: "apple"}}
        with self.assertRaises(TypeError):
            admit(inv, native, rust, decl)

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

    def test_missing_or_malformed_tests_position_blocks_entire_inventory(self):
        inv, native, rust, decl = self.setup_case()
        inv["files"].append({"path": "missing-tests.json"})
        receipts = admit(inv, native, rust, decl)
        self.assertEqual(len(receipts), 3)
        self.assertEqual(receipts[-1].receipt.file_position, 1)
        self.assertEqual(receipts[-1].receipt.case_position, -1)
        self.assertEqual(receipts[-1].reason, "incomplete_inventory")
        self.assertTrue(all(not r.paired and not r.inventory_complete for r in receipts))


if __name__ == "__main__":
    unittest.main()
