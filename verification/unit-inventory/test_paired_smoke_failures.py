"""Failure-path KATs for persisted synthetic producer evidence."""
import contextlib
import base64
import io
import json
import runpy
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).parent))
from run_paired_smoke import native_observation


class PairedSmokeFailureTests(unittest.TestCase):
    def test_valid_record_is_measured_and_echo_mismatch_is_adapter_failure(self):
        source, digest = "operators/fruit.json", "a" * 64
        case = {"input": "ripe apple", "ret": 0}
        row = {"identity": {"source": source, "ordinal": 1, "source_sha256": digest},
               "source_sha256": digest, "effective_input_hex": case["input"].encode().hex(),
               "raw_observation": f"kat-2\t{case['input'].encode().hex()}\tMATCH\t",
               "expected": 0}
        observed = native_observation(row, source, digest, 1, case, "kat-2")
        self.assertTrue(observed)
        self.assertNotEqual(observed, bool(case["ret"]))  # valid measurement; disagreement, not adapter failure

        row["raw_observation"] = "kat-2\t726970652070656172\tMATCH\t"
        with self.assertRaisesRegex(ValueError, "echo"):
            native_observation(row, source, digest, 1, case, "kat-2")

    def test_process_and_framing_failures_are_saved_before_nonzero_exit(self):
        script = Path(__file__).with_name("run_paired_smoke.py")
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "evidence"
            native = SimpleNamespace(returncode=9, stdout=b"native out\xff", stderr=b"native err\xfe")
            rust = SimpleNamespace(returncode=0, stdout=b"observed\t1\nextra\n", stderr=b"rust err\xfd")
            with patch.object(sys, "argv", [str(script), "--output-dir", str(output)]), \
                 patch("subprocess.run", side_effect=[native, rust, rust, rust, rust]):
                with contextlib.redirect_stdout(io.StringIO()), self.assertRaisesRegex(RuntimeError, "failure"):
                    runpy.run_path(str(script), run_name="__main__")
            failures = json.loads((output / "terminal-failures.json").read_text())
            self.assertTrue(any(item["producer"] == "native" and item["status"] == "process_failure" for item in failures))
            self.assertEqual(sum(item["status"] == "framing_failure" for item in failures), 4)
            native_raw = json.loads((output / "native.raw.jsonl").read_text().splitlines()[0])
            self.assertEqual((native_raw["returncode"],
                              base64.b64decode(native_raw["stdout_base64"], validate=True),
                              base64.b64decode(native_raw["stderr_base64"], validate=True)),
                             (9, b"native out\xff", b"native err\xfe"))
            rust_raw = [json.loads(line) for line in (output / "rust.raw.jsonl").read_text().splitlines()]
            self.assertEqual(len(rust_raw), 4)
            self.assertEqual(base64.b64decode(rust_raw[0]["stdout_base64"], validate=True), rust.stdout)
            self.assertEqual(base64.b64decode(rust_raw[0]["stderr_base64"], validate=True), rust.stderr)
            self.assertTrue((output / "paired-report.json").is_file())
            report = json.loads((output / "paired-report.json").read_text())
            self.assertFalse(any(row["status"] == "compared" for row in report["comparisons"]))


if __name__ == "__main__":
    unittest.main()
