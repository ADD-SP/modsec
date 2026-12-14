import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CHECKER = Path(__file__).parents[1] / "check_generated.py"


class WireProtocolTests(unittest.TestCase):
    def run_case(self, response):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            checker = root / "check_generated.py"
            shutil.copyfile(CHECKER, checker)
            loader = root / "load_batch"
            loader.write_text(
                "#!/usr/bin/env python3\nimport sys\nsys.stdin.buffer.read()\nsys.stdout.write(" + repr(response) + ")\n"
            )
            loader.chmod(0o700)
            case = {"v": 1, "id": "1", "rules": "synthetic", "transactions": [{"method": "GET", "uri": "/"}]}
            return subprocess.run([sys.executable, str(checker)], input=json.dumps(case) + "\n",
                                  text=True, capture_output=True, cwd=root)

    def test_valid_accept(self):
        result = self.run_case("ACCEPT\t1\t7,42\t200\n")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "ACCEPT\t1\t7,42\t200\n")

    def test_valid_reject_empty_ids(self):
        result = self.run_case("REJECT\t1\t\t0\n")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "REJECT\t1\t\t0\n")

    def test_reject_with_ids_has_no_partial_stdout(self):
        result = self.run_case("ACCEPT\t1\t7\t200\nREJECT\t1\t8\t0\n")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(result.stdout, "")

    def test_noncanonical_or_out_of_range_ids(self):
        for ids in ("0", "01", "4294967296", "١٢"):
            with self.subTest(ids=ids):
                result = self.run_case(f"ACCEPT\t1\t{ids}\t200\n")
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(result.stdout, "")
