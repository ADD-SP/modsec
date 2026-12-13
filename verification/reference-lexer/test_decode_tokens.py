import base64
import unittest

from decode_tokens import decode


class ExactByteSpanTests(unittest.TestCase):
    def test_rejects_empty_capture_instead_of_reporting_empty_success(self):
        with self.assertRaisesRegex(ValueError, "observation stream is empty"):
            decode(b"SecRule", [])

    def test_utf8_span_uses_byte_columns_and_half_open_offsets(self):
        source = 'é id\nβ'.encode()
        events = [
            {"kind": "token", "symbol": "IDENT", "line": 1, "column": 4,
             "end_line": 1, "end_column": 6},
            {"kind": "token", "symbol": "IDENT", "line": 2, "column": 1,
             "end_line": 2, "end_column": 3},
        ]
        matches = [
            {"kind": "raw_match", "start": 0, "end": 2, "hex": "c3a9"},
            {"kind": "raw_match", "start": 3, "end": 5, "hex": "6964"},
            {"kind": "raw_match", "start": 6, "end": 8, "hex": "ceb2"},
        ]
        first, second = decode(source, events, matches)
        self.assertEqual((first["start"], first["end"]), (3, 5))
        self.assertEqual(base64.b64decode(first["matched_bytes_b64"]), b"id")
        self.assertEqual(first["scanner_matches"], [matches[1]])
        self.assertEqual(base64.b64decode(second["matched_bytes_b64"]), "β".encode())

    def test_uses_final_raw_scanner_match_not_leading_ignored_whitespace(self):
        source = b" ARGS"
        event = {"kind": "token", "symbol": "VARIABLE_ARGS", "line": 1,
                 "column": 1, "end_line": 1, "end_column": 6}
        matches = [
            {"kind": "raw_match", "start": 0, "end": 1, "hex": "20"},
            {"kind": "raw_match", "start": 1, "end": 5, "hex": "41524753"},
        ]
        decoded = decode(source, [event], matches)[0]
        self.assertEqual((decoded["start"], decoded["end"]), (1, 5))
        self.assertEqual(base64.b64decode(decoded["matched_bytes_b64"]), b"ARGS")
        self.assertEqual(decoded["exact_scanner_match"], matches[1])

    def test_rejects_out_of_source_location(self):
        with self.assertRaises(ValueError):
            decode(b"x", [{"kind": "token", "line": 2, "column": 1,
                           "end_line": 2, "end_column": 3}])

    def test_rejects_unselected_scanner_match_beyond_source(self):
        event = {"kind": "token", "symbol": "IDENT", "line": 1, "column": 1,
                 "end_line": 1, "end_column": 2}
        matches = [{"kind": "raw_match", "start": 0, "end": 1, "hex": "78"},
                   {"kind": "raw_match", "start": 1, "end": 2, "hex": "79"}]
        with self.assertRaisesRegex(ValueError, "range exceeds source"):
            decode(b"x", [event], matches)

    def test_rejects_unselected_scanner_payload_mismatch(self):
        event = {"kind": "token", "symbol": "IDENT", "line": 1, "column": 1,
                 "end_line": 1, "end_column": 2}
        matches = [{"kind": "raw_match", "start": 0, "end": 1, "hex": "78"},
                   {"kind": "raw_match", "start": 1, "end": 2, "hex": "7a"}]
        with self.assertRaisesRegex(ValueError, "do not match source"):
            decode(b"xy", [event], matches)

    def test_accepts_all_valid_scanner_records_even_when_unselected(self):
        event = {"kind": "token", "symbol": "IDENT", "line": 1, "column": 1,
                 "end_line": 1, "end_column": 2}
        matches = [{"kind": "raw_match", "start": 0, "end": 1, "hex": "78"}]
        self.assertEqual(decode(b"x", [event], matches)[0]["scanner_matches"], matches)


if __name__ == "__main__":
    unittest.main()
