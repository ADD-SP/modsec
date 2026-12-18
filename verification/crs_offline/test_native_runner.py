"""Known-answer smoke tests for the unmodified v3.0.17 public C++ API."""
from __future__ import annotations

import shlex
import subprocess
import tempfile
import unittest
import struct
from pathlib import Path

ROOT = Path(__file__).parent


class NativeRunnerTests(unittest.TestCase):
    def test_native_transaction_association_requires_matching_tx_bind_and_state(self):
        import sys
        sys.path.insert(0, str(ROOT))
        from replay import parse_native_transaction_associations
        good = "\n".join(("TX\t1\tnative.m_id\tactual-id\t2f",
            "ENGINE_STATE\t1\tinitial\tnative.getRuleEngineState\t1\tEnabled",
            "BIND\t1\tinitial\tnative.getRuleEngineState\tactual-id\t1\tEnabled"))
        result = parse_native_transaction_associations(good, 1)
        self.assertEqual(result["status"], "observed")
        self.assertEqual(result["stages"][0]["transaction_id"], "actual-id")
        self.assertEqual(parse_native_transaction_associations(good.replace("actual-id\t1", "other-id\t1"), 1)["status"], "invalid")
        self.assertEqual(parse_native_transaction_associations(good.rsplit("\n", 1)[0], 1)["stages"][0]["status"], "missing")
        crosswired = good.replace("\tactual-id\t1\tEnabled", "\tother-id\t1\tEnabled")
        self.assertEqual(parse_native_transaction_associations(crosswired, 1)["stages"][0]["status"], "crosswired")

    @staticmethod
    def frame(method: bytes = b"GET", uri: bytes = b"/", headers=(), body: bytes = b"") -> bytes:
        def item(value: bytes) -> bytes:
            return struct.pack(">I", len(value)) + value
        return b"MRQ1" + item(method) + item(uri) + item(b"1.1") + struct.pack(">I", len(headers)) + b"".join(item(k)+item(v) for k,v in headers) + item(body)
    @staticmethod
    def response_frame(response_status=200, response_headers=(), response_body=b"", **request) -> bytes:
        frame = NativeRunnerTests.frame(**request).replace(b"MRQ1", b"MRQ2", 1)
        def item(value: bytes) -> bytes:
            return struct.pack(">I", len(value)) + value
        return frame + struct.pack(">I", response_status) + item(b"HTTP/1.1") + struct.pack(">I", len(response_headers)) + b"".join(item(k)+item(v) for k,v in response_headers) + item(response_body)

    @staticmethod
    def sequence(*frames: bytes) -> bytes:
        return b"MRS1" + struct.pack(">I", len(frames)) + b"".join(frames)
    @classmethod
    def setUpClass(cls) -> None:
        cls.tmp = tempfile.TemporaryDirectory()
        cls.binary = Path(cls.tmp.name) / "native_runner"
        flags = subprocess.check_output(["pkg-config", "--cflags", "--libs", "modsecurity"], text=True)
        subprocess.run(["c++", "-std=c++17", str(ROOT / "native_runner.cpp"), "-o", str(cls.binary),
                        *shlex.split(flags)], check=True)

    @classmethod
    def tearDownClass(cls) -> None:
        cls.tmp.cleanup()

    def run_rules(self, rules: str, method: str = "GET") -> subprocess.CompletedProcess[bytes]:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "known.conf"
            path.write_text(rules)
            result = subprocess.run([str(self.binary), str(path)], input=self.frame(method.encode()), capture_output=True)
            result.stdout=result.stdout.decode(); result.stderr=result.stderr.decode()
            return result

    def test_encoded_binary_body_reaches_native_transaction(self):
        import base64, sys
        sys.path.insert(0, str(ROOT))
        from adapter import parse_fixture
        from engine_stage import encode
        raw = b'POST /binary HTTP/1.1\r\nContent-Length: 3\r\n\r\n\xff\x00A'
        fixture = b'tests:\n- test_id: binary\n  stages:\n  - input:\n      encoded_request: ' + base64.b64encode(raw) + b'\n'
        rules = b'SecRuleEngine On\nSecRule REQUEST_BODY "@contains A" "id:919991,phase:2,pass,log,msg:\'binary body\'"\n'
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'rules.conf'
            fixture_path = Path(tmp) / 'fixture.yaml'
            fixture_path.write_bytes(fixture)
            case = parse_fixture(fixture_path.read_bytes(), fixture_path.as_posix())[0]
            wire, unsupported = encode(rules, fixture_path, 'binary')
            self.assertEqual(unsupported, [])
            fields = [line.split('\t') for line in wire.decode().splitlines()]
            stage = next(row for row in fields if row[0] == 'STAGE')
            headers = [(bytes.fromhex(row[2]), bytes.fromhex(row[3])) for row in fields if row[0] == 'HEADER']
            body = bytes.fromhex(next(row[2] for row in fields if row[0] == 'BODY'))
            request = self.frame(bytes.fromhex(stage[2]), bytes.fromhex(stage[3]), headers, body)
            path.write_bytes(rules)
            result = subprocess.run([str(self.binary), str(path)], input=request, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(b'919991', result.stdout)

    def test_match_logs_exact_identifier_and_disrupts(self) -> None:
        result = self.run_rules('''SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:910001,phase:1,deny,status:403,log,msg:'known match'"
''', "POST")
        self.assertEqual(result.returncode, 0, result.stderr)
        # The transaction exposes a positive logged rule and intervention, but
        # this installed v3.0.17 callback path did not deliver RuleMessage.
        self.assertNotIn("log\t910001\t", result.stdout)
        self.assertIn("rule\t910001\tphase=1", result.stdout)
        self.assertIn("logging\t1\t1\tstored_channel=observed", result.stdout)
        self.assertIn("intervention=1\tstatus=403", result.stdout)
        self.assertEqual(result.stdout.count("rule\t"), 1)

    def test_actual_phase_call_observations_are_separate_from_request_aggregate(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "phase.conf"
            path.write_text("SecRuleEngine On\n")
            result = subprocess.run([str(self.binary), "--file-profile", str(path)],
                                    input=self.frame(body=b"synthetic-body"), capture_output=True)
            empty = subprocess.run([str(self.binary), "--file-profile", str(path)],
                                   input=self.frame(), capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        phases = [line.decode().split("\t") for line in result.stdout.splitlines()
                  if line.startswith(b"PHASE\t")]
        self.assertEqual([row[4] for row in phases],
                         ["CONNECTION", "URI", "REQUEST_HEADERS", "REQUEST_BODY",
                          "RESPONSE_HEADERS", "RESPONSE_BODY", "LOGGING"])
        self.assertTrue(all(row[2] == "native.m_id" and row[3].startswith("fruit-") for row in phases))
        self.assertTrue(all(row[5] != "unavailable" for row in phases[:4] + phases[-1:]))
        self.assertEqual([row[5] for row in phases[4:6]], ["unavailable", "unavailable"])
        self.assertIn(b"BOUND\t1\tHEADERS", result.stdout)
        # Empty response/request body has no process*Body call; it is explicitly
        # unavailable rather than pretending the preceding aggregate measured it.
        self.assertEqual(empty.returncode, 0, empty.stderr.decode())
        empty_phase = next(line for line in empty.stdout.splitlines()
                           if line.startswith(b"PHASE\t1\tnative.m_id\t") and b"REQUEST_BODY" in line)
        self.assertTrue(empty_phase.endswith(b"\tunavailable"))

    def test_nonmatch_has_no_rule_identifier_or_log(self) -> None:
        result = self.run_rules('''SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:910002,phase:1,deny,status:403,log,msg:'known match'"
''', "GET")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn("log\t", result.stdout)
        self.assertNotIn("rule\t", result.stdout)
        self.assertNotIn("log\t910002", result.stdout)
        self.assertIn("intervention=0", result.stdout)

    def test_native_sequence_keeps_transactions_separate_on_one_profile(self) -> None:
        rules='''SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:71001,phase:1,deny,status:418"
SecRule REQUEST_URI "@streq /mark" "id:71002,phase:1,pass,log"
'''
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"sequence.conf"; path.write_text(rules)
            result=subprocess.run([str(self.binary),str(path)],input=self.sequence(self.frame(method=b"POST"),self.frame(uri=b"/mark"),self.frame()),capture_output=True)
        self.assertEqual(result.returncode,0,result.stderr)
        self.assertEqual(result.stdout.count(b"load\t"),1)
        self.assertIn(b"request\t1\tintervention=1\tstatus=418",result.stdout)
        self.assertIn(b"request\t1\tintervention=0\tstatus=0",result.stdout)
        rules_seen=[line for line in result.stdout.splitlines() if line.startswith(b"rule\t")]
        self.assertEqual(rules_seen,[b"rule\t71001\tphase=1",b"rule\t71002\tphase=1"])
        self.assertIn(b"stage\t3\tresult=0",result.stdout)
        self.assertEqual([line for line in result.stdout.splitlines() if line.startswith(b"logging\t")],
                         [b"logging\t1\t1\tstored_channel=observed", b"logging\t2\t1\tstored_channel=observed", b"logging\t3\t1\tstored_channel=observed"])

    def test_time_epoch_assignment_is_visible_to_later_native_rule(self) -> None:
        result = self.run_rules('''SecRuleEngine On
SecRule TIME_EPOCH "@rx ^[0-9]+$" "id:950001,phase:1,pass,nolog,setvar:TX.fruit=%{TIME_EPOCH}"
SecRule TX:fruit "@rx ^[0-9]+$" "id:950002,phase:1,deny,status:403,nolog"
''')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("load\t2", result.stdout)
        # nolog deliberately hides rule-message evidence; the intervention
        # proves the later TX predicate consumed the assigned epoch value.
        self.assertIn("intervention=1\tstatus=403", result.stdout)

    def test_two_stage_native_known_answer(self) -> None:
        """One loaded profile evaluates independent POST then GET transactions."""
        rules='''SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:71011,phase:1,deny,status:403"
'''
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"two-stage-kat.conf"; path.write_text(rules)
            result=subprocess.run([str(self.binary),str(path)],
                                  input=self.sequence(self.frame(method=b"POST"), self.frame(method=b"GET")),
                                  capture_output=True)
        self.assertEqual(result.returncode,0,result.stderr)
        self.assertEqual(result.stdout.count(b"load\t"),1)
        self.assertIn(b"request\t1\tintervention=1\tstatus=403",result.stdout)
        self.assertIn(b"request\t1\tintervention=0\tstatus=0",result.stdout)
        self.assertEqual([line for line in result.stdout.splitlines() if line.startswith(b"stage\t")],
                         [b"stage\t1\tresult=0",b"stage\t2\tresult=0"])
        self.assertEqual([line for line in result.stdout.splitlines() if line.startswith(b"rule\t")],
                         [b"rule\t71011\tphase=1"])

    def test_native_sequence_preserves_nonstandard_second_transaction_version(self) -> None:
        malformed=self.frame().replace(b"1.1",b"1.x",1)
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"sequence.conf"; path.write_text("SecRuleEngine On\n")
            result=subprocess.run([str(self.binary),str(path)],input=self.sequence(self.frame(),malformed),capture_output=True)
        self.assertEqual(result.returncode,0,result.stderr)
        self.assertIn(b"request\t1",result.stdout)
        self.assertIn(b"stage\t2\tresult=0",result.stdout)

    def test_callback_identifier_is_not_a_nearby_expected_identifier(self) -> None:
        result = self.run_rules('''SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:910011,phase:1,pass,log,msg:'different identifier'"
''', "POST")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("log\t910011\tphase=1\ttx=", result.stdout)
        self.assertIn("bytes=", result.stdout)
        self.assertIn("rule\t910011\tphase=1", result.stdout)
        self.assertNotIn("log\t910010\t", result.stdout)
        self.assertNotIn("log\t910010\t", result.stdout)

    def test_supplied_header_is_forwarded_and_default_is_not_substituted(self) -> None:
        rules = '''SecRuleEngine On
SecRule REQUEST_HEADERS:X-Control "@streq synthetic-value" "id:910004,phase:1,pass,log,msg:'header observed'"
'''
        supplied = self.run_rules(rules, "GET")
        # Host is still absent unless supplied; explicit control uses a small
        # dedicated invocation because the runner accepts ordered name/value pairs.
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "header.conf"; path.write_text(rules)
            present = subprocess.run([str(self.binary), str(path)], input=self.frame(headers=((b"X-Control",b"synthetic-value"),)), capture_output=True)
        present.stdout = present.stdout.decode(); present.stderr = present.stderr.decode()
        self.assertEqual(supplied.returncode, 0, supplied.stderr)
        self.assertNotIn("rule\t910004", supplied.stdout)
        self.assertIn("rule\t910004", present.stdout)

    def test_nolog_match_is_not_emitted_to_callback(self) -> None:
        result = self.run_rules('''SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:910003,phase:1,pass,nolog,msg:'suppressed'"
''', "POST")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn("log\t", result.stdout)
        self.assertNotIn("rule\t", result.stdout)
        self.assertNotIn("log\t910003", result.stdout)
        self.assertIn("intervention=0", result.stdout)

    def test_invalid_rules_fail_load(self) -> None:
        result = self.run_rules("this is not a SecLang directive\n")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("profile_load_failed", result.stderr)

    def test_framed_nul_body_and_ordered_duplicate_headers_reach_engine(self) -> None:
        rules = '''SecRuleEngine On
SecRule REQUEST_HEADERS:X-Control "@contains second" "id:910005,phase:1,pass,log,msg:'header'"
SecRule REQUEST_BODY "@contains bodytoken" "id:910006,phase:2,pass,log,msg:'body'"
'''
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"framed.conf"; path.write_text(rules)
            result=subprocess.run([str(self.binary),str(path)], input=self.frame(headers=((b"X-Control",b"first"),(b"X-Control",b"second")),body=b"A\x00bodytoken"),capture_output=True)
        self.assertEqual(result.returncode,0,result.stderr.decode())
        self.assertIn(b"rule\t910005",result.stdout)
        self.assertIn(b"rule\t910006",result.stdout)

    def test_framed_response_body_is_length_aware_and_runs_response_phase(self) -> None:
        rules = '''SecRuleEngine On
SecResponseBodyAccess On
SecRule RESPONSE_BODY "@contains response-token" "id:910007,phase:4,pass,log,msg:'response body observed'"
'''
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"response.conf"; path.write_text(rules)
            frame=self.response_frame(response_body=b"A\x00response-token")
            result=subprocess.run([str(self.binary),str(path)],input=frame,capture_output=True)
        self.assertEqual(result.returncode,0,result.stderr.decode())
        self.assertIn(b"response\t",result.stdout)
        self.assertIn(b"rule\t910007\tphase=4",result.stdout)

    def test_response_phase_does_not_run_without_response_frame(self) -> None:
        rules='''SecRuleEngine On
SecRule RESPONSE_BODY "@contains response-token" "id:910008,phase:4,pass,log,msg:'response body observed'"
'''
        result=self.run_rules(rules)
        self.assertEqual(result.returncode,0,result.stderr)
        self.assertNotIn("rule\t910008",result.stdout)

    def test_replay_response_header_observation_two_stages_and_mutations(self):
        """Exercise fixture encoder -> MRQ3 -> native producer, not a frame-only helper."""
        import yaml
        import replay
        rules = '''SecRuleEngine On
SecRule RESPONSE_HEADERS:X-Fruit "@streq apple" "id:912001,phase:3,pass,log,msg:'apple response'"
SecRule RESPONSE_HEADERS:X-Fruit "@streq pear" "id:912002,phase:3,pass,log,msg:'pear response'"
SecRule RESPONSE_HEADERS:X-Fruit "@streq apple" "id:912003,phase:5,pass,log,msg:'phase five apple'"
SecRule RESPONSE_BODY "@contains apple-body" "id:912004,phase:4,pass,log,msg:'apple response body'"
'''
        stages = [
            {"input":{"method":"GET","uri":"/one","response_status":"200 OK","response_protocol":"HTTP/1.0","response_headers":[["X-Fruit","apple"],["X-Fruit","other"]],"response_body":"apple-body"},"output":{"log":{"expect_id":912001,"no_expect_id":912002}}},
            {"input":{"method":"GET","uri":"/two","response_status":"200 OK","response_protocol":"HTTP/1.0","response_headers":[["X-Fruit","pear"],["X-Fruit","other"]]},"output":{"log":{"expect_id":912002,"no_expect_id":912001}}},
        ]
        def exercise(records):
            with tempfile.TemporaryDirectory() as tmp:
                root=Path(tmp); fixture=root/'case.yaml'; profile=root/'rules.conf'
                fixture.write_text(yaml.safe_dump({'tests':[{'test_id':'fruit','stages':records}]}))
                profile.write_text(rules)
                return replay.replay(fixture, profile, self.binary, 'fruit')
        out=exercise(stages)
        self.assertEqual([x['observed_log_ids'] for x in out['stage_observations']], [[912001,912003],[912002]])
        self.assertEqual(out['stage_observations'][0]['observed_log_records'][-1]['phase'], '5')
        self.assertTrue(all(not x['log_assertion_failures'] for x in out['stage_observations']))
        # The named two-stage response KAT reaches actual response lifecycle
        # calls. Each return observation must remain tied to the transaction
        # constructed for that stage, not merely its position in the stream.
        phase_lines = [line for line in out["native_output"].splitlines()
                       if line.startswith("PHASE\t")]
        for index in (1, 2):
            rows = [line.split("\t") for line in phase_lines
                    if line.startswith(f"PHASE\t{index}\t")]
            by_phase = {row[4]: row for row in rows}
            tx_id = next(line.split("\t")[3] for line in out["native_output"].splitlines()
                         if line.startswith(f"TX\t{index}\t"))
            self.assertEqual(by_phase["RESPONSE_HEADERS"][3], tx_id)
            self.assertNotEqual(by_phase["RESPONSE_HEADERS"][5], "unavailable")
            self.assertEqual(by_phase["RESPONSE_BODY"][3], tx_id)
            self.assertEqual(by_phase["RESPONSE_BODY"][5] != "unavailable", index == 1)
        mutated = yaml.safe_load(yaml.safe_dump(stages))
        mutated[0]['input']['response_headers'][0][1]='pear'
        changed=exercise(mutated)
        self.assertEqual(changed['stage_observations'][0]['observed_log_ids'],[912002])
        self.assertTrue(changed['stage_observations'][0]['log_assertion_failures'])

    def test_replay_to_paired_report_producer_mutation_kats(self):
        """Exercise producer bytes through replay parsing, identity join and report gating."""
        import yaml
        from unittest.mock import patch
        import replay
        from paired_report import native_observations, paired_report
        stages = [
            {"input":{"method":"GET","uri":"/apple","headers":{"X-Fruit":"apple"}},
             "output":{"log":{"expect_ids":[74601,74601],"no_expect_id":74602}}},
            {"input":{"method":"GET","uri":"/pear","headers":{"X-Fruit":"pear"}},
             "output":{"log":{"expect_id":74602,"no_expect_id":74601}}},
        ]
        rules = '''SecRuleEngine On
SecRule REQUEST_HEADERS:X-Fruit "@streq apple" "id:74601,phase:1,pass,log"
SecRule REQUEST_HEADERS:X-Fruit "@streq pear" "id:74602,phase:1,pass,log"
'''
        def fixture_inventory(path, digest):
            return {"files":[{"path":path,"sha256":digest,"tests":[{"identity":{"path":path,"sha256":digest,"ordinal":0},"ordinal":0,"stages":[
                {"ordinal":i,"identity":{"path":path,"sha256":digest,"ordinal":0,"stage_ordinal":i},"expectation":{"log":stage["output"]["log"]}} for i,stage in enumerate(stages)]}]}]}
        def run(mutator=lambda out: out, fixture_stages=stages):
            with tempfile.TemporaryDirectory() as tmp:
                root=Path(tmp); fp=root/'fruit.yaml'; rp=root/'rules.conf'
                fp.write_text(yaml.safe_dump({'tests':[{'test_id':'fruit','stages':fixture_stages}]})); rp.write_text(rules)
                real_run=replay.subprocess.run
                def altered(*args, **kwargs):
                    result=real_run(*args, **kwargs); result.stdout=mutator(result.stdout); return result
                with patch.object(replay.subprocess,'run',side_effect=altered):
                    observation=replay.replay(fp,rp,self.binary,'fruit')
                native=native_observations(observation)
                report=paired_report(fixture_inventory(observation['fixture'],observation['fixture_sha256']),native,[])
                return observation, report
        good, report=run()
        rows=report['rows']
        # TX/BIND/ENGINE_STATE is a real positive producer association, but the
        # runner has no producer-authenticated profile-load receipt. Keep the
        # report held rather than treating the test's rules-file setup as proof.
        self.assertEqual(good['native_transaction_association']['status'], 'observed')
        self.assertEqual([x['native'][0]['observation_status'] for x in rows],
                         ['load_evidence_unavailable', 'load_evidence_unavailable'])
        self.assertTrue(all(x['native'][0]['actual_ordered_ids'] is None for x in rows))
        self.assertEqual(good['stage_observations'][0]['logging_outcome'],1)
        self.assertEqual(good['stage_observations'][0]['observed_log_ids'],[74601])
        self.assertEqual(rows[0]['native'][0]['assertions'], [])
        self.assertEqual(rows[0]['native'][0]['raw']['callback_observation'],'registered')
        # Mutate actual native producer bytes, then traverse every adapter/join.
        def assert_unready(mutator, expected):
            produced, paired = run(mutator)
            records=[row['native'][0] for row in paired['rows']]
            self.assertEqual([r['observation_status'] for r in records], expected)
            self.assertTrue(all(not records[i]['assertions'] for i, status in enumerate(expected)
                                if status != 'complete'))
            self.assertEqual(records[0]['raw']['raw_output'], produced['native_output'])
            return produced, records
        _, missing=assert_unready(lambda b:b.replace(b'stage\t1\tresult=0\n',b''),
                                   ['load_evidence_unavailable','load_evidence_unavailable'])
        _, truncated=assert_unready(lambda b:b[:-1],
                                      ['load_evidence_unavailable','load_evidence_unavailable'])
        _, duplicate=assert_unready(lambda b:b+b'logging\t1\t7\tstored_channel=observed\n',
                                      ['logging_marker_duplicate','load_evidence_unavailable'])
        self.assertEqual(duplicate[0]['raw']['logging_outcome'],1)
        _, malformed=assert_unready(lambda b:b.replace(b'logging\t1\t1\t',b'logging\t1\tbad\t'),
                                      ['logging_marker_invalid','load_evidence_unavailable'])
        self.assertEqual(malformed[0]['raw']['logging_outcome'],None)
        _, unavailable=assert_unready(lambda b:b.replace(b'stored_channel=observed',b'stored_channel=unavailable',1),
                                        ['load_evidence_unavailable','load_evidence_unavailable'])
        # Equal predicates do not imply equal observations: replay fruit values
        # are changed at the framed producer input, not by fabricating adapter rows.
        changed_stages=yaml.safe_load(yaml.safe_dump(stages))
        changed_stages[0]['input']['headers']['X-Fruit']='pear'
        changed, changed_report=run(fixture_stages=changed_stages)
        self.assertEqual(changed['stage_observations'][0]['observed_log_ids'],[74602])
        self.assertEqual(changed_report['rows'][0]['native'][0]['observation_status'],
                         'load_evidence_unavailable')

        # Exercise the actual Rust --stage producer through identity joining.
        import hashlib
        from engine_stage import encode, assess_stage_output
        from adapter import parse_fixture
        from paired_report import rust_observations
        rust_runner = Path(__file__).resolve().parents[2] / 'target/debug/modsec-unit-replay'
        if not rust_runner.is_file():
            self.skipTest('build verification/unit-replay before running paired producer KAT')
        fruit_bytes = (b'tests:\n- test_id: fruit\n  stages:\n'
                       b'  - input: {method: GET, uri: /apple, headers: [[X-Fruit, apple]]}\n'
                       b'    output: {log: {expect_ids: [912101, 912101]}}\n'
                       b'  - input: {method: GET, uri: /pear, headers: [[X-Fruit, pear]]}\n'
                       b'    output: {log: {no_expect_id: 912101}}\n')
        case = parse_fixture(fruit_bytes, 'fruit.yaml')[0]
        with tempfile.TemporaryDirectory() as tmp:
            fruit_path = Path(tmp) / 'fruit.yaml'
            fruit_path.write_bytes(fruit_bytes)
            wire, _ = encode(rules.encode(), fruit_path, 'fruit')
            rust_result = subprocess.run([str(rust_runner), '--stage'], input=wire,
                                         capture_output=True, check=False)
        self.assertEqual(rust_result.returncode, 0, rust_result.stderr.decode())
        assessment = assess_stage_output(case, rust_result.stdout)
        digest = hashlib.sha256(fruit_bytes).hexdigest()
        rust_records = [{'logging_completed': i in assessment['stored_log_ids'],
                         'stage_boundary': assessment['complete'],
                         'stored_channel_observed': i in assessment['stored_log_ids'],
                         'actual_ordered_ids': assessment['stored_log_ids'].get(i)}
                        for i in range(len(case.stages))]
        rust_rows = rust_observations({'path':'fruit.yaml','sha256':digest,'ordinal':0},
                                      {'stage_records':rust_records,
                                       'raw_output':rust_result.stdout.decode()})
        rust_report = paired_report(fixture_inventory('fruit.yaml', digest), [], rust_rows)
        self.assertEqual([row['rust'][0]['observation_status'] for row in rust_report['rows']],
                         ['load_evidence_unavailable','load_evidence_unavailable'])
        self.assertTrue(all(row['rust'][0]['assertions'] == [] for row in rust_report['rows']))
        self.assertEqual(rust_report['rows'][0]['rust'][0]['raw']['raw_output'],
                         rust_result.stdout.decode())

    def test_connection_and_version_fields_reach_public_apis(self):
        rules='''SecRuleEngine On
SecRule SERVER_ADDR "@streq 192.0.2.7" "id:910020,phase:1,pass,log,msg:'addr'"
SecRule SERVER_PORT "@streq 8081" "id:910021,phase:1,pass,log,msg:'port'"
'''
        def item(value): return struct.pack(">I",len(value))+value
        frame=b"MRQ4"+item(b"GET")+item(b"/")+item(b"HTTP/1.1")+item(b"192.0.2.7")+item(b"8081")+struct.pack(">I",0)+item(b"")
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"mapping.conf"; path.write_text(rules)
            result=subprocess.run([str(self.binary),str(path)],input=frame,capture_output=True)
        self.assertEqual(result.returncode,0,result.stderr.decode())
        for rule_id in (910020,910021): self.assertIn(f"rule\t{rule_id}".encode(),result.stdout)

    def test_protocol_token_maps_to_numeric_public_version(self):
        rules='''SecRuleEngine On
SecRule REQUEST_PROTOCOL "@streq HTTP/HTTP/1.1" "id:910030,phase:1,pass,log,msg:'protocol observation'"
SecRule REQUEST_PROTOCOL "@streq HTTP/1.1" "id:910031,phase:1,pass,log,msg:'numeric observation'"
'''
        for token in (b"HTTP/1.1", b"1.1"):
            frame=b"MRQ4"+b"".join(struct.pack(">I",len(x))+x for x in (b"GET",b"/",token,b"127.0.0.1",b"80"))+struct.pack(">I",0)+struct.pack(">I",0)
            with tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp)/"protocol.conf"; path.write_text(rules)
                result=subprocess.run([str(self.binary),str(path)],input=frame,capture_output=True)
            self.assertEqual(result.returncode,0,result.stderr.decode())
            self.assertIn(b"rule\t910031",result.stdout)
            self.assertNotIn(b"rule\t910030",result.stdout)

    def test_nonstandard_protocol_tokens_follow_process_uri_public_api(self):
        import base64
        import sys
        sys.path.insert(0, str(ROOT))
        from engine_stage import encode
        rules='''SecRuleEngine On
SecRule REQUEST_PROTOCOL "@contains HTTP/" "id:910032,phase:1,pass,log,msg:'protocol present'"
'''
        for token in (b"HTTP\\1.0", b"JUNK/1.0"):
            raw=b"GET / "+token+b"\r\n\r\n"
            fixture=b"tests:\n- test_id: odd-version\n  stages:\n  - input:\n      encoded_request: "+base64.b64encode(raw)+b"\n"
            with tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp)/"protocol.conf"; path.write_text(rules)
                fixture_path=Path(tmp)/"protocol.yaml"; fixture_path.write_bytes(fixture)
                wire, unsupported=encode(rules.encode(),fixture_path,"odd-version")
                self.assertEqual(unsupported,[])
                fields=[line.split("\t") for line in wire.decode().splitlines()]
                stage=next(row for row in fields if row[0]=="STAGE")
                headers=[(bytes.fromhex(row[2]),bytes.fromhex(row[3])) for row in fields if row[0]=="HEADER"]
                body=bytes.fromhex(next((row[2] for row in fields if row[0]=="BODY"),""))
                def item(value): return struct.pack(">I",len(value))+value
                frame=b"MRQ1"+item(bytes.fromhex(stage[2]))+item(bytes.fromhex(stage[3]))+item(bytes.fromhex(stage[4]))+struct.pack(">I",len(headers))+b"".join(item(k)+item(v) for k,v in headers)+item(body)
                result=subprocess.run([str(self.binary),str(path)],input=frame,capture_output=True)
            self.assertEqual(result.returncode,0,result.stderr.decode())
            self.assertIn(b"rule\t910032",result.stdout)

    def test_malformed_protocol_frame_is_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"protocol.conf"; path.write_text("SecRuleEngine On\n")
            result=subprocess.run([str(self.binary),str(path)],input=b"MRQ4\x00",capture_output=True)
        self.assertNotEqual(result.returncode,0)

    def test_malformed_mrq3_connection_and_trailing_frame_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"empty.conf"; path.write_text("SecRuleEngine On\n")
            for frame in (b"MRQ4", b"MRQ4"+self.frame()[4:]+struct.pack(">I",1)+b"x"):
                result=subprocess.run([str(self.binary),str(path)],input=frame,capture_output=True)
                self.assertNotEqual(result.returncode,0)


if __name__ == "__main__":
    unittest.main()
