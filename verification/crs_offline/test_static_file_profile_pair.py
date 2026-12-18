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
        from replay import replay
        from inventory import inventory

        build = subprocess.run(["cargo", "build", "--locked", "-p", "modsec-unit-replay"],
                              cwd=ROOT, capture_output=True)
        self.assertEqual(build.returncode, 0, build.stderr.decode())
        fixture_bytes = b"""tests: [{test_id: fruit, stages: [
          {input: {method: GET, uri: /fruit-apple, headers: {X-Fruit: apple}},
           output: {log: {expect_id: 74601, no_expect_id: 74602}}},
          {input: {method: GET, uri: /fruit-pear, headers: {X-Fruit: pear}},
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
            from engine_stage import _fruit_profile_inputs
            expected = _fruit_profile_inputs(d)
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
            flags = (subprocess.check_output(["pkg-config", "--cflags", "--libs", "modsecurity"], text=True).split() +
                     subprocess.check_output(["pkg-config", "--libs", "openssl"], text=True).split())
            native = d / "native_runner"
            compiled = subprocess.run([os.environ.get("CXX", "c++"), "-std=c++17",
                                       str(native_source), "-o", str(native), *flags],
                                      capture_output=True)
            self.assertEqual(compiled.returncode, 0, compiled.stderr.decode())
            native_record = replay(fixture, d / "main.conf", native, "fruit", 0,
                                   root=d, file_profile_root=d / "main.conf")
            self.assertEqual(native_record["native_returncode"], 0, native_record)
            native_assoc = native_record["native_transaction_association"]
            self.assertEqual(native_assoc["status"], "observed")
            self.assertTrue(all(row["transaction_association"]["profile_identity_status"] == "observed"
                                for row in native_record["stage_observations"]))
            self.assertEqual(native_record["fixture_sha256"], report["fixture_sha256"])
            self.assertEqual(len(native_record["stage_observations"]), 2)
            native_rows = native_observations(native_record)
            # Bind from the exact stderr captured from this producer process;
            # recomputing/constructing a receipt from the fixture would be circular.
            rust_rows = rust_observations(rust_identity, assessment, report["stderr"])
            inv = inventory(d)
            # Declare native provenance from the runner's independently emitted
            # receipt, not from the observation consumer or fixture metadata.
            native_identity = native_record["stage_observations"][0]["transaction_association"]
            for test in inv["files"][0]["tests"]:
                for slot in test["stages"]:
                    slot["load_identity"] = {"native": {
                        "load_instance": native_identity["load_instance"],
                        "profile_identity": native_identity["profile_identity"]},
                        "rust": {"load_instance": (rust_rows[slot["ordinal"]].get("transaction_association") or {})["load_instance"],
                                 "profile_identity": rust_rows[slot["ordinal"]]["transaction_association"]["profile_identity"]}}
            report_pair = paired_report(inv, native_rows, rust_rows)
            self.assertEqual(len(report_pair["rows"]), 2)
            self.assertEqual([x["actual_ids_comparison"] for x in report_pair["rows"]], ["equal", "equal"],
                             (report_pair, native_record, assessment))
            self.assertEqual([x["native"][0]["actual_ordered_ids"] for x in report_pair["rows"]],
                             [[74601], [74602]])
            self.assertEqual([x["rust"][0]["actual_ordered_ids"] for x in report_pair["rows"]],
                             [[74601], [74602]])
            self.assertEqual(paired_report(inv, native_rows,
                             rust_observations(rust_identity, assessment))["rows"][0]
                             ["actual_ids_comparison"], "unavailable")
            # A missing producer receipt cannot establish profile association.
            self.assertIsNone(rust_observations(rust_identity, assessment, b"")[0]
                              ["transaction_association"])
            corrupted = report["stderr"].replace('"load_instance_id":"0"',
                                                   '"load_instance_id":"altered"', 1)
            self.assertIsNone(rust_observations(rust_identity, assessment, corrupted)[0]
                              ["transaction_association"])
            # Negative evidence controls: none may be mislabeled as verified.
            absent = paired_report(inv, [], rust_rows)
            self.assertEqual(absent["rows"][0]["actual_ids_comparison"], "unavailable")
            missing_native = dict(native_rows[0], status="missing")
            missing = paired_report(inv, [missing_native], rust_rows)
            self.assertEqual(missing["rows"][0]["native"][0]["observation_status"], "missing")
            self.assertEqual(missing["rows"][0]["actual_ids_comparison"], "unavailable")
            malformed = dict(native_rows[0], actual_ordered_ids=["74601"])
            bad = paired_report(inv, [malformed], rust_rows)
            self.assertEqual(bad["rows"][0]["native"][0]["observation_status"], "stored_channel_malformed")
            self.assertEqual(bad["rows"][0]["native"][0]["assertions"], [])
            altered = dict(native_rows[0], sha256="altered-source-digest")
            changed = paired_report(inv, [altered], rust_rows)
            self.assertEqual(changed["rows"][0]["native"], [])
            self.assertEqual(changed["rows"][0]["actual_ids_comparison"], "unavailable")
            after = {name: hashlib.sha256((d / name).read_bytes()).hexdigest()
                     for name in PROFILE}
            self.assertEqual(after, before)

    def test_actual_fruit_producer_rows_malformed_and_absent_controls(self):
        """Exercise malformed retention using rows emitted by the real runner."""
        from unittest.mock import patch
        from replay import replay

        fixture_bytes = b"""tests: [{test_id: fruit, stages: [
          {input: {method: GET, uri: /fruit-apple, headers: {X-Fruit: apple}}},
          {input: {method: GET, uri: /fruit-pear, headers: {X-Fruit: pear}}}]}]"""
        real_run = subprocess.run
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp)
            for name, data in PROFILE.items():
                (d / name).write_bytes(data)
            fixture = d / "fruit.yaml"
            fixture.write_bytes(fixture_bytes)
            flags = (subprocess.check_output(["pkg-config", "--cflags", "--libs", "modsecurity"], text=True).split() +
                     subprocess.check_output(["pkg-config", "--libs", "openssl"], text=True).split())
            runner = d / "native_runner"
            compiled = real_run([os.environ.get("CXX", "c++"), "-std=c++17",
                                 str(ROOT / "verification/crs_offline/native_runner.cpp"),
                                 "-o", str(runner), *flags], capture_output=True)
            self.assertEqual(compiled.returncode, 0, compiled.stderr.decode())
            baseline = replay(fixture, d / "main.conf", runner, "fruit", root=d,
                              file_profile_root=d / "main.conf")
            self.assertEqual(baseline["native_returncode"], 0)
            self.assertEqual([s["observed_log_ids"] for s in baseline["stage_observations"]],
                             [[74601], [74602]])
            self.assertEqual([s["native_call_observation_status"] for s in baseline["stage_observations"]],
                             ["observed", "observed"])
            emitted = real_run([str(runner), "--file-profile", str(d / "main.conf")],
                               input=(b"MRS1" + struct.pack(">I", 2) +
                                      request(b"/fruit-apple", b"apple") +
                                      request(b"/fruit-pear", b"pear")), capture_output=True)
            self.assertEqual(emitted.returncode, 0, emitted.stderr.decode())
            original = emitted.stdout
            for kind, old, new in (
                ("request", b"request\t1\t", b"request\tbad\t"),
                ("logging", b"logging\t1\t1", b"logging\t1\tbad"),
                ("request", b"request\t1\tintervention=0\tstatus=0", b"request"),
                ("logging", b"logging\t1\t1\tstored_channel=observed", b"logging\t1"),
            ):
                with self.subTest(kind=kind):
                    self.assertIn(old, original)
                    corrupted = original.replace(old, new, 1)
                    with patch("replay.subprocess.run", return_value=type("Result", (), {
                            "stdout": corrupted, "stderr": b"", "returncode": 0})()):
                        parsed = replay(fixture, d / "main.conf", runner, "fruit", root=d,
                                        file_profile_root=d / "main.conf")
                    stage = parsed["stage_observations"][0]
                    self.assertEqual(stage["native_call_observation_status"], "invalid")
                    row = next(x for x in stage["ordered_native_call_outcomes"]
                               if x["call_group"].lower() == kind)
                    self.assertEqual(row["status"], "invalid")
                    self.assertTrue("bad" in row["raw_record"] or
                                    row["raw_record"] in ("request", "logging\t1"))
                    self.assertTrue(parsed["native_call_problems"])
            missing = original.replace(b"request\t1\t", b"", 1)
            with patch("replay.subprocess.run", return_value=type("Result", (), {
                    "stdout": missing, "stderr": b"", "returncode": 0})()):
                absent = replay(fixture, d / "main.conf", runner, "fruit", root=d,
                                file_profile_root=d / "main.conf")
            absent_groups = [x["call_group"] for x in absent["stage_observations"][0]["ordered_native_call_outcomes"]]
            self.assertNotIn("request", absent_groups)
            self.assertEqual(absent["stage_observations"][0]["native_call_observation_status"], "unavailable")
            # This producer does not emit a response-call row for this request-only profile.
            self.assertNotIn(b"response\t", original)


def base64_decode(value):
    import base64
    return base64.b64decode(value, validate=True)


if __name__ == "__main__":
    unittest.main()
