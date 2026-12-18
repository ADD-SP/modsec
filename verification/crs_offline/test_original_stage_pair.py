import hashlib
import json
import tempfile
import unittest
from unittest.mock import patch
from pathlib import Path

from original_stage_pair import (SourceError, _expectation_result, materialize_test,
                                 read_inventory, run as run_stage_pair)
from paired_report import _assertions
from inventory import inventory as generate_inventory


def stage(index, source_input, expectation=None, expectation_present=True):
    return {"ordinal": index,
            "identity": {"path": "fixture.yaml", "sha256": "a" * 64,
                         "ordinal": 0, "stage_ordinal": index},
            "input": source_input, "expectation": expectation,
            "expectation_present": expectation_present}


class OriginalStagePairTests(unittest.TestCase):
    def test_receipt_binding_kats_valid_stale_unrelated_and_absent(self):
        """A receipt binds profile configuration only; it never asserts live host facts."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "fixture.yaml"
            source.write_text("tests:\n  - test_id: 1\n    stages:\n      - input:\n          method: GET\n          uri: /\n")
            manifest = root / "inventory.json"
            manifest.write_text(json.dumps(generate_inventory(root)))
            profile = root / "profile.conf"
            profile.write_text("SecRuleEngine On\n")
            receipt = root / "receipt.json"

            def write_receipt(path=profile):
                raw = path.resolve()
                payload = {"status": "materialized", "effective_profile_path": str(raw),
                           "effective_profile_sha256": hashlib.sha256(raw.read_bytes()).hexdigest(),
                           "tree_fingerprint": "a" * 64}
                receipt.write_text(json.dumps(payload))

            write_receipt()
            # The source's default response/transport details are not represented by
            # this fixture; execution is correctly held, while receipt binding is KAT'd.
            selected = {"identity": {"sha256": hashlib.sha256(source.read_bytes()).hexdigest()},
                        "stages": [{"identity": {"path": "fixture.yaml", "sha256": "a" * 64,
                                                  "ordinal": 0, "stage_ordinal": 0},
                                    "input": {"method": "GET", "uri": "/"},
                                    "expectation": None, "expectation_present": False}]}
            with patch("original_stage_pair.read_inventory", return_value=({}, selected)):
                valid = run_stage_pair(manifest, root, "fixture.yaml", 0, Path("rust"),
                                       Path("native"), root / "valid", profile, Path("runner"), receipt)
            self.assertEqual(valid["host_receipt"]["effective_profile_sha256"],
                             hashlib.sha256(profile.read_bytes()).hexdigest())
            self.assertFalse(valid["effective_host_claim"])
            self.assertEqual(valid["observations"][0]["dispatch"], "held")
            self.assertTrue(valid["paired_actual_stage_count"] == 0)

            stale_profile = root / "stale.conf"
            stale_profile.write_text("SecRuleEngine Off\n")
            with self.assertRaisesRegex(SourceError, "absent or invalid"):
                run_stage_pair(manifest, root, "fixture.yaml", 0, Path("rust"),
                               Path("native"), root / "stale", profile, Path("runner"),
                               root / "missing.json")
            write_receipt(stale_profile)
            with self.assertRaisesRegex(SourceError, "stale or unrelated"):
                run_stage_pair(manifest, root, "fixture.yaml", 0, Path("rust"),
                               Path("native"), root / "unrelated", profile, Path("runner"), receipt)
            with patch("original_stage_pair.read_inventory", return_value=({}, selected)):
                absent = run_stage_pair(manifest, root, "fixture.yaml", 0, Path("rust"),
                                        Path("native"), root / "absent", profile, Path("runner"))
            self.assertIsNone(absent["host_receipt"])
            self.assertEqual(absent["paired_actual_stage_count"], 0)

    def test_materializes_ftw_defaults_and_albedo_response_without_mutating_original(self):
        source_input = {"method": "GET", "uri": "/ordinary", "version": "HTTP/1.1",
                        "headers": {"Z-Header": "last", "A-Header": "first"}}
        test = {"stages": [stage(0, source_input, {"log": {"no_expect_ids": [911100]}})]}
        records, details, stage_wire, bridge_case = materialize_test(test)
        self.assertEqual(records, [])
        self.assertEqual(details[0]["host_plan"]["source"], "albedo-0.3.0:server.handleDefault/non-reflection")
        self.assertIn("net_http_generated_headers_exact_values_and_order",
                      details[0]["host_plan"]["materialization_unsupported"])
        self.assertEqual(details[0]["host_plan"]["phases"], [
            "REQUEST_HEADERS", "RESPONSE_HEADERS", "RESPONSE_BODY", "LOGGING"])
        self.assertEqual(details[0]["dispatch"], "held")
        self.assertIn("response_materialization_unsupported:net_http_generated_headers_exact_values_and_order",
                      details[0]["hold_reasons"])
        self.assertIn("response_materialization_unsupported:wire_framing_connection_and_date_timing",
                      details[0]["hold_reasons"])
        self.assertEqual(details[0]["source_input"], source_input)
        self.assertIn("connection_local_address_is_adapter_metadata", details[0]["hold_reasons"])
        self.assertIsNone(bridge_case)
        self.assertEqual(stage_wire, b"")

    def test_explicit_mismatching_response_is_preserved_in_engine_record(self):
        source_input = {"method": "GET", "uri": "/ordinary", "response_status": 503,
                        "response_headers": [["X-Actual", "yes"]], "response_body": "actual"}
        test = {"stages": [stage(0, source_input, {"status": 200})]}
        records, details, _, _ = materialize_test(test)
        self.assertEqual(records, [])
        self.assertEqual(details[0]["dispatch"], "held")
        self.assertEqual(details[0]["source_input"], source_input)
        self.assertEqual(details[0]["host_plan"]["status"], 503)
        downstream = _expectation_result({"status": 200}, True, [], details[0]["host_plan"]["status"])
        self.assertEqual(downstream[0]["result"], "held")
        self.assertNotEqual(downstream[0]["result"], "pass")

    def test_materializes_standard_post_defaults_and_retains_body(self):
        source_input = {"method": "POST", "uri": "/submit", "data": "x=1",
                        "headers": {"Content-Type": "application/x-www-form-urlencoded"}}
        test = {"stages": [stage(0, source_input)]}
        records, details, stage_wire, bridge_case = materialize_test(test)
        self.assertEqual(records, [])
        self.assertIn("wire_framing_connection_and_date_timing",
                      details[0]["host_plan"]["materialization_unsupported"])
        self.assertEqual(details[0]["dispatch"], "held")
        self.assertIsNone(bridge_case)
        self.assertEqual(stage_wire, b"")

    def test_unsupported_source_fields_are_held_without_execution_or_stage_drop(self):
        test = {"stages": [stage(0, {"method": "GET", "uri": "/", "oracle_hook": "no"})]}
        records, details, stage_wire, bridge_case = materialize_test(test)
        self.assertEqual(records, [])
        self.assertEqual(len(details), 1)
        self.assertEqual(details[0]["dispatch"], "held")
        self.assertIn("unsupported_input:oracle_hook", details[0]["hold_reasons"])
        self.assertIsNone(bridge_case)
        self.assertEqual(stage_wire, b"")

    def test_empty_expectations_and_unsupported_families_do_not_become_pass(self):
        self.assertEqual(_expectation_result({"log": {"no_expect_ids": []}}, True, [], 200)[0]["result"], "pass")
        result = _expectation_result({"status": 200, "response_contains": "ok"}, True, [], 200)
        self.assertEqual([item["result"] for item in result], ["held", "held"])
        self.assertEqual(_expectation_result(None, False, [], 200)[0]["result"], "held")

    def test_nonempty_plural_log_assertion_uses_complete_all_members_result(self):
        result = _assertions({"log": {"expect_ids": [911100]}}, [911100])
        self.assertEqual(len(result), 1)
        self.assertEqual(result[0]["disposition"], "passed")
        self.assertEqual(_assertions({"log": {"expect_ids": [911100, 911101]}}, [911100])[0]["disposition"], "failed")

    def test_source_binding_checks_manifest_hash_original_bytes_and_stage_identity(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            original = b"tests:\n  - test_id: 1\n    stages:\n      - input:\n          method: GET\n          uri: /\n"
            digest = hashlib.sha256(original).hexdigest()
            (root / "fixture.yaml").write_bytes(original)
            inventory = generate_inventory(root)
            manifest = root / "inventory.json"
            manifest.write_text(json.dumps(inventory, ensure_ascii=False, indent=2) + "\n")
            loaded, selected = read_inventory(manifest, root, "fixture.yaml", 0,
                                               hashlib.sha256(manifest.read_bytes()).hexdigest())
            self.assertEqual(loaded, inventory)
            self.assertEqual(selected["identity"]["ordinal"], 0)
            manifest.write_text(json.dumps({**inventory, "files": []}))
            with self.assertRaisesRegex(SourceError, "inventory SHA-256 mismatch"):
                read_inventory(manifest, root, "fixture.yaml", 0, "0" * 64)
            changed = json.dumps({**inventory, "files": []})
            manifest.write_text(changed)
            with self.assertRaisesRegex(SourceError, "file set differs"):
                read_inventory(manifest, root, "fixture.yaml", 0,
                               hashlib.sha256(changed.encode()).hexdigest())
            tampered = json.loads(json.dumps(inventory))
            tampered["files"][0]["tests"][0]["stages"][0]["input"]["uri"] = "/tampered"
            encoded = json.dumps(tampered, ensure_ascii=False, indent=2).encode() + b"\n"
            manifest.write_bytes(encoded)
            with self.assertRaisesRegex(SourceError, "input differs.*quarantined"):
                read_inventory(manifest, root, "fixture.yaml", 0,
                               hashlib.sha256(encoded).hexdigest())

    def test_yaml_literal_block_semantics_bind_without_normalization(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "fixture.yaml").write_text(
                "tests:\n  - test_id: 1\n    stages:\n      - input:\n          method: POST\n          uri: /\n          data: |\n            first\n\n            second\n")
            original_semantics = generate_inventory(root)
            original_semantics["files"][0]["tests"][0]["stages"][0]["input"]["data"] = "first\n\nsecond\n"
            encoded = json.dumps(original_semantics, ensure_ascii=False, indent=2).encode() + b"\n"
            manifest = root / "inventory.json"
            manifest.write_bytes(encoded)
            loaded, selected = read_inventory(
                manifest, root, "fixture.yaml", 0,
                hashlib.sha256(encoded).hexdigest())
            self.assertEqual(loaded, original_semantics)
            self.assertEqual(selected["stages"][0]["input"]["data"],
                             "first\n\nsecond\n")


if __name__ == "__main__":
    unittest.main()
