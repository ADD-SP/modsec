import json
import tempfile
import unittest
from pathlib import Path
import parity


class ParityTests(unittest.TestCase):
    def test_retains_both_runs_and_marks_equal(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cases = root / "cases.jsonl"
            cases.write_text('{"source":"benign synthetic rule"}\n', encoding="utf-8")
            command = ["/bin/cat"]
            evidence = root / "evidence"
            self.assertEqual(parity.run(cases, command, command, evidence), 0)
            self.assertEqual((evidence / "case-00000001.pristine.stdout").read_bytes(),
                             b"benign synthetic rule")
            self.assertEqual((evidence / "case-00000001.instrumented.stdout").read_bytes(),
                             b"benign synthetic rule")
            self.assertTrue(json.loads((evidence / "parity.json").read_text())["all_equal"])

    def test_mismatch_is_failure_and_preserves_outputs(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cases = root / "cases.jsonl"
            cases.write_text('{"source":"x"}\n', encoding="utf-8")
            evidence = root / "evidence"
            self.assertEqual(parity.run(cases, ["/bin/cat"], ["/usr/bin/tr", "x", "y"], evidence), 1)
            self.assertEqual((evidence / "case-00000001.instrumented.stdout").read_bytes(), b"y")


if __name__ == "__main__":
    unittest.main()
