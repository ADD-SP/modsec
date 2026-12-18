"""Offline stage-adapter known answers; no corpus or network is involved."""
import subprocess
import tempfile
import unittest
import os
import sys
from pathlib import Path

from adapter import FixtureError, parse_fixture
from engine_stage import encode, stage_expectations, stage_predicate_dispositions


class StageKatTests(unittest.TestCase):
    def test_opt_in_file_profile_runs_through_adapter_entrypoint(self):
        import json
        root = Path(__file__).resolve().parents[2]
        build = subprocess.run(["cargo", "build", "--locked", "-p", "modsec-unit-replay"],
                               cwd=root, capture_output=True, check=False)
        self.assertEqual(build.returncode, 0, build.stderr.decode())
        runner = root / "target/debug/modsec-unit-replay"
        adapter_script = Path(__file__).with_name("engine_stage.py")
        with tempfile.TemporaryDirectory() as directory:
            d = Path(directory)
            (d / "main.conf").write_bytes(b"SecRuleEngine On\nInclude a.conf\nInclude b.conf\n")
            (d / "a.conf").write_bytes(b'SecRule REQUEST_HEADERS:X-Fruit "@streq apple" "id:74601,phase:1,pass,log"\n')
            (d / "b.conf").write_bytes(b'SecRule REQUEST_HEADERS:X-Fruit "@streq pear" "id:74602,phase:1,pass,log"\n')
            fixture = d / "fruit.yaml"
            fixture.write_text("""tests: [{test_id: fruit, stages: [
              {input: {method: GET, headers: [[X-Fruit, apple]]}, output: {log: {expect_id: 74601, no_expect_id: 74602}}},
              {input: {method: GET, headers: [[X-Fruit, pear]]}, output: {log: {expect_id: 74602, no_expect_id: 74601}}}]}]
            """)
            rules = d / "unused.conf"
            rules.write_bytes(b"")

            def run():
                result = subprocess.run([sys.executable, str(adapter_script), str(fixture), str(rules), "fruit",
                                         "--runner", str(runner), "--file-profile-root", str(d)],
                                        capture_output=True, check=False)
                self.assertTrue(result.stdout, result.stderr.decode())
                return result, json.loads(result.stdout)

            result, report = run()
            self.assertEqual(result.returncode, 0, result.stderr.decode())
            self.assertTrue(report["stage_output_assessment"]["complete"],
                            report["stage_output_assessment"])
            self.assertTrue(report["source_receipt"]["complete"])
            self.assertEqual([[x["disposition"] for x in stage["predicate_dispositions"]]
                              for stage in report["prepared_stages"]], [["passed", "passed"], ["passed", "passed"]])
            self.assertEqual([x["actual_ordered_ids"] for x in report["stage_output_assessment"]["stage_records"]],
                             [[74601], [74602]])
            (d / "main.conf").write_bytes(b"SecRuleEngine On\nInclude b.conf\nInclude a.conf\n")
            reordered, reordered_report = run()
            self.assertNotEqual(reordered.returncode, 0)
            self.assertFalse(reordered_report["source_receipt"]["complete"])
            self.assertFalse(reordered_report["stage_output_assessment"]["complete"])
            (d / "main.conf").write_bytes(b"SecRuleEngine On\nInclude absent.conf\n")
            failed, failed_report = run()
            self.assertNotEqual(failed.returncode, 0)
            self.assertFalse(failed_report["source_receipt"]["complete"])
            self.assertFalse(failed_report["stage_output_assessment"]["complete"])
            # The original inline path remains the default and does not require
            # or fabricate a SOURCE receipt.
            (d / "inline.conf").write_bytes(
                b'SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit "@streq apple" "id:74601,phase:1,pass,log"\n')
            inline = subprocess.run([sys.executable, str(adapter_script), str(fixture), str(d / "inline.conf"),
                                     "fruit", "--runner", str(runner)],
                                    capture_output=True, check=False)
            inline_report = json.loads(inline.stdout)
            self.assertEqual(inline.returncode, 0, inline.stderr.decode())
            self.assertIsNone(inline_report["source_receipt"])
            self.assertTrue(inline_report["stage_output_assessment"]["complete"])

    def test_report_rejects_missing_or_unmatched_receipt_and_retains_raw_evidence(self):
        """The CLI report gate must reject receipt failures despite valid stage rows."""
        import base64
        import json
        import sys
        root = Path(__file__).resolve().parents[2]
        build = subprocess.run(["cargo", "build", "--locked", "-p", "modsec-unit-replay"],
                               cwd=root, capture_output=True, check=False)
        self.assertEqual(build.returncode, 0, build.stderr.decode())
        runner = root / "target/debug/modsec-unit-replay"
        adapter_script = Path(__file__).with_name("engine_stage.py")
        with tempfile.TemporaryDirectory() as directory:
            d = Path(directory)
            (d / "main.conf").write_bytes(b"SecRuleEngine On\nInclude a.conf\nInclude b.conf\n")
            (d / "a.conf").write_bytes(b'SecRule REQUEST_HEADERS:X-Fruit "@streq apple" "id:74601,phase:1,pass,log"\n')
            (d / "b.conf").write_bytes(b'SecRule REQUEST_HEADERS:X-Fruit "@streq pear" "id:74602,phase:1,pass,log"\n')
            fixture = d / "fruit.yaml"
            fixture.write_text("""tests: [{test_id: fruit, stages: [
              {input: {method: GET, headers: [[X-Fruit, apple]]}, output: {log: {expect_id: 74601}}}]}]
            """)
            unused = d / "unused.conf"
            unused.write_bytes(b"")
            # A deterministic test shim executes the real locked Rust producer;
            # it alters only its receipt channel, not stage output or exit code.
            shim = d / "runner.py"
            # Build variant shims without changing any producer behavior.
            def write_shim(mode):
                shim.write_text('''#!/usr/bin/env python3
import subprocess, sys
p = subprocess.run([%r, *sys.argv[1:]], input=sys.stdin.buffer.read(), capture_output=True)
receipt = [line for line in p.stdout.splitlines(keepends=True) if line.startswith(b"SOURCE\\t")]
stages = [line for line in p.stdout.splitlines(keepends=True) if not line.startswith(b"SOURCE\\t")]
mode = %r
if mode == "unmatched" and receipt:
    fields = receipt[0].split(b"\\t")
    fields[2] = b"00"
    receipt[0] = b"\\t".join(fields)
if mode != "missing": stages.insert(0, b"".join(receipt))
sys.stdout.buffer.write(b"".join(stages))
sys.stderr.buffer.write(p.stderr)
sys.exit(p.returncode)
''' % (str(runner), mode))
                shim.chmod(0o755)

            for mode in ("missing", "unmatched"):
                write_shim(mode)
                result = subprocess.run([sys.executable, str(adapter_script), str(fixture), str(unused),
                                         "fruit", "--runner", str(shim), "--file-profile-root", str(d)],
                                        capture_output=True, check=False)
                self.assertNotEqual(result.returncode, 0, result.stdout.decode())
                report = json.loads(result.stdout)
                self.assertFalse(report["source_receipt"]["complete"], report)
                self.assertFalse(report["stage_output_assessment"]["complete"], report)
                self.assertEqual(report["stage_output_assessment"]["raw_output"], report["stage_output"])
                self.assertEqual(base64.b64decode(report["stage_output_raw_base64"]),
                                 report["stage_output"].encode())
                if mode == "unmatched":
                    self.assertIn("SOURCE\t", report["source_receipt"]["raw_receipt"])

    def test_file_profile_source_receipt_and_ordered_stage_observation(self):
        import engine_stage
        root = Path(__file__).resolve().parents[2]
        build = subprocess.run(["cargo", "build", "--locked", "-p", "modsec-unit-replay"],
                               cwd=root, capture_output=True, check=False)
        self.assertEqual(build.returncode, 0, build.stderr.decode())
        runner = root / "target/debug/modsec-unit-replay"
        with tempfile.TemporaryDirectory() as directory:
            d = Path(directory)
            a, b = b'a.conf', b'b.conf'
            main = b'SecRuleEngine On\nInclude a.conf\nInclude b.conf\n'
            (d / "a.conf").write_bytes(b'SecRule REQUEST_HEADERS:X-Fruit "@streq apple" "id:74601,phase:1,pass,log"\n')
            (d / "b.conf").write_bytes(b'SecRule REQUEST_HEADERS:X-Fruit "@streq pear" "id:74602,phase:1,pass,log"\n')
            (d / "main.conf").write_bytes(main)
            frame = (b"STAGE\t0\t474554\t2f\t485454502f312e31\nHEADER\t0\t582d4672756974\t6170706c65\n"
                     b"STAGE\t1\t474554\t2f\t485454502f312e31\nHEADER\t1\t582d4672756974\t70656172\n")
            def invoke():
                return subprocess.run([str(runner), "--stage", "--file-evidence", str(d / "main.conf")],
                                      input=frame, capture_output=True, check=False)
            produced = invoke()
            expected = engine_stage._fruit_profile_inputs(d)
            receipt = engine_stage.validate_source_receipt(produced.stdout, expected)
            self.assertTrue(receipt["complete"], receipt)
            self.assertEqual(receipt["reads"][1]["ancestry_path_hex"], [os.fsencode(d / "main.conf").hex()])
            case = parse_fixture(b'tests: [{test_id: fruit, stages: [{input: {method: GET, headers: [[X-Fruit, apple]]}, output: {log: {expect_id: 74601, no_expect_id: 74602}}}, {input: {method: GET, headers: [[X-Fruit, pear]]}, output: {log: {expect_id: 74602, no_expect_id: 74601}}}]}]')[0]
            observation = engine_stage.assess_stage_output(case, produced.stdout)
            self.assertTrue(observation["complete"], observation)
            self.assertEqual(observation["stored_log_ids"], {0: [74601], 1: [74602]})
            for mutated in (produced.stdout.replace(b"SOURCE\t1", b"SOURCE\t2", 1),
                            produced.stdout.replace(b"SOURCE\t1", b"", 1), b""):
                self.assertFalse(engine_stage.validate_source_receipt(mutated, expected)["complete"])
            (d / "main.conf").write_bytes(b'SecRuleEngine On\nInclude b.conf\nInclude a.conf\n')
            reordered = invoke()
            reordered_expected = [(expected[0][0], expected[0][1], expected[0][2], (d / "main.conf").read_bytes()),
                (expected[2][0], expected[2][1], expected[2][2], expected[2][3]),
                (expected[1][0], expected[1][1], expected[1][2], expected[1][3])]
            self.assertTrue(engine_stage.validate_source_receipt(reordered.stdout, reordered_expected)["complete"])
            self.assertFalse(engine_stage.validate_source_receipt(reordered.stdout, expected)["complete"])
            renamed = d / "renamed"
            renamed.mkdir()
            (renamed / "main.conf").write_bytes((d / "main.conf").read_bytes())
            (renamed / "a.conf").write_bytes((d / "a.conf").read_bytes())
            (renamed / "b.conf").write_bytes((d / "b.conf").read_bytes())
            moved = subprocess.run([str(runner), "--stage", "--file-evidence", str(renamed / "main.conf")],
                                   input=frame, capture_output=True, check=False)
            self.assertFalse(engine_stage.validate_source_receipt(moved.stdout, expected)["complete"])
            (d / "main.conf").write_bytes(b'SecRuleEngine On\nInclude absent.conf\n')
            failed = invoke()
            self.assertNotEqual(failed.returncode, 0)
            self.assertFalse(engine_stage.validate_source_receipt(failed.stdout, expected)["complete"])
            self.assertFalse(engine_stage.assess_stage_output(case, failed.stdout)["complete"])

    def test_predicate_projection_consumes_real_producer_output_and_changed_evidence(self):
        root = Path(__file__).resolve().parents[2]
        runner = root / "target/debug/modsec-unit-replay"
        if not runner.is_file():
            self.skipTest("build verification/unit-replay before running KAT")
        rules = (b'SecRuleEngine On\n'
                 b'SecRule REQUEST_HEADERS:X-Fruit "@streq apple" "id:73601,phase:1,pass,log"\n'
                 b'SecRule REQUEST_HEADERS:X-Fruit "@streq pear" "id:73602,phase:1,pass,log"\n'
                 b'SecAction "id:73603,phase:5,pass,log,msg:\'fruit marker\'"\n')

        def run_with(header_value):
            raw = ("tests:\n- test_id: fruit\n  stages:\n"
                   "  - input: {method: GET, uri: /, headers: [[X-Fruit, " + header_value + "]] }\n"
                   "    output: {log: {expect_id: 73601, no_expect_id: 73602, expect_ids: [73603]}}\n")
            case = parse_fixture(raw.encode(), "synthetic-fruit.yaml")[0]
            with tempfile.TemporaryDirectory() as directory:
                fixture = Path(directory) / "fruit.yaml"
                fixture.write_bytes(raw.encode())
                wire, unsupported = encode(rules, fixture, "fruit")
                self.assertEqual(unsupported, ["stage_0:assertions_not_evaluated"])
                produced = subprocess.run([str(runner), "--stage"], input=wire,
                                          capture_output=True, check=False)
            assessment = __import__("engine_stage").assess_stage_output(case, produced.stdout)
            self.assertEqual(produced.returncode, 0, produced.stderr.decode())
            self.assertTrue(assessment["complete"])
            predicates = stage_predicate_dispositions(case.stages[0].predictions, True,
                                                       assessment, 0)
            return predicates, assessment

        apple, apple_observation = run_with("apple")
        self.assertEqual([item["disposition"] for item in apple],
                         ["passed", "passed", "passed"])
        self.assertEqual(apple_observation["stored_log_ids"][0], [73601, 73603])
        pear, pear_observation = run_with("pear")
        self.assertEqual([item["disposition"] for item in pear],
                         ["failed", "failed", "passed"])
        self.assertEqual(pear_observation["stored_log_ids"][0], [73602, 73603])

    def test_real_rust_producer_to_paired_report(self):
        """Run the Rust bridge, adapt its assessment, identity-join, and gate predicates."""
        import hashlib
        from paired_report import paired_report, rust_observations
        root = Path(__file__).resolve().parents[2]
        runner = root / "target/debug/modsec-unit-replay"
        if not runner.is_file():
            self.skipTest("build verification/unit-replay before running KAT")
        rules = (b'SecRuleEngine On\n'
                 b'SecRule REQUEST_HEADERS:X-Fruit "@streq apple" "id:73611,phase:1,pass,log"\n')
        fixture_bytes = (b'tests:\n- test_id: fruit\n  stages:\n'
                         b'  - input: {method: GET, uri: /apple, headers: [[X-Fruit, apple]]}\n'
                         b'    output: {log: {expect_ids: [73611, 73611]}}\n'
                         b'  - input: {method: GET, uri: /pear, headers: [[X-Fruit, pear]]}\n'
                         b'    output: {log: {no_expect_id: 73611}}\n')
        case = parse_fixture(fixture_bytes, "fruit.yaml")[0]
        digest = hashlib.sha256(fixture_bytes).hexdigest()
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "fruit.yaml"
            path.write_bytes(fixture_bytes)
            wire, _ = encode(rules, path, "fruit")
            produced = subprocess.run([str(runner), "--stage", "--retain-v1", "--load-receipts-v1"], input=wire,
                                      capture_output=True, check=False)
        self.assertEqual(produced.returncode, 0, produced.stderr.decode())
        import engine_stage
        assessment = engine_stage.assess_stage_output(case, produced.stdout)
        identity = {"path": "fruit.yaml", "sha256": digest, "ordinal": 0}
        observations = rust_observations(identity, assessment)
        from producer_conversion import bind_rust_receipt_bundle
        import json
        receipt_line = next(line for line in produced.stderr.decode().splitlines()
                            if line.startswith("RUST_RECEIPTS_V1\t"))
        receipt = json.loads(receipt_line.split("\t", 1)[1])
        receipt["source_identity"] = identity
        from producer_conversion import convert_rust
        observations = bind_rust_receipt_bundle(convert_rust(produced.stdout.decode(), identity), receipt)
        inventory = {"files": [{"path": "fruit.yaml", "sha256": digest,
            "load_identity": {"rust": {"load_instance": "0",
                "profile_identity": receipt["load_instances"][0]["profile_identity"]}}, "tests": [{
            "identity": {**identity}, "stages": [
                 {"ordinal": i, "identity": {**identity, "stage_ordinal": i},
                 "load_identity": {"rust": {"load_instance": "0",
                     "profile_identity": receipt["load_instances"][0]["profile_identity"]}},
                 "expectation": {"log": case.stages[i].predictions["log"]}}
                for i in range(2)]}]}]}
        report = paired_report(inventory, [], observations)
        self.assertEqual([row["rust"][0]["observation_status"] for row in report["rows"]],
                         ["complete", "complete"])
        self.assertEqual(report["rows"][0]["rust"][0]["actual_ordered_ids"], [73611])
        assertions = report["rows"][0]["rust"][0]["assertions"]
        self.assertEqual([(a["predicate"], a["expected"], a["disposition"]) for a in assertions],
                         [("expect_ids", [73611, 73611], "passed")])
        self.assertEqual(report["rows"][1]["rust"][0]["actual_ordered_ids"], [])

        # Mutate bytes emitted by the real producer, then parse and adapt that
        # transcript; never substitute synthetic stage_records into assessment.
        # The complete second stage is an observed-empty channel, unlike a
        # missing LOGGING boundary, which must remain unavailable.
        self.assertTrue(report["rows"][1]["rust"][0]["raw"]["stored_channel_observed"])
        self.assertEqual(report["rows"][1]["rust"][0]["actual_ordered_ids"], [])
        mutations = (
            produced.stdout.replace(b"STAGE\t0\tLOGGING", b"STAGE\t0\tBROKEN", 1),
            produced.stdout[:-1],
            produced.stdout + b"STAGE\t0\tLOGGING\tContinue\taudit=false\t73611\n",
            produced.stdout.replace(b"STAGE\t1\tLOGGING", b"STAGE\t1\tBROKEN", 1),
        )
        for mutated in mutations:
            damaged = engine_stage.assess_stage_output(case, mutated)
            damaged_rows = rust_observations(identity, damaged)
            damaged_report = paired_report(inventory, [], damaged_rows)
            self.assertTrue(all(row["rust"][0]["observation_status"] != "complete"
                                for row in damaged_report["rows"]))
            self.assertTrue(all(not row["rust"][0]["assertions"]
                                for row in damaged_report["rows"]))
            self.assertEqual(damaged_rows[0]["raw_output"],
                             mutated.decode("utf-8", errors="replace"))
        # Duplicate output is rejected as an incomplete lifecycle, not silently
        # normalized into a valid observation.
        duplicate_rows = rust_observations(identity, engine_stage.assess_stage_output(
            case, produced.stdout + b"STAGE\t0\tLOGGING\tContinue\taudit=false\t73611\n"))
        self.assertEqual(duplicate_rows[0]["actual_ordered_ids"], [73611])
        self.assertEqual(duplicate_rows[0]["raw_output"],
                         (produced.stdout + b"STAGE\t0\tLOGGING\tContinue\taudit=false\t73611\n").decode())

    def test_stored_log_id_predicates_follow_actual_ordered_stage_output(self):
        raw = b'''tests:\n- test_id: fruit\n  stages:\n  - input: {method: GET}\n    output: {log: {expect_ids: [71, 71], no_expect_id: 72}}\n  - input: {method: POST}\n    output: {log: {expect_id: 72, no_expect_id: 71}}\n'''
        case = parse_fixture(raw, "synthetic-fruit.yaml")[0]
        output = (b"LOAD\tok\t1\n"
                  b"STAGE\t0\tHEADERS\tContinue\t\n"
                  b"STAGE\t0\tLOGGING\tContinue\taudit=false\t71,71\n"
                  b"STAGE\t1\tHEADERS\tContinue\t\n"
                  b"STAGE\t1\tLOGGING\tContinue\taudit=unavailable\t72\n")
        assessed = __import__("engine_stage").assess_stage_output(case, output)
        self.assertTrue(assessed["complete"])
        self.assertEqual([row["phase"] for row in assessed["ordered_phase_outcomes"]],
                         ["HEADERS", "LOGGING", "HEADERS", "LOGGING"])
        self.assertEqual(assessed["ordered_phase_outcomes"][1]["audit_decisions"][0]["result"], "false")
        self.assertEqual(assessed["ordered_phase_outcomes"][3]["audit_decisions"][0]["result"], "unavailable")
        first = stage_predicate_dispositions(case.stages[0].predictions, True, assessed, 0)
        second = stage_predicate_dispositions(case.stages[1].predictions, True, assessed, 1)
        self.assertEqual([r["disposition"] for r in first], ["passed", "passed", "passed"])
        self.assertEqual([r["disposition"] for r in second], ["passed", "passed"])

    def test_stored_log_predicate_needs_complete_transcript_and_distinguishes_empty(self):
        case = parse_fixture(b'''tests:\n- test_id: empty\n  stages:\n  - input: {method: GET}\n    output: {log: {no_expect_id: 71}}\n''')[0]
        from engine_stage import assess_stage_output
        complete = assess_stage_output(case, b"LOAD\tok\t1\nSTAGE\t0\tHEADERS\tContinue\t\nSTAGE\t0\tLOGGING\tContinue\taudit=false\t\n")
        self.assertEqual(complete["stored_log_ids"], {0: []})
        self.assertEqual(stage_predicate_dispositions(case.stages[0].predictions, True, complete, 0)[0]["disposition"], "passed")
        truncated = assess_stage_output(case, b"LOAD\tok\t1\nSTAGE\t0\tHEADERS\tContinue\t\n")
        self.assertNotIn(0, truncated["stored_log_ids"])
        self.assertEqual(stage_predicate_dispositions(case.stages[0].predictions, True, truncated, 0)[0]["disposition"], "incomplete")

    def test_predicates_are_stage_local_ordered_and_never_inferred(self):
        case = parse_fixture(b'''tests:
- test_id: stages
  stages:
  - input: {method: POST}
    output: {status: 403, log: {expect_ids: [7, 7], no_expect_id: 8}}
  - input: {method: GET}
    output: {log: {expect_id: 9}}
''')[0]
        complete = {"complete": True}
        first = stage_predicate_dispositions(case.stages[0].predictions, True, complete, 0)
        self.assertEqual([(x["path"], x["element_index"], x["expected"], x["disposition"])
                          for x in first], [
            ("output.status", 0, 403, "unsupported"),
            ("output.log.expect_ids", 0, 7, "unsupported"),
            ("output.log.expect_ids", 1, 7, "unsupported"),
            ("output.log.no_expect_id", 0, 8, "unsupported")])
        self.assertTrue(all(x["stage_index"] == 0 for x in first))
        second = stage_predicate_dispositions(case.stages[1].predictions, True, complete, 1)
        self.assertEqual(second[0]["expected"], 9)
        self.assertEqual(second[0]["stage_index"], 1)
        self.assertIn("no trusted host status", first[0]["reason"])
        self.assertEqual(first[1]["reason"], "stored rule channel unavailable")

    def test_malformed_unknown_incomplete_empty_and_missing_are_distinct(self):
        invalid = {"status": True, "log": {"expect_id": "7", "expect_ids": [7, False],
                                              "future": 1}}
        result = stage_predicate_dispositions(invalid, True, {"complete": True}, 2)
        self.assertEqual([x["disposition"] for x in result],
                         ["malformed", "malformed", "malformed", "malformed", "unknown"])
        valid = {"status": 200, "log": {"expect_ids": [1, 2]}}
        incomplete = stage_predicate_dispositions(valid, True, {"complete": False}, 0)
        self.assertEqual([x["disposition"] for x in incomplete], ["incomplete"] * 3)
        self.assertEqual(stage_predicate_dispositions({}, True, {"complete": True}, 0), [])
        absent = stage_predicate_dispositions({}, False, {"complete": True}, 0)
        self.assertEqual(absent[0]["disposition"], "missing")

    def test_all_stage_expectations_keep_identity_and_predicate_state(self):
        raw = b'''rule_id: 71\ntests:\n- test_id: labels\n  stages:\n  - input: {method: GET}\n    output: {status: 200}\n  - input: {method: POST}\n    output: {outer: {nested: 3}, status: 201}\n'''
        case = parse_fixture(raw, "synthetic.yaml")[0]
        records = stage_expectations(case)
        self.assertEqual([item["stage_index"] for item in records], [0, 1])
        self.assertTrue(all(item["source"] == "synthetic.yaml" and item["rule_id"] == 71 and item["test_id"] == "labels" for item in records))
        self.assertEqual(records[0]["expectation"], {"status": 200})
        self.assertEqual(records[0]["predicate_states"], [{"path": "output.status", "state": "supported"}])
        states = {item["path"]: item["state"] for item in records[1]["predicate_states"]}
        self.assertEqual(states, {"output.outer.nested": "unknown", "output.status": "supported"})
        self.assertEqual(records[1]["assertion_status"], "not_evaluated")

    def test_nested_unknown_and_malformed_known_predicates_are_classified(self):
        raw = b'''tests:\n- test_id: nested\n  stages:\n  - input: {method: GET}\n    output: {log: {future_predicate: {nested: true}, expect_id: "not-an-id", expect_ids: [71, bad]}}\n'''
        record = stage_expectations(parse_fixture(raw, "synthetic.yaml")[0])[0]
        states = {item["path"]: item["state"] for item in record["predicate_states"]}
        self.assertEqual(states, {
            "output.log.future_predicate.nested": "unknown",
            "output.log.expect_id": "invalid",
            "output.log.expect_ids": "invalid",
        })
        self.assertEqual(record["assertion_status"], "not_evaluated")

    def test_lookalike_namespaces_do_not_match_supported_leaf_names(self):
        raw = b'''tests:\n- test_id: lookalikes\n  stages:\n  - input: {method: GET}\n    output: {other: {status: 403}, log: {other: {expect_id: 7}, nested: {status: 201}}}\n'''
        record = stage_expectations(parse_fixture(raw, "synthetic.yaml")[0])[0]
        states = {item["path"]: item["state"] for item in record["predicate_states"]}
        self.assertEqual(states, {
            "output.other.status": "unknown",
            "output.log.other.expect_id": "unknown",
            "output.log.nested.status": "unknown",
        })
        dispositions = stage_predicate_dispositions(record["expectation"], True,
                                                     {"complete": True}, 0)
        self.assertEqual([item["disposition"] for item in dispositions], ["unknown"] * 3)

    def test_empty_expectation_is_not_missing_and_input_channel_presence_is_retained(self):
        case = parse_fixture(b"tests: [{test_id: x, stages: [{input: {method: GET}, output: {}}] }]")[0]
        record = stage_expectations(case)[0]
        self.assertTrue(record["expectation_present"])
        self.assertEqual(record["expectation"], {})
        self.assertEqual(record["predicate_states"], [])
        self.assertEqual(record["assertion_status"], "not_evaluated")
        absent = stage_expectations(parse_fixture(b"tests: [{test_id: x, stages: [{input: {method: GET}}] }]")[0])[0]
        self.assertFalse(absent["expectation_present"])
        self.assertEqual(absent["assertion_status"], "missing")

    def test_valid_round_trips_through_adapter_encoder_and_rust(self):
        root = Path(__file__).resolve().parents[2]
        runner = root / "target/debug/modsec-unit-replay"
        if not runner.is_file():
            self.skipTest("build verification/unit-replay before running KAT")
        source = b'''tests:\n- test_id: valid\n  stages:\n  - input: {method: GET, uri: /, response_status: 200, response_headers: [[X, ok]], response_body: fine}\n'''
        with tempfile.TemporaryDirectory() as d:
            fixture = Path(d) / "fixture.yaml"
            fixture.write_bytes(source)
            cases = parse_fixture(source, fixture.name)
            self.assertEqual(cases[0].stages[0].input["response_status"], 200)
            wire, unsupported = encode(b"SecRuleEngine On\n", fixture, "valid")
            self.assertEqual(unsupported, [])
            result = subprocess.run([str(runner), "--stage"], input=wire, capture_output=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        self.assertIn(b"LOAD\tok\t1", result.stdout)
        self.assertIn(b"STAGE\t0\tRESPONSE_HEADERS", result.stdout)
        self.assertIn(b"STAGE\t0\tRESPONSE_BODY", result.stdout)

    def test_invalid_yaml_is_rejected_by_both_layers(self):
        raw = b"tests: [\n"
        with self.assertRaises(FixtureError):
            parse_fixture(raw, "bad.yaml")
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "bad.yaml"
            path.write_bytes(raw)
            with self.assertRaises(FixtureError):
                encode(b"", path, "x")

    def test_missing_method_uses_go_ftw_default(self):
        self.assertEqual(parse_fixture(b"tests: [{test_id: x, stages: [{input: {uri: /}}]}]")[0].stages[0].input, {"uri": "/"})
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "missing.yaml"
            path.write_text("tests: [{test_id: x, stages: [{input: {uri: /}}]}]")
            wire, unsupported = encode(b"", path, "x")
            self.assertIn(b"STAGE\t0\t474554\t2f\t485454502f312e31", wire)
            self.assertEqual(unsupported, [])

    def test_phase_five_runs_after_prior_intervention_and_load_failure_is_distinct(self):
        root = Path(__file__).resolve().parents[2]
        runner = root / "target/debug/modsec-unit-replay"
        if not runner.is_file():
            self.skipTest("build verification/unit-replay before running KAT")
        source = b"""tests:
- test_id: logging
  stages:
  - input: {method: POST, uri: /}
"""
        rules = (b'SecRuleEngine On\n'
                 b'SecRule REQUEST_METHOD "@streq POST" "id:73901,phase:1,deny,status:403"\n'
                 b'SecRule REQUEST_METHOD "@streq POST" "id:73902,phase:5,pass,log"\n')
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "case.yaml"
            fixture.write_bytes(source)
            wire, unsupported = encode(rules, fixture, "logging")
            self.assertEqual(unsupported, [])
            result = subprocess.run([str(runner), "--stage"], input=wire, capture_output=True, check=False)
            failed = subprocess.run(
                [str(runner), "--stage"],
                input=b"RULES\t" + b"53656352756c65456e67696e65204f6e0a53656352756c6520626164" + b"\n",
                capture_output=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        output = result.stdout.decode()
        self.assertIn("STAGE\t0\tHEADERS\tDeny", output)
        self.assertIn("STAGE\t0\tLOGGING\t", output)
        self.assertIn("audit=false", output)
        self.assertIn("73901,73902", output)
        self.assertNotEqual(failed.returncode, 0)
        self.assertIn(b"LOAD\terror\t", failed.stdout)
        self.assertNotIn(b"STAGE\t0\tLOGGING", failed.stdout)

    def test_orphan_response_and_unknown_fields_are_not_lost(self):
        raw = b"""tests:
- test_id: x
  stages:
  - input: {method: GET, response_body: body, mystery: value}
    output: {status: 200}
"""
        parsed = parse_fixture(raw)[0].stages[0]
        self.assertEqual(parsed.input["response_body"], "body")
        self.assertEqual(parsed.input["mystery"], "value")
        self.assertEqual(parsed.predictions, {"status": 200})
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "orphan.yaml"
            path.write_bytes(raw)
            wire, unsupported = encode(b"SecRuleEngine On\n", path, "x")
        self.assertEqual(unsupported, ["stage_0:mystery", "stage_0:response_body", "stage_0:assertions_not_evaluated"])
        runner = Path(__file__).resolve().parents[2] / "target/debug/modsec-unit-replay"
        if not runner.is_file():
            self.skipTest("build verification/unit-replay before running KAT")
        result = subprocess.run([str(runner), "--stage"], input=wire, capture_output=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        self.assertIn(b"LOAD\tok\t1", result.stdout)
        self.assertIn(b"STAGE\t0\tHEADERS", result.stdout)

    def test_malformed_headers_fail_in_encoder(self):
        raw = b"tests: [{test_id: x, stages: [{input: {method: GET, headers: [broken]}}]}]"
        self.assertEqual(len(parse_fixture(raw)[0].stages), 1)
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "malformed.yaml"
            path.write_bytes(raw)
            with self.assertRaisesRegex(ValueError, "malformed header pair"):
                encode(b"", path, "x")


if __name__ == "__main__":
    unittest.main()
