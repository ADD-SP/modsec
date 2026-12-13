import json
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).parent


class ReferenceAdapterTests(unittest.TestCase):
    def test_persistent_worker_startup_errors_are_reported_per_case(self):
        with tempfile.TemporaryDirectory() as td:
            missing = pathlib.Path(td) / "not-installed"
            cases = [{"id": "one", "rules": "rule one"},
                     {"id": "two", "rules": "rule two"}]
            p = subprocess.run([sys.executable, str(HERE / "batch_load.py"),
                                "--worker", str(missing)],
                               input="".join(json.dumps(x) + "\n" for x in cases),
                               capture_output=True, text=True, check=True)
            records = [json.loads(line) for line in p.stdout.splitlines()]
            self.assertEqual([record["id"] for record in records], ["one", "two"])
            self.assertTrue(all("worker startup failed" in record["worker_error"]
                                for record in records))
            self.assertNotIn("Traceback", p.stderr)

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
            self.assertTrue(records[0].get("timed_out"), records[0])
            self.assertEqual(records[0]["stdout"], "hang\n")
            self.assertEqual(records[1]["stdout"], "ok\n")
            self.assertEqual(len(records), 2)

    def test_persistent_worker_isolates_repeated_ids_and_recovers_timeout(self):
        with tempfile.TemporaryDirectory() as td:
            worker = pathlib.Path(td) / "worker"
            worker.write_text(r'''#!/usr/bin/env python3
import sys,time
delay=0
def field():
 n=int(sys.stdin.buffer.readline()); return sys.stdin.buffer.read(n)
def out(value):
 b=value.encode(); sys.stdout.buffer.write(str(len(b)).encode()+b'\n'+b); sys.stdout.buffer.flush()
while True:
 try: ident=field(); rules=field()
 except Exception: break
 if rules == b'hang': time.sleep(2)
 out(ident.decode()); out('0' if rules == b'ok' else '1'); out('' if rules == b'ok' else 'bad rule')
''')
            worker.chmod(0o755)
            cases = [
                {"id": "same", "rules": "ok"}, {"id": "same", "rules": "bad"},
                {"id": "slow", "rules": "hang"}, {"id": "after", "rules": "ok"},
            ]
            p = subprocess.run([sys.executable, str(HERE / "batch_load.py"), "--worker", str(worker),
                                "--timeout", "0.1"], input=''.join(json.dumps(x)+"\n" for x in cases),
                               capture_output=True, text=True, check=True)
            records = [json.loads(line) for line in p.stdout.splitlines()]
            self.assertEqual([r["id"] for r in records], ["same", "same", "slow", "after"])
            self.assertEqual([r["returncode"] for r in records[:2]], [0, 1])
            self.assertEqual(records[1]["diagnostic"], "bad rule")
            self.assertTrue(records[2]["timed_out"])
            self.assertEqual(records[3]["returncode"], 0)

    def test_persistent_worker_stderr_cannot_backpressure_protocol(self):
        with tempfile.TemporaryDirectory() as td:
            worker = pathlib.Path(td) / "worker"
            worker.write_text(r'''#!/usr/bin/env python3
import sys
def field():
 n=int(sys.stdin.buffer.readline()); return sys.stdin.buffer.read(n)
def out(value):
 b=value.encode(); sys.stdout.buffer.write(str(len(b)).encode()+b'\n'+b); sys.stdout.buffer.flush()
while True:
 try: ident=field(); rules=field()
 except Exception: break
 sys.stderr.write('x' * 200000); sys.stderr.flush()
 out(ident.decode()); out('0'); out('')
''')
            worker.chmod(0o755)
            data = json.dumps({"id": "large-stderr", "rules": "ok"}) + "\n"
            p = subprocess.run([sys.executable, str(HERE / "batch_load.py"), "--worker", str(worker)],
                               input=data, capture_output=True, text=True, timeout=5, check=True)
            record = json.loads(p.stdout)
            self.assertEqual(record["returncode"], 0)
            self.assertEqual(record["worker_stderr"], "x" * 200000)

    def test_persistent_worker_bad_protocol_response_isolated(self):
        with tempfile.TemporaryDirectory() as td:
            worker = pathlib.Path(td) / "worker"
            worker.write_text(r'''#!/usr/bin/env python3
import sys
def field():
 n=int(sys.stdin.buffer.readline()); return sys.stdin.buffer.read(n)
def out(value):
 b=value.encode(); sys.stdout.buffer.write(str(len(b)).encode()+b'\n'+b); sys.stdout.buffer.flush()
while True:
 try: ident=field(); rules=field()
 except Exception: break
 out(ident.decode()); out('not-an-int' if rules == b'bad' else '0'); out('')
''')
            worker.chmod(0o755)
            cases = [{"id": "bad", "rules": "bad"}, {"id": "next", "rules": "ok"}]
            p = subprocess.run([sys.executable, str(HERE / "batch_load.py"), "--worker", str(worker)],
                               input="".join(json.dumps(x) + "\n" for x in cases),
                               capture_output=True, text=True, check=True)
            records = [json.loads(line) for line in p.stdout.splitlines()]
            self.assertIn("worker protocol failed", records[0]["worker_error"])
            self.assertEqual(records[1]["returncode"], 0)

    def test_persistent_worker_mismatched_response_id_is_rejected_and_restarted(self):
        with tempfile.TemporaryDirectory() as td:
            worker = pathlib.Path(td) / "worker"
            marker = pathlib.Path(td) / "first"
            worker.write_text(f'''#!/usr/bin/env python3
import pathlib,sys
marker=pathlib.Path({str(marker)!r})
def field():
 n=int(sys.stdin.buffer.readline()); return sys.stdin.buffer.read(n)
def out(value):
 b=value.encode(); sys.stdout.buffer.write(str(len(b)).encode()+b'\\n'+b); sys.stdout.buffer.flush()
while True:
 try: ident=field(); rules=field()
 except Exception: break
 out('wrong' if not marker.exists() else ident.decode()); marker.touch()
 out('0'); out('')
''')
            worker.chmod(0o755)
            cases = [{"id": "expected", "rules": "ok"}, {"id": "next", "rules": "ok"}]
            p = subprocess.run([sys.executable, str(HERE / "batch_load.py"), "--worker", str(worker)],
                               input="".join(json.dumps(x) + "\n" for x in cases),
                               capture_output=True, text=True, check=True)
            records = [json.loads(line) for line in p.stdout.splitlines()]
            self.assertIn("response id mismatch", records[0]["worker_error"])
            self.assertEqual(records[1]["id"], "next")
            self.assertEqual(records[1]["returncode"], 0)

    def test_persistent_worker_timeout_is_one_case_budget(self):
        with tempfile.TemporaryDirectory() as td:
            worker = pathlib.Path(td) / "worker"
            worker.write_text(r'''#!/usr/bin/env python3
import sys,time
def field():
 n=int(sys.stdin.buffer.readline()); return sys.stdin.buffer.read(n)
def out(value):
 b=value.encode(); sys.stdout.buffer.write(str(len(b)).encode()+b'\n'+b); sys.stdout.buffer.flush(); time.sleep(delay)
while True:
 try: ident=field(); rules=field()
 except Exception: break
 delay=.06 if rules == b'slow' else 0
 out(ident.decode()); out('0'); out('')
''')
            worker.chmod(0o755)
            cases = [{"id": "slow-fields", "rules": "slow"}, {"id": "next", "rules": "ok"}]
            p = subprocess.run([sys.executable, str(HERE / "batch_load.py"), "--worker", str(worker),
                                "--timeout", "0.1"],
                               input="".join(json.dumps(x) + "\n" for x in cases),
                               capture_output=True, text=True, timeout=5, check=True)
            records = [json.loads(line) for line in p.stdout.splitlines()]
            self.assertTrue(records[0].get("timed_out"), records[0])
            self.assertEqual(records[1]["returncode"], 0)

    def test_persistent_worker_blocked_request_write_times_out_and_recovers(self):
        with tempfile.TemporaryDirectory() as td:
            worker = pathlib.Path(td) / "worker"
            marker = pathlib.Path(td) / "started"
            worker.write_text(f'''#!/usr/bin/env python3
import pathlib,sys,time
marker=pathlib.Path({str(marker)!r})
if not marker.exists():
 marker.touch()
 time.sleep(10)
def field():
 n=int(sys.stdin.buffer.readline()); return sys.stdin.buffer.read(n)
def out(value):
 b=value.encode(); sys.stdout.buffer.write(str(len(b)).encode()+b'\\n'+b); sys.stdout.buffer.flush()
while True:
 try: ident=field(); rules=field()
 except Exception: break
 out(ident.decode()); out('0'); out('')
''')
            worker.chmod(0o755)
            cases = [{"id": "blocked", "rules": "x" * 2_000_000},
                     {"id": "after", "rules": "ok"}]
            p = subprocess.run([sys.executable, str(HERE / "batch_load.py"), "--worker",
                                str(worker), "--timeout", "0.2"],
                               input="".join(json.dumps(x) + "\n" for x in cases),
                               capture_output=True, text=True, timeout=5, check=True)
            records = [json.loads(line) for line in p.stdout.splitlines()]
            self.assertEqual(len(records), 2)
            self.assertTrue(records[0].get("timed_out"), records[0])
            self.assertEqual(records[1]["returncode"], 0)

    def test_compiled_worker_continues_after_malformed_batch_record(self):
        compiler = shutil.which("g++")
        pkg_config = shutil.which("pkg-config")
        if not compiler or not pkg_config:
            self.skipTest("g++ and pkg-config are required for native worker test")
        flags = subprocess.run([pkg_config, "--cflags", "--libs", "modsecurity"],
                               capture_output=True, text=True)
        if flags.returncode:
            self.skipTest("libmodsecurity development package is unavailable")
        with tempfile.TemporaryDirectory() as td:
            binary = pathlib.Path(td) / "worker"
            built = subprocess.run([compiler, "-std=c++17", str(HERE / "persistent_load.cpp"),
                                   "-o", str(binary), *flags.stdout.split()],
                                  capture_output=True, text=True)
            self.assertEqual(built.returncode, 0, built.stderr)
            cases = [
                {"id": "before", "rules": "SecRuleEngine On"},
                {"id": "malformed"},
                {"id": "after", "rules": "SecRuleEngine On"},
            ]
            p = subprocess.run([sys.executable, str(HERE / "batch_load.py"), "--worker", str(binary)],
                               input="".join(json.dumps(x) + "\n" for x in cases),
                               capture_output=True, text=True, check=True)
            records = [json.loads(line) for line in p.stdout.splitlines()]
            self.assertEqual([r.get("id") for r in records], ["before", None, "after"])
            self.assertIn("adapter_error", records[1])
            self.assertEqual([records[0]["returncode"], records[2]["returncode"]], [0, 0])

    def test_environment_archive_fingerprint(self):
        import environment
        self.assertEqual(len(environment.EXPECTED_ARCHIVE_SHA256), 64)
        report = environment.record()
        self.assertEqual(report["schema"], "modsec-reference-environment-v1")
        self.assertIn("source_digest_sha256", report["reference"])
        self.assertIn("pkg_config", report["reference"])

if __name__ == "__main__":
    unittest.main()
