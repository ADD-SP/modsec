"""Offline tests for Rust replay assertion mappings."""
import pathlib
import sys
import unittest
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import run_rust_batch as batch


class ParserErrorDispositionTests(unittest.TestCase):
    def test_structured_rejection_matches_and_mismatches_regex(self):
        actual = {"kind": "load_rejection", "attempted": "load", "reason": "bad fruit syntax"}
        with mock.patch.object(batch, "pcre_search", return_value=True) as matcher:
            result = batch.assertion_dispositions({"parser_error": "fruit"}, actual)["parser_error"]
        matcher.assert_called_once_with(b"fruit", b"bad fruit syntax")
        self.assertEqual(result["actual"], actual["reason"])
        self.assertEqual(result["disposition"], "matched")
        with mock.patch.object(batch, "pcre_search", return_value=False):
            self.assertEqual(batch.assertion_dispositions({"parser_error": "fruit"}, actual)["parser_error"]["disposition"], "mismatched")

    def test_acceptance_invalid_pattern_and_missing_evidence_are_distinct(self):
        accepted = {"kind": "acceptance"}
        self.assertEqual(batch.assertion_dispositions({"parser_error": "fruit"}, accepted)["parser_error"]["disposition"], "mismatched")
        with mock.patch.object(batch, "pcre_search", side_effect=ValueError("bad regex")):
            invalid = batch.assertion_dispositions({"parser_error": "["}, {"kind": "load_rejection", "attempted": "load", "reason": "rejected"})["parser_error"]
        self.assertEqual(invalid["disposition"], "malformed_input")
        unavailable = batch.assertion_dispositions({"parser_error": "fruit"}, None)["parser_error"]
        self.assertEqual(unavailable["disposition"], "unavailable_evidence")
        with mock.patch.object(batch, "pcre_search", side_effect=OSError("matcher absent")):
            unavailable = batch.assertion_dispositions({"parser_error": "fruit"}, {"kind": "load_rejection", "attempted": "load", "reason": "rejected"})["parser_error"]
        self.assertEqual(unavailable["disposition"], "matcher_unavailable")

    def test_http_status_requires_real_integer_and_continue_has_no_status(self):
        for value in (True, "200"):
            result = batch.assertion_dispositions({"http_code": value}, {"kind": "acceptance", "stages": [{"result": "continue"}]})["http_code"]
            self.assertEqual(result["disposition"], "not_evaluated")
        result = batch.assertion_dispositions({"http_code": 200}, {"kind": "acceptance", "stages": [{"result": "continue"}]})["http_code"]
        self.assertEqual(result["disposition"], "not_evaluated")

    def test_keys_remain_independent(self):
        result = batch.assertion_dispositions({"parser_error": "fruit", "other": 4}, {"kind": "acceptance"})
        self.assertEqual(result["parser_error"]["disposition"], "mismatched")
        self.assertEqual(result["other"]["disposition"], "not_evaluated")


if __name__ == "__main__":
    unittest.main()
