"""Synthetic lifecycle coverage KATs; no suite files or runner execution."""
import unittest

from lifecycle_coverage import adapt_rust_batch_records, view
from run_rust_batch import parse_observation
from inventory_report import report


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

    def test_retained_rust_producer_ledger_adapter(self):
        # Exercise the retained producer's parser on bounded synthetic output;
        # the wire string and parsed actual are deliberately separate fields.
        raw = ("accepted=true;stages=request_headers=continue|request_body=continue|"
               "response_headers=continue|response_body=continue|logging=continue")
        parsed = parse_observation(raw)
        self.assertEqual(parsed["kind"], "acceptance")
        self.assertEqual([entry["stage"] for entry in parsed["stages"]], [
            "request_headers", "request_body", "response_headers", "response_body", "logging"])
        record = {"path": "fruit.json", "source_file_sha256": "b" * 64, "ordinal": 7,
                  "producer_scope": {"schema": "rust-batch-scope-v3"},
                  "observation": raw, "actual": parsed}
        result = adapt_rust_batch_records([record])
        self.assertTrue(all(row["identity"]["ordinal"] == 7 for row in result["rows"]))
        body = next(r for r in result["rows"] if r["stage_name"] == "request_body")
        self.assertEqual(body["call"]["rows"][0]["status"], "called")
        header = next(r for r in result["rows"] if r["stage_name"] == "request_headers")
        self.assertEqual(header["measurement"]["status"], "missing")
        response = next(r for r in result["rows"] if r["stage_name"] == "response_body")
        self.assertEqual(response["identity"]["stage_ordinal"], 3)
        self.assertEqual(response["call"]["rows"][0]["source_result"]["stage"], "response_body")
        self.assertEqual(result["load"][0]["status"], "success")

    def test_inventory_report_public_api_integrates_real_parser_output(self):
        raw = ("accepted=true;stages=request_headers=continue|request_body=continue|"
               "response_headers=continue|response_body=continue|logging=continue")
        actual = parse_observation(raw)
        digest = "d" * 64
        rust = {"path": "fruit/only.json", "source_file_sha256": digest, "ordinal": 6,
                "producer_scope": {"schema": "rust-batch-scope-v3"},
                "observation": raw, "actual": actual}
        manifest = {"files": [{"tests": [{"identity": {"path": "fruit/only.json",
                    "sha256": digest, "ordinal": 6}}]}]}
        out = report(manifest, [], [rust], {"pairs": {}})
        lifecycle = out["lifecycle_coverage"]
        self.assertIsNone(lifecycle["verdict"])
        self.assertEqual(len(lifecycle["rows"]), 5)
        row = lifecycle["rows"][1]
        self.assertEqual(row["identity"], {"path": "fruit/only.json", "sha256": digest,
                         "ordinal": 6, "stage_ordinal": 1})
        self.assertEqual(row["call"]["rows"][0]["source_result"]["stage"], "request_body")
        self.assertEqual(row["measurement"]["status"], "missing")

    def test_malformed_or_unsupported_producer_rows_are_visible(self):
        result = adapt_rust_batch_records([
            {"producer_scope": {"schema": "unknown-v9"}},
            {"producer_scope": {"schema": "rust-batch-scope-v3"},
             "path": "fruit.json", "source_file_sha256": "c" * 64, "ordinal": 0,
             "actual": {"kind": "stage_execution_error", "attempted": "request_body",
                        "completed": [{"stage": "request_headers"}]},
             "observation": "execution_error\tfruit partial"},
        ])
        self.assertTrue(result["malformed"]["call"])
        by_stage = {row["stage_name"]: row for row in result["rows"]}
        self.assertEqual(by_stage["request_headers"]["call"]["rows"][0]["partial"], True)
        self.assertEqual(by_stage["request_body"]["call"]["rows"][0]["status"], "failed")
        self.assertEqual(by_stage["request_response"] if "request_response" in by_stage else
                         by_stage["response_headers"]["call"]["status"], "missing")
        self.assertEqual(result["load"][0]["status"], "success")

    def test_declaration_envelope_joins_one_based_receipts_without_inventing_schedule(self):
        from lifecycle_coverage import adapt_declaration_envelope
        digest = "e" * 64
        inventory = {"files": [
            {"source": "a/fruit.json", "sha256": digest, "status": "partial",
             "original": 3, "case_failures": [{"ordinal": 2, "error": "synthetic"}]},
            {"source": "b/fruit.json", "sha256": "f" * 64, "status": "empty", "original": 0},
            {"source": "broken.json", "sha256": None, "status": "read_error", "original": None}]}
        native = [{"relative_path": "a/fruit.json", "source_sha256": digest, "ordinal": 0},
                  {"relative_path": "a/fruit.json", "source_sha256": digest, "ordinal": 2}]
        rust = [{"path": "a/fruit.json", "source_file_sha256": digest, "ordinal": 0},
                {"path": "a/fruit.json", "source_file_sha256": digest, "ordinal": 0}]
        result = adapt_declaration_envelope(inventory, native, rust)
        self.assertEqual(result["position_count"], 3)
        self.assertEqual(result["positions"][0]["producer_position_zero_based"], 0)
        self.assertEqual(result["positions"][1]["status"], "declared_invalid_case")
        self.assertEqual(result["positions"][0]["rust"]["status"], "duplicate")
        self.assertEqual(result["positions"][2]["rust"]["status"], "missing")
        self.assertEqual(result["stage_schedule"], "unavailable_without_explicit_stage_declaration")
        self.assertEqual(len(result["problems"]), 1)
        self.assertIsNone(result["verdict"])

    def test_lifecycle_rows_for_undeclared_sources_and_digest_mismatch_are_reported(self):
        from lifecycle_coverage import adapt_declaration_envelope
        declared_digest, changed_digest = "1" * 64, "2" * 64
        inventory = {"files": [{"source": "fruit/a.json", "sha256": declared_digest,
                                 "status": "ok", "original": 1}]}
        native = [{"relative_path": "fruit/absent.json", "source_sha256": "3" * 64,
                   "ordinal": 0},
                  {"relative_path": "fruit/a.json", "source_sha256": changed_digest,
                   "ordinal": 0}]
        rust = [{"path": "fruit/absent.json", "source_file_sha256": "3" * 64,
                 "ordinal": 0},
                {"path": "fruit/a.json", "source_file_sha256": changed_digest,
                 "ordinal": 0}]
        result = adapt_declaration_envelope(inventory, native, rust)
        orphans = result["problems"]
        self.assertEqual(len(orphans), 4)
        self.assertEqual({item["status"] for item in orphans},
                         {"orphan_source_not_in_declarations"})
        self.assertEqual({item["side"] for item in orphans}, {"native", "rust"})
        self.assertEqual(result["positions"][0]["native"]["status"], "missing")
        self.assertEqual(result["positions"][0]["rust"]["status"], "missing")


if __name__ == "__main__":
    unittest.main()
