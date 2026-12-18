import tempfile
import unittest
from pathlib import Path

from engine_stage import encode, invocation_ledger
from engine_stage import assess_stage_output


class EngineStageTests(unittest.TestCase):
    def test_stage_output_assessment_requires_complete_ordered_transcript(self):
        from adapter import parse_fixture
        case = parse_fixture(b'''tests:\n- test_id: x\n  stages:\n  - input: {method: GET, data: abc}\n  - input: {method: GET}\n''')[0]
        good = (b"LOAD\tok\t1\nSTAGE\t0\tHEADERS\tContinue\t\n"
                b"STAGE\t0\tBODY\tContinue\t\nSTAGE\t0\tLOGGING\tContinue\taudit=false\t\n"
                b"STAGE\t1\tHEADERS\tContinue\t\nSTAGE\t1\tLOGGING\tContinue\taudit=false\t\n")
        self.assertTrue(assess_stage_output(case, good)["complete"])
        reordered = good.replace(
            b"STAGE\t0\tHEADERS\tContinue\t\nSTAGE\t0\tBODY",
            b"STAGE\t0\tBODY\tContinue\t\nSTAGE\t0\tHEADERS")
        assessed = assess_stage_output(case, reordered)
        self.assertFalse(assessed["complete"])
        self.assertEqual([row["phase"] for row in assessed["ordered_phase_outcomes"]],
                         ["BODY", "HEADERS", "LOGGING", "HEADERS", "LOGGING"])
        repeated = good.replace(b"STAGE\t0\tBODY\tContinue\t\n",
                                b"STAGE\t0\tBODY\tContinue\t\nSTAGE\t0\tBODY\tContinue\t\n")
        repeated_assessment = assess_stage_output(case, repeated)
        self.assertFalse(repeated_assessment["complete"])
        self.assertEqual([row["phase"] for row in repeated_assessment["ordered_phase_outcomes"]].count("BODY"), 2)
        for bad in (
            good[:-1],
            good.replace(b"STAGE\t1\tLOGGING", b"STAGE\t1\tHEADERS"),
            good + b"STAGE\t9\tHEADERS\tContinue\t\n",
            good + b"STAGE\t1\tLOGGING\tContinue\t\n",
            good.replace(b"LOAD\tok\t1", b"LOAD\terror\tload failed"),
            good.replace(b"STAGE\t0\tBODY\tContinue", b"STAGE\t0\tBODY\terror"),
            good.replace(b"STAGE\t0\tHEADERS\tContinue", b"STAGE\t0\tBOGUS\tContinue"),
            good + b"STAGE\t0\tHEADERS\tContinue\t\n",
        ):
            self.assertFalse(assess_stage_output(case, bad)["complete"], bad)
        malformed = good.replace(b"LOAD\tok\t1", b"LOAD\tok\t\xff")
        self.assertIn("stdout contains malformed UTF-8", assess_stage_output(case, malformed)["problems"])
        partial = b"LOAD\terror\tfailed\nSTAGE\t0\tHEADERS\terror\tcall failed\n"
        assessment = assess_stage_output(case, partial)
        self.assertFalse(assessment["complete"])
        self.assertIn("LOAD\terror\tfailed", assessment["diagnostic_records"])

    def test_encodes_uri_ordered_duplicate_and_empty_headers_and_body(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "fixture.yaml"
            fixture.write_text('''tests:\n- test_id: 1\n  stages:\n  - input:\n      method: POST\n      uri: /fruit?q=pear\n      version: HTTP/1.1\n      headers:\n      - [X-Label, ""]\n      - [X-Label, color]\n      data: pear\n''')
            wire, unsupported = encode(b"rules", fixture, "1")
        self.assertEqual(unsupported, [])
        self.assertEqual(wire.decode().splitlines(), [
            "RULES\t72756c6573",
            "STAGE\t0\t504f5354\t2f66727569743f713d70656172\t485454502f312e31",
            "HEADER\t0\t582d4c6162656c\t",
            "HEADER\t0\t582d4c6162656c\t636f6c6f72",
            "BODY\t0\t70656172",
        ])


    def test_invocation_ledger_distinguishes_absent_empty_and_nonempty_body(self):
        from adapter import parse_fixture
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "synthetic.yaml"
            fixture.write_text('''tests:\n- test_id: x\n  stages:\n  - input: {method: GET}\n  - input: {method: GET, data: ""}\n  - input: {method: GET, data: pear}\n''')
            case = parse_fixture(fixture.read_bytes(), fixture.name)[0]
        ledger = invocation_ledger(case, "STAGE\t0\tHEADERS\tContinue\t\nSTAGE\t0\tLOGGING\tContinue\taudit=unavailable\t\n")
        body_rows = [row for row in ledger if row["phase"] == "BODY"]
        self.assertEqual([row["status"] for row in body_rows], ["not_called", "not_called", "unobserved"])
        self.assertNotEqual(body_rows[0]["reason"], body_rows[1]["reason"])
        self.assertEqual(body_rows[2]["reason"], "no bridge observation")
        self.assertEqual([row["call_index"] for row in ledger], list(range(len(ledger))))
        self.assertEqual(ledger[0]["status"], "outcome")

    def test_raw_binary_request_is_recorded_as_body_invocation(self):
        import base64
        from adapter import parse_fixture
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "raw.yaml"
            raw = b"POST / HTTP/1.1\r\n\r\n\xff\x00"
            fixture.write_text(f"tests:\n- test_id: x\n  stages:\n  - input:\n      encoded_request: {base64.b64encode(raw).decode()}\n")
            case = parse_fixture(fixture.read_bytes())[0]
        ledger = invocation_ledger(case, "STAGE\t0\tBODY\tContinue\t\n")
        body = next(row for row in ledger if row["phase"] == "BODY")
        self.assertEqual(body["status"], "outcome")

    def test_eligible_missing_row_is_unobserved_not_not_called(self):
        from adapter import parse_fixture
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "case.yaml"
            fixture.write_text('''tests:\n- test_id: x\n  stages:\n  - input: {method: GET}\n''')
            case = parse_fixture(fixture.read_bytes(), fixture.name)[0]
        ledger = invocation_ledger(case, "")
        self.assertEqual(ledger[0]["status"], "unobserved")
        self.assertEqual(ledger[0]["reason"], "no bridge observation")
        self.assertEqual(ledger[-1]["status"], "unobserved")

    def test_bridge_caller_error_and_unknown_status_are_not_successful_outcomes(self):
        from adapter import parse_fixture
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "case.yaml"
            fixture.write_text('''tests:\n- test_id: x\n  stages:\n  - input: {method: GET}\n''')
            case = parse_fixture(fixture.read_bytes(), fixture.name)[0]
        ledger = invocation_ledger(case, "STAGE\t0\tHEADERS\terror\tcaller_error\nSTAGE\t0\tLOGGING\tunexpected\n")
        self.assertEqual(ledger[0]["status"], "error")
        self.assertEqual(ledger[0]["result"], "caller_error")
        self.assertEqual(ledger[-1]["status"], "error")
        self.assertIn("unrecognized bridge status", ledger[-1]["result"])

    def test_empty_original_id_lists_are_ignored_by_go_ftw(self):
        from engine_stage import stage_predicate_dispositions
        assessment = {"complete": True, "stored_log_ids": {0: []}}
        for key in ("expect_ids", "no_expect_ids"):
            with self.subTest(key=key):
                result = stage_predicate_dispositions(
                    {"log": {key: []}}, True, assessment, 0)
                self.assertEqual(len(result), 1)
                self.assertEqual(result[0]["disposition"], "passed")
                self.assertEqual(result[0]["expected"], [])

    def test_nonempty_plural_original_id_predicates_use_pinned_all_none_semantics(self):
        from engine_stage import stage_predicate_dispositions
        result = stage_predicate_dispositions(
            {"log": {"expect_ids": [911100]}}, True,
            {"complete": True, "stored_log_ids": {0: [911100]}}, 0)
        self.assertEqual(len(result), 1)
        self.assertEqual(result[0]["disposition"], "passed")
        missing_member = stage_predicate_dispositions(
            {"log": {"expect_ids": [911100, 911101]}}, True,
            {"complete": True, "stored_log_ids": {0: [911100]}}, 0)
        self.assertEqual(missing_member[0]["disposition"], "passed")
        self.assertEqual(missing_member[0]["aggregate_disposition"], "failed")
        absent = stage_predicate_dispositions(
            {"log": {"no_expect_ids": [911100, 911101]}}, True,
            {"complete": True, "stored_log_ids": {0: [911100]}}, 0)
        self.assertEqual(absent[0]["disposition"], "failed")
        self.assertEqual(absent[0]["aggregate_disposition"], "failed")

    def test_plural_predicates_retain_element_evidence_and_whole_list_verdict(self):
        from engine_stage import stage_predicate_dispositions
        complete = {"complete": True, "stored_log_ids": {0: [41, 99]}}
        partial = stage_predicate_dispositions(
            {"log": {"expect_ids": [41, 42]}}, True, complete, 0)
        self.assertEqual([row["disposition"] for row in partial], ["passed", "failed"])
        self.assertEqual([row["aggregate_disposition"] for row in partial], ["failed", "failed"])
        self.assertEqual([row["element_index"] for row in partial], [0, 1])
        none = stage_predicate_dispositions(
            {"log": {"no_expect_ids": [42, 43]}}, True, complete, 0)
        self.assertEqual([row["disposition"] for row in none], ["passed", "passed"])
        self.assertEqual([row["aggregate_disposition"] for row in none], ["passed", "passed"])
        forbidden = stage_predicate_dispositions(
            {"log": {"no_expect_ids": [42, 99]}}, True, complete, 0)
        self.assertEqual([row["disposition"] for row in forbidden], ["passed", "failed"])
        self.assertEqual([row["aggregate_disposition"] for row in forbidden], ["failed", "failed"])

    def test_unsupported_fields_and_assertions_are_not_hidden(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "fixture.yaml"
            fixture.write_text('''tests:\n- test_id: x\n  stages:\n  - input: {method: GET, response_body: ignored}\n    output: {status: 403}\n''')
            _, unsupported = encode(b"", fixture, "x")
        self.assertEqual(unsupported, ["stage_0:response_body", "stage_0:assertions_not_evaluated"])

    def test_malformed_headers_fail_loudly(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "fixture.yaml"
            fixture.write_text('''tests:\n- test_id: x\n  stages:\n  - input: {method: GET, headers: [not-a-pair]}\n''')
            with self.assertRaisesRegex(ValueError, "malformed header pair"):
                encode(b"", fixture, "x")

    def test_response_status_round_trips_numeric_status_and_response_fields(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "fixture.yaml"
            fixture.write_text('''tests:\n- test_id: x\n  stages:\n  - input: {method: GET, response_status: 200, response_headers: [[X, ok]], response_body: fine}\n''')
            wire, unsupported = encode(b"", fixture, "x")
            from adapter import parse_fixture
            stage = parse_fixture(fixture.read_bytes())[0].stages[0]
        self.assertEqual(stage.input["response_status"], 200)
        self.assertEqual(wire.decode().splitlines()[-3:], [
            "RESPONSE_STATUS\t0\t200", "RESPONSE_HEADER\t0\t58\t6f6b", "RESPONSE_BODY\t0\t66696e65"])
        self.assertEqual(unsupported, [])

    def test_prepared_stages_keep_distinct_identity_and_empty_expectation(self):
        from engine_stage import stage_expectations
        from adapter import parse_fixture
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "synthetic-fruit.yaml"
            fixture.write_text('''rule_id: fruit-demo\ntests:\n- test_id: apples\n  stages:\n  - input: {method: GET, headers: {X-Fruit: apple}, extension: {unknown: seed}}\n    output: {}\n  - input: {method: POST, data: pear}\n    output: {status: 202}\n''')
            cases = parse_fixture(fixture.read_bytes(), fixture.name)
            prepared = stage_expectations(cases[0])
            wire, unsupported = encode(b"", fixture, "apples")
        self.assertEqual([stage["stage_index"] for stage in prepared], [0, 1])
        self.assertEqual([stage["rule_id"] for stage in prepared], ["fruit-demo"] * 2)
        self.assertEqual(prepared[0]["expectation"], {})
        self.assertEqual(prepared[0]["assertion_status"], "not_evaluated")
        self.assertEqual(prepared[1]["expectation"], {"status": 202})
        self.assertTrue(prepared[0]["expectation_present"])
        self.assertIn("stage_0:input.extension.unknown", unsupported)


if __name__ == "__main__":
    unittest.main()
