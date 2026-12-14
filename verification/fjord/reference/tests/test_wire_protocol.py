import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CHECKER = Path(__file__).parents[1] / "check_generated.py"
CASE_ID = "fjord-0123456789abcdef-fedcba9876543210"


class WireProtocolTests(unittest.TestCase):
    def run_case(self, response, cases=None):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            checker = root / "check_generated.py"
            shutil.copyfile(CHECKER, checker)
            loader = root / "load_batch"
            loader.write_text(
                "#!/usr/bin/env python3\nimport sys\nsys.stdin.buffer.read()\nsys.stdout.write(" + repr(response) + ")\n"
            )
            loader.chmod(0o700)
            cases = cases or [{"v": 1, "id": CASE_ID, "rules": "synthetic",
                               "transactions": [{"method": "GET", "uri": "/"}]}]
            input_data = "".join(json.dumps(case) + "\n" for case in cases)
            return subprocess.run([sys.executable, str(checker)], input=input_data,
                                  text=True, capture_output=True, cwd=root)

    def assert_failure(self, response, diagnostic, cases=None):
        result = self.run_case(response, cases)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(diagnostic, result.stderr)
        self.assertEqual(result.stdout, "")

    def test_valid_accept_and_reject(self):
        result = self.run_case(f"ACCEPT\t{CASE_ID}\t7,42\t200\n")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, f"ACCEPT\t{CASE_ID}\t7,42\t200\n")
        result = self.run_case(f"REJECT\t{CASE_ID}\t\t0\n")
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_result_cardinality(self):
        self.assert_failure("", "expected 1 results, got 0")
        self.assert_failure(f"ACCEPT\t{CASE_ID}\t7\t200\nACCEPT\t{CASE_ID}\t7\t200\n",
                            "expected 1 results, got 2")

    def test_ticket_mismatch(self):
        self.assert_failure("ACCEPT\tfjord-1111111111111111-2222222222222222\t7\t200\n",
                            "loader ticket mismatch at row 1")

    def test_out_of_order_tickets(self):
        second = "fjord-1111111111111111-2222222222222222"
        cases = [{"v": 1, "id": ident, "rules": "r", "transactions": [{"method": "GET", "uri": "/"}]}
                 for ident in (CASE_ID, second)]
        self.assert_failure(f"ACCEPT\t{second}\t7\t200\nACCEPT\t{CASE_ID}\t8\t200\n",
                            "loader ticket mismatch at row 1", cases)

    def test_status_validation(self):
        for status, reason in (("x", "invalid status"), ("99", "invalid status"),
                               ("600", "invalid status"), ("200", "invalid status")):
            with self.subTest(status=status):
                self.assert_failure(f"REJECT\t{CASE_ID}\t\t{status}\n", reason)

    def test_reject_with_ids(self):
        self.assert_failure(f"REJECT\t{CASE_ID}\t8\t0\n", "rejected load contains rule IDs")

    def test_rule_ids_validation(self):
        for ids in ("0", "01", "4294967296", "7,,8"):
            with self.subTest(ids=ids):
                self.assert_failure(f"ACCEPT\t{CASE_ID}\t{ids}\t200\n", "invalid rule ID")
        self.assert_failure(f"ACCEPT\t{CASE_ID}\t١٢\t200\n", "non-ASCII loader output")

    def test_empty_transactions_rejected(self):
        case = {"v": 1, "id": CASE_ID, "rules": "r", "transactions": []}
        self.assert_failure("", "empty transactions", [case])
