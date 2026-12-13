import base64
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from decode_tokens import decode


class ExactByteSpanTests(unittest.TestCase):
    def test_rejects_real_capture_eof_synthetic_lf_record(self):
        # Permanent regression reduced from the observed v3.0.17 rules-check
        # capture: its final raw_match was [65,66), hex 0a, although the source
        # ended at byte 65 and the parser's EOF location was byte 65.
        source = b"x" * 65
        tokens = [{"kind": "token", "symbol": "end of file", "line": 2,
                   "column": 1, "end_line": 2, "end_column": 1}]
        scanner = [{"kind": "raw_match", "start": 64, "end": 65, "hex": "78"},
                   {"kind": "raw_match", "start": 65, "end": 66, "hex": "0a"}]
        with self.assertRaisesRegex(ValueError, "exceeds source"):
            decode(source, tokens, scanner)

    def test_cli_reports_structured_error_without_partial_output(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "source").write_bytes(b"x")
            (root / "tokens").write_text(
                '{"kind":"token","symbol":"X","line":1,"column":1,'
                '"end_line":1,"end_column":2}\n', encoding="utf-8")
            (root / "matches").write_text(
                '{"kind":"raw_match","start":0,"end":2,"hex":"7878"}\n',
                encoding="ascii")
            output = root / "output"
            result = subprocess.run(
                [sys.executable, str(Path(__file__).with_name("decode_tokens.py")),
                 "--source", str(root / "source"), "--tokens", str(root / "tokens"),
                 "--matches", str(root / "matches"), "--output", str(output)],
                text=True, capture_output=True, check=False)
            self.assertEqual(result.returncode, 2)
            self.assertEqual(json.loads(result.stderr)["kind"], "observation_error")
            self.assertFalse(output.exists())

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
