import tempfile
import unittest
from pathlib import Path

from engine_stage import encode


class EngineStageTests(unittest.TestCase):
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


if __name__ == "__main__":
    unittest.main()
