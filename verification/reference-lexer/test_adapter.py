import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location("adapter", Path(__file__).with_name("adapter.py"))
adapter = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(adapter)


class AdapterTests(unittest.TestCase):
    def test_retains_exact_input_and_observer_streams(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            observer = root / "observer"
            observer.write_text("#!/bin/sh\ncat\nprintf 'diagnostic' >&2\n", encoding="utf-8")
            observer.chmod(0o755)
            raw = (json.dumps({"source": "SecRule α"}, ensure_ascii=False) + "\n").encode()
            cases = root / "cases.jsonl"
            cases.write_bytes(raw)
            evidence = root / "evidence"
            self.assertEqual(adapter.run(str(observer), cases, evidence), 0)
            self.assertEqual((evidence / "case-00000001.input").read_bytes(), raw)
            self.assertEqual((evidence / "case-00000001.stdout").read_bytes(), "SecRule α".encode())
            self.assertEqual((evidence / "case-00000001.stderr").read_bytes(), b"diagnostic")
            self.assertEqual((evidence / "case-00000001.status").read_text(), "0\n")

    def test_bad_record_stops_before_invoking_observer(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cases = root / "cases.jsonl"
            cases.write_text('{"other":1}\n', encoding="utf-8")
            self.assertEqual(adapter.run("unused", cases, root / "evidence"), 2)


if __name__ == "__main__":
    unittest.main()
