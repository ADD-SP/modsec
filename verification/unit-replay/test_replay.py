import importlib.util
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location("replay", Path(__file__).with_name("replay.py"))
replay = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(replay)


class ExpectationTests(unittest.TestCase):
    def test_fixture_integer_booleans(self):
        self.assertEqual(replay.decode_expectation(0), (False, None))
        self.assertEqual(replay.decode_expectation(1), (True, None))

    def test_invalid_expectations_are_distinct(self):
        for raw in (None, True, False, 2, -1, "1", [], {}):
            with self.subTest(raw=raw):
                self.assertEqual(replay.decode_expectation(raw), (None, "invalid_data_expectation"))

    def test_stream_response_requires_exact_record(self):
        self.assertEqual(replay.parse_stream_response("observed\t0"),
                         {"observation": False, "adapter_error": None})
        self.assertEqual(replay.parse_stream_response("observed\t1"),
                         {"observation": True, "adapter_error": None})
        for malformed in ("observed\tgarbage1", "observed\t10", "observed\t1\textra", "observed\t1\nextra"):
            with self.subTest(output=malformed):
                self.assertEqual(replay.parse_stream_response(malformed),
                                 {"observation": None, "adapter_error": "malformed_adapter_output"})


if __name__ == "__main__":
    unittest.main()
