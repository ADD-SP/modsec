"""Replay rejects fixture values the native API cannot faithfully express."""
from pathlib import Path
import tempfile
import unittest

from replay import replay


class ReplayAbsenceTests(unittest.TestCase):
    def rejected(self, input_record, expected):
        fixture = f"rule_id: 1\ntests:\n- test_id: x\n  stages:\n  - input: {input_record}\n"
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "fixture.yaml"
            path.write_text(fixture)
            with self.assertRaisesRegex(ValueError, expected):
                replay(path, Path("unused"), Path("unused"), "x")

    def test_absent_required_inputs_are_not_defaulted(self):
        self.rejected("{uri: /, version: '1.1'}", "method")

    def test_response_body_without_status_is_not_given_synthetic_200(self):
        self.rejected("{method: GET, uri: /, version: '1.1', response_body: text}", "response_status")


if __name__ == "__main__":
    unittest.main()
