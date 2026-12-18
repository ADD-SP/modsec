"""Known-answer and error controls for the bounded observation normalizer."""
import tempfile
import unittest
from pathlib import Path
from compare import parse


class ObservationControls(unittest.TestCase):
    def read(self, source, native):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "raw"
            path.write_text(source)
            return parse(path, native)

    def test_rejection_known_answer(self):
        self.assertEqual(self.read("load=-1\nsyntax error\n", True),
                         {"load": -1, "transactions": []})

    def test_newline_message_known_answer_and_changed_message(self):
        common = 'load=1\ntx=1 method=HEAD\nstage=1\n'
        native = common + 'result=1 intervention=0 status=0 fruit=<absent>\nretained=[id "276501"] [msg "plum\\x0d\\x0a"] [data ""] [rev ""] [ver ""] [severity "0"] [accuracy "0"] [maturity "0"]\n'
        rust = common + 'result=Ok(Continue) fruit=None\nlog=RuleMessage { rule_id: 276501, message: Some("plum\\r\\n"), logdata: None, revision: None, version: None, severity: None, accuracy: None, maturity: None, }\n'
        expected = self.read(native, True)
        self.assertEqual(expected, self.read(rust, False))
        self.assertEqual(expected['transactions'][0]['stages'][0]['messages'][0]['msg'], 'plum\r\n')
        self.assertNotEqual(expected, self.read(rust.replace('plum', 'pear'), False))

    def test_missing_load_and_failed_phase_are_not_engine_agreement(self):
        with self.assertRaises((TypeError, AssertionError)):
            self.read('client build failed\n', False)
        with self.assertRaises(AssertionError):
            self.read('load=1\ntx=1 method=HEAD\nstage=1\nresult=0 intervention=0 status=0 fruit=<absent>\n', True)


if __name__ == '__main__':
    unittest.main()
