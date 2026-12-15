"""Immutable positive control for the two actual local file-profile producers."""
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
PROFILE = {
    "main.conf": b"SecRuleEngine On\nInclude a.conf\nInclude b.conf\n",
    "a.conf": b'SecRule REQUEST_HEADERS:X-Fruit "@streq apple" "id:74601,phase:1,pass,log"\n',
    "b.conf": b'SecRule REQUEST_HEADERS:X-Fruit "@streq pear" "id:74602,phase:1,pass,log"\n',
}


def field(value):
    return struct.pack(">I", len(value)) + value


def request(uri):
    return (b"MRQ4" + b"".join(field(x) for x in
        (b"GET", uri, b"HTTP/1.1", b"127.0.0.1", b"80")) +
        struct.pack(">I", 1) + field(b"X-Fruit") + field(b"apple") + field(b""))


class StaticProfilePairTests(unittest.TestCase):
    def test_actual_producers_observe_same_immutable_profile_and_fixture(self):
        from engine_stage import assess_stage_output, validate_source_receipt
        from adapter import parse_fixture
        from paired_report import native_observations, rust_observations, paired_report
        from inventory import inventory

        build = subprocess.run(["cargo", "build", "--locked", "-p", "modsec-unit-replay"],
                              cwd=ROOT, capture_output=True)
        self.assertEqual(build.returncode, 0, build.stderr.decode())
        fixture_bytes = b"""tests: [{test_id: fruit, stages: [
          {input: {method: GET, uri: /fruit, headers: [[X-Fruit, apple]]},
           output: {log: {expect_id: 74601, no_expect_id: 74602}}}]}]
        """
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp)
            for name, data in PROFILE.items():
                (d / name).write_bytes(data)
            fixture = d / "fruit.yaml"
            fixture.write_bytes(fixture_bytes)
            (d / "unused.conf").write_bytes(b"")
            before = {name: hashlib.sha256((d / name).read_bytes()).hexdigest()
                      for name in PROFILE}
            expected = [(str((d / name).resolve()).encode(), data)
                        for name, data in PROFILE.items()]
            rust = subprocess.run(
                ["python3", str(ROOT / "verification/crs_offline/engine_stage.py"),
                 str(fixture), str(d / "unused.conf"), "fruit",
                 "--runner", str(ROOT / "target/debug/modsec-unit-replay"),
                 "--file-profile-root", str(d)],
                input=None, capture_output=True)
            self.assertTrue(rust.stdout, rust.stderr.decode())
            report = json.loads(rust.stdout)
            self.assertEqual(rust.returncode, 0, rust.stderr.decode())
            case = parse_fixture(fixture_bytes, fixture.name)[0]
            assessment = assess_stage_output(case, base64_decode(report["stage_output_raw_base64"]))
            self.assertTrue(assessment["complete"], assessment)
            receipt = validate_source_receipt(base64_decode(report["stage_output_raw_base64"]), expected)
            self.assertTrue(receipt["complete"], receipt)
            self.assertEqual(assessment["stage_records"][0]["actual_ordered_ids"], [74601])
            rust_identity = {"path": fixture.name, "sha256": report["fixture_sha256"], "ordinal": 0}

            native_source = ROOT / "verification/crs_offline/native_runner.cpp"
            flags = subprocess.check_output(["pkg-config", "--cflags", "--libs", "modsecurity"], text=True).split()
            native = d / "native_runner"
            compiled = subprocess.run([os.environ.get("CXX", "c++"), "-std=c++17",
                                       str(native_source), "-o", str(native), *flags],
                                      capture_output=True)
            self.assertEqual(compiled.returncode, 0, compiled.stderr.decode())
            out = subprocess.run([str(native), "--file-profile", str(d / "main.conf")],
                                 input=request(b"/fruit"), capture_output=True)
            self.assertEqual(out.returncode, 0, out.stderr.decode())
            self.assertIn(b"rule\t74601\t", out.stdout)
            self.assertIn(b"logging\t1\t", out.stdout)
            self.assertIn(b"stage\t1\t", out.stdout)
            native_text = out.stdout.decode()
            ids = [int(line.split("\t")[1]) for line in native_text.splitlines()
                   if line.startswith("rule\t")]
            marker = next(line.split("\t") for line in native_text.splitlines()
                          if line.startswith("logging\t1\t"))
            native_record = {"fixture": fixture.name, "fixture_sha256": report["fixture_sha256"],
                "ordinal": 0, "callback_observation": "unread",
                "native_output": native_text, "native_returncode": out.returncode,
                "stage_observations": [{"stage": 1, "observed_log_ids": ids,
                    "logging_completed": int(marker[2]) >= 0,
                    "logging_outcome": int(marker[2]), "logging_marker_status": "valid",
                    "stage_boundary": any(x.startswith("stage\t1\t") for x in native_text.splitlines()),
                    "stored_channel_observed": marker[3] == "stored_channel=observed",
                    "native_result": "0"}]}
            native_rows = native_observations(native_record)
            rust_rows = rust_observations(rust_identity, assessment)
            report_pair = paired_report(inventory(d), native_rows, rust_rows)
            self.assertEqual(len(report_pair["rows"]), 1)
            row = report_pair["rows"][0]
            self.assertEqual(row["actual_ids_comparison"], "equal", report_pair)
            self.assertEqual(row["native"][0]["actual_ordered_ids"], [74601])
            self.assertEqual(row["rust"][0]["actual_ordered_ids"], [74601])
            after = {name: hashlib.sha256((d / name).read_bytes()).hexdigest()
                     for name in PROFILE}
            self.assertEqual(after, before)


def base64_decode(value):
    import base64
    return base64.b64decode(value, validate=True)


if __name__ == "__main__":
    unittest.main()
