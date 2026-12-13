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

    def test_rejects_nonempty_evidence_directory(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            observer = root / "observer"
            observer.write_text("#!/bin/sh\ncat\n", encoding="utf-8")
            observer.chmod(0o755)
            cases = root / "cases.jsonl"
            cases.write_text('{"source":"one"}\n', encoding="utf-8")
            evidence = root / "evidence"
            self.assertEqual(adapter.run(str(observer), cases, evidence), 0)
            cases.write_text('{"source":"two"}\n', encoding="utf-8")
            self.assertEqual(adapter.run(str(observer), cases, evidence), 2)
            self.assertEqual((evidence / "case-00000001.input").read_text(), '{"source":"one"}\n')

    def test_continues_after_observer_failure(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            observer = root / "observer"
            # The source is stdin, so fail on a specific payload while still recording both cases.
            observer.write_text("#!/bin/sh\ninput=$(cat); printf '%s' \"$input\"; if [ \"$input\" = fail ]; then exit 7; fi\n", encoding="utf-8")
            observer.chmod(0o755)
            cases = root / "cases.jsonl"
            cases.write_text('{"source":"fail"}\n{"source":"ok"}\n', encoding="utf-8")
            evidence = root / "evidence"
            self.assertEqual(adapter.run(str(observer), cases, evidence), 7)
            self.assertTrue((evidence / "case-00000002.status").exists())
            self.assertEqual((evidence / "case-00000002.status").read_text(), "0\n")


if __name__ == "__main__":
    unittest.main()
