import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).parent


class ReferenceAdapterTests(unittest.TestCase):
    def test_batch_keeps_cases_separate_and_raw_diagnostics(self):
        with tempfile.TemporaryDirectory() as td:
            fake = pathlib.Path(td) / "fake checker"
            fake.write_text("#!/usr/bin/env python3\nimport pathlib,sys\nprint(pathlib.Path(sys.argv[1]).read_text(), end='')\nprint('diagnostic', file=sys.stderr)\nraise SystemExit(7)\n")
            fake.chmod(0o755)
            data = ''.join(json.dumps(x) + '\n' for x in [
                {"id": "one", "rules": "alpha"}, {"id": "two", "rules": "beta"}])
            p = subprocess.run([sys.executable, str(HERE / "batch_load.py"), "--executable", str(fake)],
                               input=data, capture_output=True, text=True, check=True)
            records = [json.loads(line) for line in p.stdout.splitlines()]
            self.assertEqual([r["stdout"] for r in records], ["alpha", "beta"])
            self.assertEqual([r["stderr"] for r in records], ["diagnostic\n"] * 2)
            self.assertEqual([r["returncode"] for r in records], [7, 7])

    def test_invalid_record_is_reported_not_run(self):
        p = subprocess.run([sys.executable, str(HERE / "batch_load.py")], input='{}\n',
                           capture_output=True, text=True, check=True)
        self.assertIn("adapter_error", json.loads(p.stdout))

    def test_timeout_keeps_partial_output_and_continues(self):
        with tempfile.TemporaryDirectory() as td:
            fake = pathlib.Path(td) / "hang"
            fake.write_text("#!/usr/bin/env python3\nimport pathlib,sys,time\nprint(pathlib.Path(sys.argv[1]).read_text(), flush=True)\nif pathlib.Path(sys.argv[1]).read_text() == 'hang': time.sleep(2)\n")
            fake.chmod(0o755)
            data = ''.join(json.dumps(x) + '\n' for x in [
                {"id": "slow", "rules": "hang"}, {"id": "next", "rules": "ok"}])
            p = subprocess.run([sys.executable, str(HERE / "batch_load.py"), "--timeout", "0.1",
                                "--executable", str(fake)], input=data, capture_output=True,
                               text=True, check=True)
            records = [json.loads(line) for line in p.stdout.splitlines()]
            self.assertTrue(records[0]["timed_out"])
            self.assertEqual(records[0]["stdout"], "hang\n")
            self.assertEqual(records[1]["stdout"], "ok\n")
            self.assertEqual(len(records), 2)

    def test_environment_archive_fingerprint(self):
        import environment
        self.assertEqual(len(environment.EXPECTED_ARCHIVE_SHA256), 64)
        report = environment.record()
        self.assertEqual(report["schema"], "modsec-reference-environment-v1")
        self.assertIn("source_digest_sha256", report["reference"])
        self.assertIn("pkg_config", report["reference"])

if __name__ == "__main__":
    unittest.main()
