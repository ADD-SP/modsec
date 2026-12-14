"""Wire framing regression tests for exact rule bytes and record boundaries."""
import unittest
import importlib.util
from pathlib import Path

SPEC = importlib.util.spec_from_file_location("run_rust_batch", Path(__file__).with_name("run_rust_batch.py"))
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
frame = MODULE.frame


class RustBatchFrameTests(unittest.TestCase):
    def test_multiline_rules_are_individually_exact_utf8_fields(self):
        case = {"rules": ["SecRuleEngine On", 'SecRule X "@streq café" "id:1,phase:1,pass"'],
                "request": {"method": "GET", "uri": "/", "headers": {}}}
        fields = frame(case).split("\t")
        self.assertEqual(fields[:3], ["2", b"SecRuleEngine On".hex(), 'SecRule X "@streq café" "id:1,phase:1,pass"'.encode().hex()])
        self.assertEqual(fields[3:], [b"GET".hex(), b"/".hex(), "0"])

    def test_separate_cases_have_independent_frames(self):
        def case(method):
            return {"rules": ["SecRuleEngine On"], "request": {"method": method, "uri": "/", "headers": {}}}
        first, second = frame(case("POST")), frame(case("GET"))
        self.assertNotEqual(first, second)
        self.assertEqual(first.split("\t")[0], "1")
        self.assertEqual(second.split("\t")[0], "1")


if __name__ == "__main__":
    unittest.main()
