"""Known-answer and boundary tests for local FTW stage materialization."""
from __future__ import annotations

import unittest

from adapter import FixtureError, evaluate_log_ids, evaluate_status, parse_fixture, materialize_request, header_string


class AdapterTests(unittest.TestCase):
    def test_go_ftw_defaults_and_encoded_raw_request(self) -> None:
        import base64
        self.assertEqual(materialize_request({}), {"method": "GET", "uri": "/status/200", "version": "HTTP/1.1"})
        raw = b"PATCH /raw?q=1 HTTP/1.0\r\nX-One: value\r\nX-One: again\r\nX-Raw: \xff\r\nContent-Length: 3\r\n\r\n\xff\x00a"
        parsed = materialize_request({"encoded_request": base64.b64encode(raw).decode()})
        self.assertEqual((parsed["method"], parsed["uri"], parsed["version"]), ("PATCH", "/raw?q=1", "HTTP/1.0"))
        self.assertEqual(parsed["headers"], [["X-One", b"value"], ["X-One", b"again"], ["X-Raw", b"\xff"], ["Content-Length", b"3"]])
        self.assertEqual(parsed["data_bytes"], b"\xff\x00a")
        self.assertEqual(header_string(123), "123")

    def test_encoded_request_rejects_conflicting_body_and_bad_framing(self) -> None:
        import base64
        for raw, extra in ((b"GET / HTTP/1.1\r\nBadHeader\r\n\r\n", {}),
                           (b"GET / HTTP/1.1\r\n\r\nbody", {"data": "other"})):
            value = {"encoded_request": base64.b64encode(raw).decode(), **extra}
            with self.assertRaises(FixtureError):
                materialize_request(value)

    def test_encoded_request_is_authoritative_over_structured_fields(self) -> None:
        import base64
        raw = b"PUT /wire HTTP/1.0\r\nX-Wire: first\r\nX-Wire: second\r\n\r\n\xff"
        result = materialize_request({"encoded_request": base64.b64encode(raw).decode(),
            "method": "GET", "uri": "/structured", "version": "HTTP/1.1",
            "headers": [["X-Structured", "ignored"]]})
        self.assertEqual((result["method"], result["uri"], result["version"]),
                         ("PUT", "/wire", "HTTP/1.0"))
        self.assertEqual(result["headers"], [["X-Wire", b"first"], ["X-Wire", b"second"]])
        self.assertEqual(result["data_bytes"], b"\xff")

    def test_preserves_order_absence_bytes_response_and_predictions(self) -> None:
        source = b'''rule_id: 42\ntests:\n- test_id: case-a\n  stages:\n  - input:\n      method: POST\n      uri: "/caf\\u00e9"\n      data: "a\\x00b"\n      response_status: "200 OK"\n      dest_addr: 127.0.0.1\n    output:\n      log:\n        expect_ids: [42]\n        no_expect_ids: [43]\n  - input: {method: GET}\n    output: {status: 200}\n'''
        cases = parse_fixture(source, "known.yaml")
        self.assertEqual(len(cases), 1)
        self.assertEqual([s.index for s in cases[0].stages], [0, 1])
        first, second = cases[0].stages
        self.assertEqual(first.request_bytes["uri"], "/café".encode())
        self.assertEqual(first.request_bytes["data"], b"a\x00b")
        self.assertEqual(first.response_bytes["response_status"], b"200 OK")
        self.assertEqual(first.input["dest_addr"], "127.0.0.1")  # data only, never contacted
        self.assertNotIn("version", second.input)
        self.assertEqual(first.predictions["log"]["expect_ids"], [42])
        self.assertEqual(evaluate_log_ids(first.predictions, {42}), [])
        self.assertEqual(evaluate_log_ids(first.predictions, set()), [
            "expect_ids 42: absent"])
        self.assertEqual(evaluate_log_ids(first.predictions, None), [
            "expect_ids 42: missing observation", "no_expect_ids 43: missing observation"])

    def test_log_expectation_shapes_and_observed_stage(self) -> None:
        predicates = {"log": {"expect_id": "42", "no_expect_id": 43}}
        self.assertEqual(evaluate_log_ids(predicates, {42}), [])
        self.assertEqual(evaluate_log_ids(predicates, {43}), [
            "expect_id 42: absent", "no_expect_id 43: present"])
        self.assertEqual(evaluate_log_ids(predicates, set()), [
            "expect_id 42: absent"])

    def test_rejects_malformed_shape_and_nontext_request_bytes(self) -> None:
        with self.assertRaisesRegex(FixtureError, "expected sequence"):
            parse_fixture(b"tests: nope\n")
        with self.assertRaisesRegex(FixtureError, "expected text"):
            parse_fixture(b"tests: [{test_id: 1, stages: [{input: {method: 3}}]}]")

    def test_rejects_nonsequence_cases_and_stages(self) -> None:
        for raw in (b"tests: 1\n", b"tests: [{stages: 1}]\n"):
            with self.subTest(raw=raw), self.assertRaisesRegex(FixtureError, "expected sequence"):
                parse_fixture(raw, "bad-shape.yaml")

    def test_yaml_block_scalar_bytes_follow_blank_line_chomping_and_indent_rules(self) -> None:
        raw = b'''tests:
- test_id: blocks
  stages:
  - input:
      data: |-
        first

          indented
        last
      body: |+
        kept

'''
        case, = parse_fixture(raw, "block.yaml")
        values = case.stages[0].input
        self.assertEqual(values["data"], "first\n\n  indented\nlast")
        self.assertEqual(values["body"], "kept\n\n")
        self.assertEqual(case.stages[0].request_bytes["data"], b"first\n\n  indented\nlast")

    def test_rejects_invalid_log_ids(self) -> None:
        for value in ("oops", ["oops"], True):
            predictions = {"log": {"expect_id": value}}
            with self.subTest(value=value), self.assertRaisesRegex(FixtureError, "output.log.expect_id"):
                evaluate_log_ids(predictions, set())

    def test_status_requires_observation_and_compares_exactly(self) -> None:
        pred = {"status": 403}
        self.assertEqual(evaluate_status(pred, None),
                         {"expected": 403, "observed": None, "result": "missing_observation"})
        self.assertEqual(evaluate_status(pred, 403),
                         {"expected": 403, "observed": 403, "result": "pass"})
        self.assertEqual(evaluate_status(pred, 200),
                         {"expected": 403, "observed": 200, "result": "fail"})
        with self.assertRaisesRegex(FixtureError, "invalid HTTP status"):
            evaluate_status({"status": True}, None)

    def test_no_predictions_and_unknown_predicates_are_not_fabricated(self) -> None:
        self.assertEqual(evaluate_log_ids(None, set()), [])
        case, = parse_fixture(b"rule_id: 1\ntests: [{test_id: 1, stages: [{input: {}, output: {status: 403}}]}]")
        self.assertEqual(case.stages[0].predictions, {"status": 403})

    def test_status_requires_observation_and_compares_exactly(self) -> None:
        pred = {"status": 403}
        self.assertEqual(evaluate_status(pred, None),
                         {"expected": 403, "observed": None, "result": "missing_observation"})
        self.assertEqual(evaluate_status(pred, 403),
                         {"expected": 403, "observed": 403, "result": "pass"})
        self.assertEqual(evaluate_status(pred, 200),
                         {"expected": 403, "observed": 200, "result": "fail"})
        with self.assertRaisesRegex(FixtureError, "invalid HTTP status"):
            evaluate_status({"status": True}, None)


if __name__ == "__main__":
    unittest.main()
