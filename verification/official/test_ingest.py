"""Regression tests for the offline official-suite report adapter."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("ingest.py")


class IngestTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)

    def report(self, name, xml):
        path = self.directory / name
        path.write_text(xml, encoding="utf-8")
        return path

    def run_ingest(self, *reports, output=None):
        command = [sys.executable, str(SCRIPT), *(str(p) for p in reports)]
        if output:
            command.extend(("--output", str(output)))
        env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
        return subprocess.run(command, capture_output=True, text=True, env=env)

    def test_flat_and_nested_cases_preserve_assertions_and_suite_identity(self):
        report = self.report("nested.xml", """<testsuites><testsuite name="root">
          <testcase name="ok"/><testsuite name="child"><testcase name="bad">
          <failure message="expected mismatch">details</failure></testcase>
          <testcase name="skip"><skipped message="not built"/></testcase>
          </testsuite></testsuite></testsuites>""")
        result = self.run_ingest(report)
        self.assertEqual(result.returncode, 0, result.stderr)
        rows = [json.loads(line) for line in result.stdout.splitlines()]
        self.assertEqual([(row["suite"], row["name"], row["actual"]) for row in rows], [
            ("root", "ok", "pass"), ("root/child", "bad", "fail"),
            ("root/child", "skip", "unsupported"),
        ])
        self.assertIn("expected mismatch", rows[1]["failure"])
        self.assertEqual(rows[2]["unsupported_reason"], "not built")

    def test_malformed_input_does_not_replace_existing_output(self):
        good = self.report("good.xml", '<testsuite name="s"><testcase name="ok"/></testsuite>')
        malformed = self.report("broken.xml", "<testsuites><testsuite>")
        destination = self.directory / "results.jsonl"
        destination.write_text("previous complete result\n", encoding="utf-8")
        result = self.run_ingest(good, malformed, output=destination)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(destination.read_text(encoding="utf-8"), "previous complete result\n")

    def test_suite_error_does_not_leave_partial_output(self):
        report = self.report("suite-error.xml", """<testsuites><testsuite name="s">
          <testcase name="before"/><error message="setup failed"/>
          </testsuite></testsuites>""")
        destination = self.directory / "results.jsonl"
        result = self.run_ingest(report, output=destination)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(destination.exists())

    def test_zero_cases_and_invalid_root_are_errors(self):
        empty = self.report("empty.xml", '<testsuites><testsuite name="s"/></testsuites>')
        invalid = self.report("invalid.xml", "<not-a-report/>")
        self.assertNotEqual(self.run_ingest(empty).returncode, 0)
        self.assertNotEqual(self.run_ingest(invalid).returncode, 0)


if __name__ == "__main__":
    unittest.main()
