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


def request(uri, fruit):
    return (b"MRQ4" + b"".join(field(x) for x in
        (b"GET", uri, b"HTTP/1.1", b"127.0.0.1", b"80")) +
        struct.pack(">I", 1) + field(b"X-Fruit") + field(fruit) + field(b""))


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
          {input: {method: GET, uri: /fruit-apple, headers: [[X-Fruit, apple]]},
           output: {log: {expect_id: 74601, no_expect_id: 74602}}},
          {input: {method: GET, uri: /fruit-pear, headers: [[X-Fruit, pear]]},
           output: {log: {expect_id: 74602, no_expect_id: 74601}}}]}]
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
                [sys.executable, str(ROOT / "verification/crs_offline/engine_stage.py"),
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
            self.assertEqual([x["actual_ordered_ids"] for x in assessment["stage_records"]],
                             [[74601], [74602]])
            rust_identity = {"path": fixture.name, "sha256": report["fixture_sha256"], "ordinal": 0}

            native_source = ROOT / "verification/crs_offline/native_runner.cpp"
            flags = subprocess.check_output(["pkg-config", "--cflags", "--libs", "modsecurity"], text=True).split()
            native = d / "native_runner"
            compiled = subprocess.run([os.environ.get("CXX", "c++"), "-std=c++17",
                                       str(native_source), "-o", str(native), *flags],
                                      capture_output=True)
            self.assertEqual(compiled.returncode, 0, compiled.stderr.decode())
            sequence = (b"MRS1" + struct.pack(">I", 2) +
                        request(b"/fruit-apple", b"apple") +
                        request(b"/fruit-pear", b"pear"))
            out = subprocess.run([str(native), "--file-profile", str(d / "main.conf")],
                                 input=sequence, capture_output=True)
            self.assertEqual(out.returncode, 0, out.stderr.decode())
            self.assertIn(b"rule\t74601\t", out.stdout)
            self.assertIn(b"rule\t74602\t", out.stdout)
            self.assertIn(b"logging\t2\t", out.stdout)
            self.assertIn(b"stage\t1\t", out.stdout)
            native_text = out.stdout.decode()
            ids_by_stage = {}
            current = 0
            markers = {}
            for line in native_text.splitlines():
                fields = line.split("\t")
                if fields[0] == "logging":
                    markers[int(fields[1]) - 1] = fields
                    current = int(fields[1]) - 1
                elif fields[0] == "rule":
                    ids_by_stage.setdefault(current, []).append(int(fields[1]))
            native_record = {"fixture": fixture.name, "fixture_sha256": report["fixture_sha256"],
                "ordinal": 0, "callback_observation": "unread",
                "native_output": native_text, "native_stderr": out.stderr.decode(), "native_returncode": out.returncode,
                "stage_observations": [{"stage": i + 1, "observed_log_ids": ids_by_stage.get(i, []),
                    "logging_completed": int(markers[i][2]) >= 0,
                    "logging_outcome": int(markers[i][2]), "logging_marker_status": "valid",
                    "stage_boundary": any(x.startswith(f"stage\t{i+1}\t") for x in native_text.splitlines()),
                    "stored_channel_observed": markers[i][3] == "stored_channel=observed",
                    "native_result": "0"} for i in range(2)]}
            native_rows = native_observations(native_record)
            rust_rows = rust_observations(rust_identity, assessment)
            report_pair = paired_report(inventory(d), native_rows, rust_rows)
            self.assertEqual(len(report_pair["rows"]), 2)
            self.assertEqual([x["actual_ids_comparison"] for x in report_pair["rows"]], ["equal", "equal"],
                             (report_pair, native_text, assessment))
            self.assertEqual([x["native"][0]["actual_ordered_ids"] for x in report_pair["rows"]],
                             [[74601], [74602]])
            self.assertEqual([x["rust"][0]["actual_ordered_ids"] for x in report_pair["rows"]],
                             [[74601], [74602]])
            # Negative evidence controls: none may be mislabeled as verified.
            absent = paired_report(inventory(d), [], rust_rows)
            self.assertEqual(absent["rows"][0]["actual_ids_comparison"], "unavailable")
            missing_native = dict(native_rows[0], status="missing")
            missing = paired_report(inventory(d), [missing_native], rust_rows)
            self.assertEqual(missing["rows"][0]["native"][0]["observation_status"], "missing")
            self.assertEqual(missing["rows"][0]["actual_ids_comparison"], "unavailable")
            malformed = dict(native_rows[0], actual_ordered_ids=["74601"])
            bad = paired_report(inventory(d), [malformed], rust_rows)
            self.assertEqual(bad["rows"][0]["native"][0]["observation_status"], "stored_channel_malformed")
            self.assertEqual(bad["rows"][0]["native"][0]["assertions"], [])
            altered = dict(native_rows[0], sha256="altered-source-digest")
            changed = paired_report(inventory(d), [altered], rust_rows)
            self.assertEqual(changed["rows"][0]["native"], [])
            self.assertEqual(changed["rows"][0]["actual_ids_comparison"], "unavailable")
            after = {name: hashlib.sha256((d / name).read_bytes()).hexdigest()
                     for name in PROFILE}
            self.assertEqual(after, before)


def base64_decode(value):
    import base64
    return base64.b64decode(value, validate=True)


if __name__ == "__main__":
    unittest.main()
