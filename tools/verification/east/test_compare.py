import importlib.util
import copy
import pathlib
import json
import subprocess
import sys
import unittest

PATH = pathlib.Path(__file__).with_name("compare.py")
SPEC = importlib.util.spec_from_file_location("east_compare", PATH)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


def record():
    side = {"load": {"accepted": True}, "transactions": [{"transaction_id": "t1",
            "observations": {"phase": "complete", "variables": {"ARGS:x": "a"}},
            "effects": [{"sequence": 1, "kind": "log"}, {"sequence": 2, "kind": "allow"}]}]}
    return {"schema_version": 1, "case_id": "synthetic-1",
            "identity": {"rules": "rules-sha", "configuration": "config-sha",
                         "initial_state": "state-1", "inputs": "input-sha"},
            "sides": {"reference": side,
            "candidate": copy.deepcopy(side)}}


class CompareTests(unittest.TestCase):
    def test_equal_preserves_raw(self):
        item = record()
        result = MODULE.compare_case(item)
        self.assertEqual(result["verdict"], "compatible")
        self.assertIs(result["raw"], item)

    def test_identity_is_required_before_compatible_verdict(self):
        item = record()
        del item["identity"]
        self.assertEqual(MODULE.compare_case(item)["verdict"], "inconclusive")
        item = record()
        item["identity"]["inputs"] = []
        self.assertEqual(MODULE.compare_case(item)["verdict"], "inconclusive")

    def test_load_acceptance_and_reason(self):
        item = record()
        item["sides"]["reference"]["load"] = {"accepted": False, "rejection_reason": "syntax", "load_effect": "no_rules"}
        item["sides"]["candidate"]["load"] = {"accepted": False, "rejection_reason": "semantic", "load_effect": "no_rules"}
        result = MODULE.compare_case(item)
        self.assertEqual(result["verdict"], "different")
        self.assertIn("rejection_observation_mismatch", [d["reason"] for d in result["differences"]])

    def test_order_is_observable(self):
        item = record()
        item["sides"]["candidate"]["transactions"][0]["effects"].reverse()
        self.assertEqual(MODULE.compare_case(item)["differences"][0]["reason"], "ordered_effect_mismatch")

    def test_missing_observation_inconclusive(self):
        item = record()
        item["sides"]["candidate"]["transactions"] = None
        self.assertEqual(MODULE.compare_case(item)["verdict"], "inconclusive")

    def test_malformed_transaction_sequence_inconclusive_even_if_equal(self):
        item = record()
        for side in item["sides"].values():
            side["transactions"] = {}
        self.assertEqual(MODULE.compare_case(item)["verdict"], "inconclusive")

    def test_malformed_transaction_record_inconclusive(self):
        item = record()
        item["sides"]["reference"]["transactions"] = [7]
        item["sides"]["candidate"]["transactions"] = []
        self.assertEqual(MODULE.compare_case(item)["verdict"], "inconclusive")

    def test_invalid_transaction_field_types_inconclusive(self):
        item = record()
        for side in item["sides"].values():
            txn = side["transactions"][0]
            txn.update(transaction_id=[], observations=[], effects={})
        self.assertEqual(MODULE.compare_case(item)["verdict"], "inconclusive")

    def test_missing_rejection_details_inconclusive(self):
        item = record()
        for side in item["sides"].values():
            side["load"] = {"accepted": False}
        self.assertEqual(MODULE.compare_case(item)["verdict"], "inconclusive")

    def test_invalid_rejection_detail_inconclusive(self):
        item = record()
        for side in item["sides"].values():
            side["load"] = {"accepted": False, "rejection_reason": [], "load_effect": {}}
        self.assertEqual(MODULE.compare_case(item)["verdict"], "inconclusive")

    def test_json_types_are_compared_recursively(self):
        for candidate_value in (1, 1.0):
            with self.subTest(candidate_value=candidate_value):
                item = record()
                item["sides"]["reference"]["transactions"][0]["observations"] = {
                    "nested": [True, {"flag": True}]}
                item["sides"]["candidate"]["transactions"][0]["observations"] = {
                    "nested": [candidate_value, {"flag": candidate_value}]}
                self.assertEqual(MODULE.compare_case(item)["verdict"], "different")

    def test_schema_version_requires_exact_integer(self):
        for version in (True, 1.0):
            with self.subTest(version=version):
                item = record()
                item["schema_version"] = version
                self.assertEqual(MODULE.compare_case(item)["verdict"], "inconclusive")

    def test_cli_rejects_type_confusion_probes(self):
        probes = []
        item = record()
        item["sides"]["reference"]["transactions"][0]["observations"] = {"x": True}
        item["sides"]["candidate"]["transactions"][0]["observations"] = {"x": 1}
        probes.append((item, "different"))
        for version in (True, 1.0):
            item = record()
            item["schema_version"] = version
            probes.append((item, "inconclusive"))
        for item, expected in probes:
            with self.subTest(expected=expected, version=item["schema_version"]):
                run = subprocess.run(
                    [sys.executable, "-B", str(PATH), "-"], input=json.dumps(item) + "\n",
                    text=True, capture_output=True, check=True)
                self.assertEqual(json.loads(run.stdout)["verdict"], expected)


if __name__ == "__main__":
    unittest.main()
