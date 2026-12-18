"""Known-answer tests for the quarantined inventory comparator."""
import json
import tempfile
import unittest
from pathlib import Path

from compare_disputed_inventory import field_result


class FieldClassificationTests(unittest.TestCase):
    def test_exact_value(self):
        self.assertEqual(field_result(7, 7)["disposition"], "equal")

    def test_whitespace_is_separate_from_scalar_difference(self):
        self.assertEqual(field_result("GET ", "GET")["disposition"], "whitespace_only")
        self.assertEqual(field_result("GET", "POST")["disposition"], "scalar_mismatch")

    def test_unknown_and_type_mismatch_remain_evidence(self):
        self.assertEqual(field_result({"$missing": True}, "GET")["disposition"], "unknown")
        self.assertEqual(field_result(1, "1")["disposition"], "scalar_type_mismatch")


if __name__ == "__main__":
    unittest.main()
