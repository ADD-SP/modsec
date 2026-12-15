"""Failure-path KATs for persisted synthetic producer evidence."""
import contextlib
import io
import json
import runpy
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch


class PairedSmokeFailureTests(unittest.TestCase):
    def test_process_and_framing_failures_are_saved_before_nonzero_exit(self):
        script = Path(__file__).with_name("run_paired_smoke.py")
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "evidence"
            native = SimpleNamespace(returncode=9, stdout=b"native out", stderr=b"native err")
            rust = SimpleNamespace(returncode=0, stdout=b"observed\t1\nextra\n", stderr=b"rust err")
            with patch.object(sys, "argv", [str(script), "--output-dir", str(output)]), \
                 patch("subprocess.run", side_effect=[native, rust, rust, rust, rust]):
                with contextlib.redirect_stdout(io.StringIO()), self.assertRaisesRegex(RuntimeError, "failure"):
                    runpy.run_path(str(script), run_name="__main__")
            failures = json.loads((output / "terminal-failures.json").read_text())
            self.assertTrue(any(item["producer"] == "native" and item["status"] == "process_failure" for item in failures))
            self.assertEqual(sum(item["status"] == "framing_failure" for item in failures), 4)
            native_raw = json.loads((output / "native.raw.jsonl").read_text().splitlines()[0])
            self.assertEqual((native_raw["returncode"], native_raw["stdout"], native_raw["stderr"]),
                             (9, "native out", "native err"))
            rust_raw = [json.loads(line) for line in (output / "rust.raw.jsonl").read_text().splitlines()]
            self.assertEqual(len(rust_raw), 4)
            self.assertTrue((output / "paired-report.json").is_file())
            report = json.loads((output / "paired-report.json").read_text())
            self.assertFalse(any(row["status"] == "compared" for row in report["comparisons"]))


if __name__ == "__main__":
    unittest.main()
