import base64
import unittest

from decode_tokens import decode


class ExactByteSpanTests(unittest.TestCase):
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
        ]
        first, second = decode(source, events, matches)
        self.assertEqual((first["start"], first["end"]), (3, 5))
        self.assertEqual(base64.b64decode(first["matched_bytes_b64"]), b"id")
        self.assertEqual(first["scanner_matches"], [matches[1]])
        self.assertEqual(base64.b64decode(second["matched_bytes_b64"]), "β".encode())

    def test_rejects_out_of_source_location(self):
        with self.assertRaises(ValueError):
            decode(b"x", [{"kind": "token", "line": 2, "column": 1,
                           "end_line": 2, "end_column": 3}])


if __name__ == "__main__":
    unittest.main()
