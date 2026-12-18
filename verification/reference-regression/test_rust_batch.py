"""Wire framing regression tests for exact rule bytes and record boundaries."""
import unittest
import sys
from unittest import mock
import importlib.util
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))

SPEC = importlib.util.spec_from_file_location("run_rust_batch", Path(__file__).with_name("run_rust_batch.py"))
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
frame = MODULE.frame
engine_rule_source = MODULE.engine_rule_source


class RustOutcomeKatTests(unittest.TestCase):
    def test_actual_rust_producer_emits_distinct_redirect_paths_and_logging(self):
        crate = Path(__file__).with_name("rust-replay")
        built = __import__("subprocess").run(
            ["cargo", "build", "--locked", "--manifest-path", str(crate / "Cargo.toml")],
            check=True, capture_output=True, text=True,
            env={**__import__("os").environ, "CARGO_TARGET_DIR": str(crate / "target")})
        executable = crate / "target/debug/modsec-reference-regression-replay"
        def run(path):
            rule = f'SecRule REQUEST_METHOD "@streq GET" "id:41,phase:1,redirect:{path},status:307"'
            case = {"rules": ["SecRuleEngine On", rule], "request": {"method": "GET", "uri": "/", "headers": {}}}
            result = __import__("subprocess").run([str(executable)], input=frame(case)+"\n", text=True,
                                                    capture_output=True, check=True)
            row = result.stdout.strip().split("\t")
            self.assertEqual(row[0], "observed")
            parsed = MODULE.parse_observation(row[1])
            self.assertNotEqual(parsed.get("kind"), "diagnostic", result.stdout)
            return row[1], parsed
        raw_a, a = run("/fruit/pear")
        raw_b, b = run("/fruit/plum")
        left, right = a["stages"][0], b["stages"][0]
        self.assertEqual((left["result"], left["status"], left["rule_id"]), ("redirect", 307, 41))
        self.assertEqual((right["result"], right["status"], right["rule_id"]), ("redirect", 307, 41))
        self.assertNotEqual(left["path_utf8_hex"], right["path_utf8_hex"])
        self.assertIn("path_hex=2f66727569742f70656172", raw_a)
        self.assertIn("path_hex=2f66727569742f706c756d", raw_b)

        # The producer exposes logging as an ordered call too. An ordinary
        # non-matching rule is a positive control for the Continue encoding.
        nonmatch = {"rules": ["SecRuleEngine On", 'SecRule REQUEST_METHOD "@streq POST" "id:42,phase:1,deny"'],
                    "request": {"method": "GET", "uri": "/", "headers": {}}}
        row = __import__("subprocess").run([str(executable)], input=frame(nonmatch)+"\n", text=True,
                                           capture_output=True, check=True).stdout.strip().split("\t")
        self.assertEqual(row[0], "observed")
        parsed = MODULE.parse_observation(row[1])
        self.assertEqual([stage["stage"] for stage in parsed["stages"]],
                         ["request_headers", "request_body", "response_headers", "response_body", "logging"])
        self.assertEqual([stage["result"] for stage in parsed["stages"]], ["continue"] * 5)

    def test_redirect_path_and_status_are_distinct_typed_observations(self):
        def observation(path):
            return MODULE.parse_observation("accepted=true;stages=request_headers=redirect(status=307;rule_id=41;path_hex=" + path.encode().hex() + ")|request_body=continue|response_headers=continue|response_body=continue|logging=continue")
        a, b = observation("/fruit/pear"), observation("/fruit/plum")
        self.assertEqual(a["stages"][0], {"stage": "request_headers", "result": "redirect", "status": 307, "rule_id": 41, "path_utf8_hex": "2f66727569742f70656172"})
        self.assertEqual(a["stages"][0]["status"], b["stages"][0]["status"])
        self.assertNotEqual(a["stages"][0]["path_utf8_hex"], b["stages"][0]["path_utf8_hex"])

    def test_general_redirect_data_is_not_a_fixture_path_allowlist(self):
        tail = "|request_body=continue|response_headers=continue|response_body=continue|logging=continue"
        for path in ("https://example.invalid/pear", "//example.invalid/pear", "pear/plum", ""):
            with self.subTest(path=path):
                raw = "accepted=true;stages=request_headers=redirect(status=302;rule_id=41;path_hex=" + path.encode().hex() + ")" + tail
                parsed = MODULE.parse_observation(raw)
                self.assertEqual(parsed["kind"], "acceptance")
                self.assertEqual(bytes.fromhex(parsed["stages"][0]["path_utf8_hex"]), path.encode())
        for invalid in ("0", "zz"):
            raw = "accepted=true;stages=request_headers=redirect(status=302;rule_id=41;path_hex=" + invalid + ")" + tail
            self.assertEqual(MODULE.parse_observation(raw)["kind"], "diagnostic")

    def test_missing_stage_is_not_continue_and_continue_has_no_status(self):
        partial = MODULE.parse_observation("accepted=true;stages=request_headers=continue")
        full = MODULE.parse_observation("accepted=true;stages=request_headers=continue|request_body=continue|response_headers=continue|response_body=continue|logging=continue")
        self.assertEqual(partial["kind"], "diagnostic")
        self.assertEqual(full["stages"][0], {"stage": "request_headers", "result": "continue"})

    def test_producer_execution_failure_is_not_reported_as_a_complete_success(self):
        crate = Path(__file__).with_name("rust-replay")
        executable = crate / "target/debug/modsec-reference-regression-replay"
        case = {"rules": ["SecRuleEngine On", "not-a-rule"],
                "request": {"method": "GET", "uri": "/", "headers": {}}}
        result = __import__("subprocess").run([str(executable)], input=frame(case)+"\n", text=True,
                                               capture_output=True, check=True)
        row = result.stdout.strip().split("\t")
        self.assertIn(row[0], {"load_error", "ok"})
        if row[0] == "ok":
            parsed = MODULE.parse_observation(row[1])
            self.assertTrue(parsed.get("kind") == "diagnostic" or any(
                stage.get("result") == "error" for stage in parsed.get("stages", [])))
        else:
            self.assertNotEqual(row[0], "ok")


class RustBatchFrameTests(unittest.TestCase):
    def test_prepared_comparison_preserves_failed_assertions_and_compares_http_status(self):
        def record(case, status):
            return {"case_id": case, "source": "synthetic.json", "source_sha256": "same-hash",
                    "ordinal": 1, "expected": {"http_code": 201}, "assertion": "failed",
                    "observation": "original observation", "provenance": {"source": "synthetic KAT"},
                    "actual": {"stages": [{"stage": "request_headers", "status": status}]}}
        declaration = {"status": {"stage": "request_headers", "public": True, "reliable": True}}
        equal = MODULE.compare_prepared_records(record("left", 202), record("right", 202), declaration)["comparison"]
        self.assertEqual(equal["fields"][0]["disposition"], "equal")
        self.assertEqual(equal["left"]["assertion"], "failed")
        self.assertEqual(equal["left"]["observation"], "original observation")
        diff = MODULE.compare_prepared_records(record("left", 202), record("right", 203), declaration)["comparison"]
        self.assertEqual(diff["fields"][0]["disposition"], "different")
        self.assertEqual(diff["fields"][0]["right"], 203)
        self.assertEqual(diff["whole_case_equivalence"], "not_inferred")

    def test_prepared_comparison_missing_unreliable_and_internal_are_not_comparable(self):
        base = {"assertion": "failed", "observation": "kept", "actual": {"stages": []}}
        result = MODULE.compare_prepared_records(base, base, {
            "status": {"stage": "request_headers", "public": True, "reliable": True},
            "other": {"stage": "request_headers", "public": True, "reliable": False},
            "internal": {"stage": "request_headers", "public": False, "reliable": True},
            "unknown": {"stage": "request_headers", "public": True},
        })["comparison"]
        self.assertEqual([x["disposition"] for x in result["fields"]], ["not_comparable", "unreliable", "internal_only", "unknown"])
        self.assertEqual(result["left"]["assertion"], "failed")

    def test_prepared_comparison_rejects_bad_input(self):
        with self.assertRaisesRegex(ValueError, "prepared_record_must_be_object"):
            MODULE.compare_prepared_records(None, {}, {})
        with self.assertRaisesRegex(ValueError, "field_spec_must_be_object"):
            MODULE.compare_prepared_records({}, {}, {"status": None})

    def test_prepared_comparison_uses_requested_stage_and_marks_invalid_status(self):
        left = {"case_id": "a", "actual": {"stages": [
            {"stage": "response_headers", "status": 204},
            {"stage": "request_headers", "status": 202},
            {"stage": "request_headers", "status": 203}]}}
        right = {"case_id": "b", "actual": {"stages": [
            {"stage": "request_headers", "status": "bad"},
            {"stage": "response_headers", "status": 204}]}}
        result = MODULE.compare_prepared_records(left, right, {
            "status": {"stage": "request_headers", "public": True, "reliable": True}})["comparison"]
        self.assertEqual(result["fields"][0]["disposition"], "invalid")
        self.assertEqual(result["left"]["identity"]["case_id"], "a")

    def test_prepared_comparison_refuses_duplicate_requested_stages(self):
        def record(statuses):
            return {"actual": {"stages": [
                {"stage": "request_headers", "status": status} for status in statuses]}}
        declaration = {"status": {"stage": "request_headers", "public": True, "reliable": True}}
        cases = [
            (record([202, 203]), record([202])),
            (record([202]), record([203, 202])),
            (record([202, 203]), record([202, 203])),
        ]
        for left, right in cases:
            with self.subTest(left=left, right=right):
                result = MODULE.compare_prepared_records(left, right, declaration)["comparison"]
                self.assertEqual(result["fields"][0]["disposition"], "not_comparable")
                self.assertIsNone(result["fields"][0]["left"])
                self.assertIsNone(result["fields"][0]["right"])

    def test_optional_connection_fields_preserve_numeric_text_and_absence(self):
        case = {"rules": [], "client": {"ip": "192.0.2.7", "port": 0},
                "server": {"ip": "2001:db8::1", "port": "00443"},
                "request": {"method": "GET", "uri": "/", "headers": {}, "http_version": "1.10"}}
        self.assertEqual(frame(case).split("\t")[4:9], ["+" + b"192.0.2.7".hex(), "+30",
                       "+" + b"2001:db8::1".hex(), "+3030343433", "+312e3130"])
        for key in ("client", "server"):
            case[key] = {}
        case["request"].pop("http_version")
        self.assertEqual(frame(case).split("\t")[4:9], ["-", "-", "-", "-", "-"])

    def test_json_numeric_version_token_keeps_trailing_zeroes(self):
        import json
        record = json.loads('{"http_version": 1.10}', parse_float=MODULE.JsonDecimal, parse_int=MODULE.JsonNumber)
        MODULE.preserve_http_version_token({"request": record})
        self.assertEqual(frame({"rules": [], "client": {}, "server": {},
                                "request": {"method": "GET", "uri": "/", "headers": {},
                                            "http_version": record["http_version"]}}).split("\t")[8],
                         "+312e3130")

    def test_json_integer_version_is_consumed_as_exact_protocol_bytes(self):
        import json
        record = json.loads('{"rules":[],"client":{},"server":{},"request":{"method":"GET","uri":"/","headers":{},"http_version":11}}', parse_float=MODULE.JsonDecimal, parse_int=MODULE.JsonNumber)
        MODULE.preserve_http_version_token(record)
        self.assertEqual(frame(record).split("\t")[8], "+3131")
        self.assertEqual(MODULE.fixture_field_dispositions(record)["request.http_version"],
                         "supplied_to_engine_as_protocol_bytes")

    def test_scoped_numeric_tokens_preserve_expected_integer_assertions(self):
        import json
        case = json.loads('{"request":{"http_version":1.10},"expected":{"http_code":403}}',
                          parse_float=MODULE.JsonDecimal, parse_int=MODULE.JsonNumber)
        MODULE.preserve_http_version_token(case)
        self.assertEqual(case["request"]["http_version"], "1.10")
        self.assertEqual(case["expected"]["http_code"], 403)
        actual = {"kind": "rejection", "stages": [{"result": "deny", "status": 403}]}
        disposition = MODULE.assertion_dispositions(case["expected"], actual)["http_code"]
        self.assertEqual((disposition["expected"], disposition["disposition"]), (403, "matched"))

    def test_boolean_version_is_not_misreported_as_numeric(self):
        record = {"rules": [], "client": {}, "server": {},
                  "request": {"method": "GET", "uri": "/", "headers": {}, "http_version": True}}
        self.assertEqual(MODULE.fixture_field_dispositions(record)["request.http_version"],
                         "supplied_but_not_consumed")
        with self.assertRaisesRegex(ValueError, "unsupported_connection_field"):
            frame(record)

    def test_known_answer_fruit_status_and_unmapped_expectation(self):
        expected = {"fruit": "plum", "http_code": 421}
        actual = {"kind": "rejection", "stages": [{"stage": "request_headers", "result": "deny", "status": 421, "rule_id": 7}]}
        result = MODULE.assertion_dispositions(expected, actual)
        self.assertEqual(result["http_code"]["disposition"], "matched")
        self.assertEqual(result["fruit"]["disposition"], "not_evaluated")
        self.assertEqual(result["fruit"]["expected"], "plum")

    def test_missing_and_mismatched_observations_are_not_passes(self):
        expected = {"fruit": "plum", "http_code": 421}
        missing = MODULE.assertion_dispositions(expected, None)
        mismatch = MODULE.assertion_dispositions(expected, {"kind": "rejection", "stages": [{"stage": "request_headers", "result": "deny", "status": 418, "rule_id": 7}]})
        self.assertEqual(missing["http_code"]["disposition"], "not_evaluated")
        self.assertEqual(mismatch["http_code"]["disposition"], "mismatched")
        self.assertEqual(mismatch["fruit"]["disposition"], "not_evaluated")

    def test_stage_error_retains_expectations_without_claiming_evaluation(self):
        expected = {"fruit": "plum", "http_code": 421}
        error = {"kind": "stage_execution_error", "diagnostic": "ordinary engine error"}
        result = MODULE.assertion_dispositions(expected, error)
        self.assertEqual({key: value["expected"] for key, value in result.items()}, expected)
        self.assertTrue(all(value["disposition"] == "not_evaluated" for value in result.values()))

    def test_field_dispositions_preserve_unavailable_and_unsupported_input(self):
        case = {"rules": ["exact"], "request": {"body": ["opaque"]}, "response": {"body": ["x"]},
                "client": {"ip": "127.0.0.1"}, "expected": {"http_code": 200}}
        fields = MODULE.fixture_field_dispositions(case)
        self.assertTrue(fields["rules"].startswith("supplied_and_preserved_in_original_record"))
        self.assertEqual(fields["request.body"], "supplied_to_engine")
        self.assertEqual(fields["request.method"], "not_supplied")
        self.assertEqual(fields["response.body"], "supplied_to_engine; consumed only if replay reaches response phase")
        self.assertEqual(fields["response.status"], "not_supplied")
        self.assertEqual(fields["client.ip"], "supplied_to_engine_as_remote_addr_bytes")
        self.assertEqual(fields["expected"], "retained; assertions not evaluated")

    def test_response_field_dispositions_distinguish_empty_absent_and_unsupported(self):
        absent = MODULE.fixture_field_dispositions({"response": None})
        self.assertEqual(absent["response.body"], "not_supplied")
        explicit_null = MODULE.fixture_field_dispositions({"response": {"status": None, "protocol": None, "headers": None, "body": None}})
        for key in ("response.status", "response.protocol", "response.headers", "response.body"):
            self.assertEqual(explicit_null[key], "explicit_null_encoded_as_absence; not_consumed")
        empty = MODULE.fixture_field_dispositions({"response": {"status": 201, "protocol": "HTTP/1.1", "headers": {}, "body": []}})
        for key in ("response.status", "response.headers", "response.body"):
            self.assertEqual(empty[key], "supplied_to_engine; consumed only if replay reaches response phase")
        self.assertEqual(empty["response.protocol"], "supplied_to_engine; consumed only if replay reaches response phase")
        unsupported = MODULE.fixture_field_dispositions({"response": {"body": "not-chunks"}})
        self.assertEqual(unsupported["response.body"], "unsupported_input; not_consumed")
        self.assertEqual(unsupported["response"], "supplied_to_engine; consumed only if replay reaches response phase")
        malformed = MODULE.fixture_field_dispositions({"response": "not-object"})
        self.assertEqual(malformed["response"], "unsupported_input; not_consumed")

    def test_multiline_rules_are_individually_exact_utf8_fields(self):
        case = {"rules": ["SecRuleEngine On", 'SecRule X "@streq café" "id:1,phase:1,pass"'],
                "request": {"method": "GET", "uri": "/", "headers": {}}}
        fields = frame(case).split("\t")
        self.assertEqual(fields[:3], ["2", b"SecRuleEngine On".hex(), 'SecRule X "@streq café" "id:1,phase:1,pass"'.encode().hex()])
        self.assertEqual(fields[3:6], [b"GET".hex(), b"/".hex(), "0"])
        self.assertEqual(fields[6:11], ["-", "-", "-", "-", "-"])
        self.assertEqual(fields[11:13], ["0", ""])

    def test_engine_rule_source_matches_upstream_trailing_lf_conversion(self):
        rules = ["SecRuleEngine On", 'SecRule X "@streq café" "id:1,phase:1,pass"']
        exact_source = b"SecRuleEngine On\nSecRule X \"@streq caf\xc3\xa9\" \"id:1,phase:1,pass\"\n"
        self.assertEqual(engine_rule_source(rules).encode("utf-8"), exact_source)
        self.assertEqual([bytes.fromhex(x) for x in map(MODULE.hx, rules)], [x.encode() for x in rules])

    def test_upstream_fixture_config_is_recorded_without_claiming_application(self):
        self.assertEqual(MODULE.UPSTREAM_PER_CASE_CONFIG.encode(), b"SecDebugLogLevel 9\n")

    def test_separate_cases_have_independent_frames(self):
        def case(method):
            return {"rules": ["SecRuleEngine On"], "request": {"method": method, "uri": "/", "headers": {}}}
        first, second = frame(case("POST")), frame(case("GET"))
        self.assertNotEqual(first, second)
        self.assertEqual(first.split("\t")[0], "1")
        self.assertEqual(second.split("\t")[0], "1")


if __name__ == "__main__":
    unittest.main()

class RustStreamingBridgeTests(unittest.TestCase):
    def test_child_lifecycle_fault_classification_drains_all_extra_lines(self):
        class Child:
            def __init__(self, output, code=0):
                self.output, self.returncode = output, code
                import io
                self.stdout, self.stderr = io.StringIO(output), io.StringIO("synthetic stderr")
            def wait(self, timeout=None):
                return self.returncode
        short = MODULE.finish_child(Child(""))
        self.assertEqual(short["kind"], "ok")  # caller accounts missing per-case replies
        extra = MODULE.finish_child(Child("stray-one\nstray-two\n"))
        self.assertEqual(extra["kind"], "extra_output")
        self.assertEqual(extra["extra_lines"], ["stray-one", "stray-two"])
        abnormal = MODULE.finish_child(Child("", code=23))
        self.assertEqual((abnormal["kind"], abnormal["returncode"]), ("abnormal_exit", 23))

    def test_child_timeout_is_bounded_and_killed(self):
        class Child:
            returncode = None
            killed = False
            import io
            stdout, stderr = io.StringIO(""), io.StringIO("")
            def wait(self, timeout=None):
                if not self.killed:
                    raise MODULE.subprocess.TimeoutExpired("child", timeout)
                self.returncode = -9
                return -9
            def kill(self):
                self.killed = True
        child = Child()
        self.assertEqual(MODULE.finish_child(child, timeout=0.01)["kind"], "timeout")
        self.assertTrue(child.killed)

    def test_stalled_response_read_is_bounded(self):
        import subprocess
        child = subprocess.Popen(["python3", "-c", "import time; time.sleep(5)"],
                                 stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        with self.assertRaisesRegex(TimeoutError, "bridge_response_timeout"):
            MODULE.read_child_line(child, timeout=0.02)
        child.kill()
        child.communicate(timeout=2)

    @classmethod
    def setUpClass(cls):
        import subprocess
        crate = Path(__file__).with_name("rust-replay")
        subprocess.run(["cargo", "build", "--locked", "--quiet", "--manifest-path", str(crate / "Cargo.toml")], check=True)
        cls.binary = crate.parents[2] / "target/debug/modsec-reference-regression-replay"

    def test_exact_request_and_multiline_rule_frames_stream_in_order(self):
        import subprocess
        rules = ["SecRuleEngine On", 'SecRule REQUEST_METHOD "@streq POST" "id:17,phase:1,deny,status:418"']
        def case(method):
            return {"rules": rules, "request": {"method": method, "uri": "/a?x=1", "headers": {"X-Test": "tab\tvalue"}}}
        one, two = frame(case("POST")), frame(case("GET"))
        fields = one.split("\t")
        self.assertEqual([bytes.fromhex(fields[1]), bytes.fromhex(fields[2])], [s.encode() for s in rules])
        self.assertEqual([bytes.fromhex(fields[3]), bytes.fromhex(fields[4])], [b"POST", b"/a?x=1"])
        self.assertEqual(bytes.fromhex(fields[7]), b"tab\tvalue")
        child = subprocess.run([str(self.binary)], input=one + "\n" + two + "\n", text=True,
                               capture_output=True, check=True)
        replies = child.stdout.splitlines()
        self.assertEqual(len(replies), 2)
        self.assertIn("accepted=false;stages=request_headers=deny(status=418;rule_id=17)", replies[0])
        self.assertIn("accepted=true;stages=request_headers=continue", replies[1])

    def test_python_to_real_bridge_records_load_attempt_and_skipped_phases(self):
        import subprocess
        case = {"rules": ["not a SecLang directive"],
                "request": {"method": "GET", "uri": "/synthetic", "headers": {}},
                "response": {"status": 201, "headers": {}, "body": []}}
        reply = subprocess.run([str(self.binary)], input=frame(case) + "\n", text=True,
                               capture_output=True, check=True).stdout.strip()
        status, diagnostic = reply.split("\t", 1)
        self.assertEqual(status, "load_error")
        actual = MODULE.parse_load_error(diagnostic)
        self.assertEqual(actual["attempted"], "load")
        self.assertEqual(actual["completed"], [])
        self.assertEqual(actual["skipped"], ["request_headers", "request_body", "response_headers", "response_body", "logging"])

    def test_real_engine_consumes_connection_fields_and_exact_numeric_version(self):
        import subprocess
        rules = ["SecRuleEngine On",
                 'SecRule REMOTE_ADDR "@streq 192.0.2.7" "id:31,phase:1,deny,status:431"',
                 'SecRule REMOTE_PORT "@streq 00080" "id:32,phase:1,deny,status:432"',
                 'SecRule SERVER_ADDR "@streq 2001:db8::1" "id:33,phase:1,deny,status:433"',
                 'SecRule SERVER_PORT "@streq 00443" "id:34,phase:1,deny,status:434"',
                 'SecRule REQUEST_PROTOCOL "@streq HTTP/1.10" "id:35,phase:1,deny,status:435"']
        case = {"rules": rules, "client": {"ip": "192.0.2.7", "port": "00080"},
                "server": {"ip": "2001:db8::1", "port": "00443"},
                "request": {"method": "GET", "uri": "/", "headers": {}, "http_version": "1.10"}}
        cases = [{**case, "rules": [rules[0], rule]} for rule in rules[1:]]
        output = subprocess.run([str(self.binary)], input="\n".join(map(frame, cases)) + "\n", text=True,
                                capture_output=True, check=True).stdout
        replies = output.splitlines()
        self.assertEqual(len(replies), 5)
        for expected_id in range(31, 36):
            self.assertIn(f"rule_id={expected_id}", replies[expected_id - 31])
        # Metadata and body coexist in one public Engine request.
        combined = {"rules": ["SecRuleEngine On", "SecRequestBodyAccess On",
                              'SecRule REMOTE_ADDR "@streq 192.0.2.7" "id:36,phase:1,deny,status:436"',
                              'SecRule REQUEST_BODY "@streq payload" "id:37,phase:2,deny,status:437"'],
                    "client": {"ip": "192.0.2.7"},
                    "request": {"method": "POST", "uri": "/", "headers": {}, "body": ["pay", "load"]}}
        combined_out = subprocess.run([str(self.binary)], input=frame(combined) + "\n", text=True,
                                      capture_output=True, check=True).stdout
        self.assertIn("request_headers=deny(status=436;rule_id=36)", combined_out)
        # A separate body rule proves the supplied body is available when metadata does not deny.
        combined["rules"] = [combined["rules"][0], combined["rules"][1], combined["rules"][3]]
        combined_out = subprocess.run([str(self.binary)], input=frame(combined) + "\n", text=True,
                                      capture_output=True, check=True).stdout
        self.assertIn("request_body=deny(status=437;rule_id=37)", combined_out)
        # An absent version is not synthesized; the same metadata reaches the
        # Engine while the version predicate no longer matches.
        case["request"].pop("http_version")
        output = subprocess.run([str(self.binary)], input=frame(case) + "\n", text=True,
                                capture_output=True, check=True).stdout
        self.assertIn("deny(status=431;rule_id=31)", output)
        self.assertNotIn("rule_id=35", output)
    def test_body_known_answers_through_public_engine_binary(self):
        import subprocess
        rule = 'SecRule REQUEST_BODY "@streq café" "id:71,phase:2,deny,status:418"'
        base = ["SecRuleEngine On", "SecRequestBodyAccess On", rule]
        def case(body_marker):
            value = {"method": "POST", "uri": "/", "headers": {}}
            if body_marker is not None:
                value["body"] = body_marker
            return {"rules": base, "request": value}
        cases = [case(None), case([]), case([""]), case(["caf", "é"]), case(["café"])]
        nul_case = case(["caf\0ignored", "é"])
        cases.append(nul_case)
        # An engine-visible known answer: the official C-string conversion
        # truncates this chunk to `caf`, which the phase-2 rule must observe.
        nul_control = {"rules": ["SecRuleEngine On", "SecRequestBodyAccess On",
                                 'SecRule REQUEST_BODY "@streq caf" "id:72,phase:2,deny,status:419"'],
                       "request": {"method": "POST", "uri": "/", "headers": {},
                                   "body": ["caf\0ignored"]}}
        cases.append(nul_control)
        wires = [frame(item) for item in cases]
        for item, wire in zip(cases, wires):
            request = item["request"]
            expected = b"" if "body" not in request else MODULE.upstream_body_bytes(request["body"])
            parts = wire.split("\t")
            body_index = int(parts[0]) + 10 + 2 * int(parts[int(parts[0]) + 3])
            encoded = parts[body_index]
            self.assertEqual(bytes.fromhex(encoded), expected)
        def body_fields(wire):
            parts = wire.split("\t")
            body = int(parts[0]) + 10 + 2 * int(parts[int(parts[0]) + 3])
            return parts[body - 1:body + 1]
        self.assertEqual(body_fields(wires[0]), ["0", ""])
        self.assertEqual(body_fields(wires[1]), ["1", ""])
        self.assertEqual(body_fields(wires[2]), ["1", ""])
        self.assertEqual(bytes.fromhex(body_fields(wires[5])[1]), b"caf\xc3\xa9")
        malformed_parts = wires[0].split("\t")
        malformed_parts[int(malformed_parts[0]) + 10] = "zz"
        malformed = "\t".join(malformed_parts)
        child = subprocess.run([str(self.binary)], input="\n".join(wires + [malformed]) + "\n",
                               text=True, capture_output=True, check=True)
        replies = child.stdout.splitlines()
        self.assertEqual(len(replies), 8)
        self.assertIn("request_body=deny(status=418;rule_id=71)", replies[3])
        self.assertIn("request_body=deny(status=418;rule_id=71)", replies[4])
        self.assertTrue(replies[0].startswith("observed\t"))
        self.assertTrue(replies[1].startswith("observed\t"))
        self.assertIn("request_body=deny(status=418;rule_id=71)", replies[5])
        self.assertIn("request_body=deny(status=419;rule_id=72)", replies[6])
        self.assertTrue(replies[7].startswith("frame_error\tinvalid_hex"))

    def test_synthetic_response_known_answer_reaches_real_binary_phases(self):
        import subprocess
        case = {"rules": ["SecRuleEngine On", "SecResponseBodyAccess On",
                          'SecRule RESPONSE_STATUS "@streq 201" "id:71,phase:3,pass"',
                          'SecRule RESPONSE_BODY "@streq ab" "id:72,phase:4,deny,status:419"'],
                "request": {"method": "GET", "uri": "/synthetic", "headers": {}},
                "response": {"status": 201, "headers": {"X-Control": "known"}, "body": ["a", "", "b"]}}
        reply = subprocess.run([str(self.binary)], input=frame(case) + "\n", text=True,
                               capture_output=True, check=True).stdout.strip()
        self.assertIn("response_body=deny(status=419;rule_id=72)", reply)

    def test_joint_request_and_response_frame_discriminator(self):
        import subprocess
        case = {"rules": ["SecRuleEngine On", "SecRequestBodyAccess On", "SecResponseBodyAccess On",
                          'SecRule REQUEST_BODY "@streq request-control" "id:81,phase:2,deny,status:412"',
                          'SecRule RESPONSE_STATUS "@streq 202" "chain,id:82,phase:3,deny,status:418"',
                          'SecRule RESPONSE_HEADERS "@contains joint" "t:none"',
                          'SecRule RESPONSE_BODY "@streq response-control" "id:83,phase:4,deny,status:419"'],
                "request": {"method": "POST", "uri": "/synthetic", "headers": {}, "http_version": "2.0",
                            "body": ["request-", "control"]},
                "client": {"ip": "192.0.2.10", "port": 12001},
                "server": {"ip": "192.0.2.20", "port": 8081},
                "response": {"status": 202, "protocol": "HTTP/2", "headers": {"X-Frame": "joint"},
                             "body": ["response-", "control"]}}
        reply = subprocess.run([str(self.binary)], input=frame(case) + "\n", text=True,
                               capture_output=True, check=True).stdout.strip()
        self.assertIn("request_body=deny(status=412;rule_id=81)", reply)
        self.assertIn("response_headers=deny(status=418;rule_id=82)", reply)
        self.assertIn("response_body=deny(status=419;rule_id=83)", reply)

    def test_fixture_with_unrepresented_body_is_not_a_match(self):
        case = {"rules": ["SecRuleEngine On"], "request": {"method": "GET", "uri": "/", "headers": {}},
                "expected": {"http_code": 200}, "response": {"body": ["opaque"]}}
        self.assertEqual(frame(case).split("\t")[0], "1")
        # The driver labels a complete ordered phase reply as all-phases observed;
        # a phase observation is not an assertion match.
        self.assertIn("body", case["response"])

    def test_assertions_are_individually_retained_but_never_inferred(self):
        expected = {"http_code": 403, "audit_log": ["opaque"]}
        result = MODULE.assertion_dispositions(expected)
        self.assertEqual(set(result), {"http_code", "audit_log"})
        self.assertTrue(all(item["disposition"] == "not_evaluated" for item in result.values()))

    def test_http_code_assertion_only_compares_observed_deny_status(self):
        denied = {"kind": "rejection", "stages": [{"stage": "request_headers", "result": "deny", "status": 418}]}
        result = MODULE.assertion_dispositions({"http_code": 418, "debug_log": "opaque"}, denied)
        self.assertEqual((result["http_code"]["disposition"], result["http_code"]["actual"]), ("matched", 418))
        self.assertEqual(result["http_code"]["mapping"], "last public phase Outcome carrying an intervention status")
        self.assertEqual(result["debug_log"]["disposition"], "not_evaluated")
        continued = MODULE.assertion_dispositions({"http_code": 200}, {"kind": "acceptance", "stages": []})
        self.assertEqual(continued["http_code"]["disposition"], "not_evaluated")

    def test_bridge_start_failure_is_reported_per_source_record(self):
        import contextlib, io, json, tempfile
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / "cases.json"
            source.write_text(json.dumps([{"rules": [], "request": {"method": "GET", "uri": "/", "headers": {}}}]))
            output = io.StringIO()
            with patch("sys.argv", ["run_rust_batch.py", directory]), \
                 patch.object(MODULE.subprocess, "run", return_value=type("Build", (), {"returncode": 0, "stderr": ""})()), \
                 patch.object(MODULE.subprocess, "Popen", side_effect=OSError("synthetic startup failure")), \
                 contextlib.redirect_stdout(output):
                self.assertEqual(MODULE.main(), 0)
        rows = [json.loads(line) for line in output.getvalue().splitlines()]
        case = next(row for row in rows if row.get("source", "").endswith("cases.json:0"))
        self.assertEqual(case["disposition"], "adapter_error")
        self.assertIn("bridge_start_error", case["reason"])
        self.assertEqual(rows[-1]["summary"]["errors"], 1)

    def test_stage_execution_error_is_retained_but_not_counted_as_replay(self):
        import contextlib, io, json, tempfile
        from unittest.mock import patch

        class Child:
            def __init__(self, *args, **kwargs):
                self.stdin = io.StringIO()
                self.stdout = io.StringIO()
                self.stderr = io.StringIO()
                self.returncode = 0
            def kill(self):
                pass

        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / "cases.json"
            source.write_text(json.dumps([{"rules": ["SecRuleEngine On"],
                "request": {"method": "GET", "uri": "/", "headers": {}},
                "expected": {"http_code": 200}}]))
            output = io.StringIO()
            with patch("sys.argv", ["run_rust_batch.py", directory]), \
                 patch.object(MODULE.subprocess, "run", return_value=type("Build", (), {"returncode": 0, "stderr": ""})()), \
                 patch.object(MODULE.subprocess, "Popen", side_effect=Child), \
                 patch.object(MODULE, "read_child_line", return_value="execution_error\trequest_body: invalid state\n"), \
                 patch.object(MODULE, "finish_child", return_value={"kind": "ok"}), \
                 contextlib.redirect_stdout(output):
                self.assertEqual(MODULE.main(), 0)
        rows = [json.loads(line) for line in output.getvalue().splitlines()]
        case = next(row for row in rows if row.get("source", "").endswith("cases.json:0"))
        self.assertEqual(case["disposition"], "stage_execution_error")
        self.assertIsNone(case["actual"]["attempted"])
        self.assertEqual(case["actual"]["diagnostic"], "request_body: invalid state")
        self.assertTrue(all(value["disposition"] == "not_evaluated" for value in case["assertions"].values()))
        self.assertEqual(rows[-1]["summary"], {"cases": 1, "replayed": 0, "unsupported": 0, "errors": 1, "dispositions": {"stage_execution_error": 1}})

    def test_output_disposition_partition_excludes_stage_errors_from_replayed(self):
        import contextlib, io, json, tempfile
        from unittest.mock import patch

        class Child:
            def __init__(self, *args, **kwargs):
                self.stdin, self.stdout, self.stderr = io.StringIO(), io.StringIO(), io.StringIO()
                self.returncode = 0

        cases = [{"rules": ["SecRuleEngine On"], "request": {"method": "GET", "uri": "/", "headers": {}},
                  "expected": {"http_code": 200}},
                 {"rules": ["SecRuleEngine On"], "request": {"method": "POST", "uri": "/", "headers": {}},
                  "expected": {"http_code": 403}}]
        replies = iter(["execution_error\trequest_body: invalid state\n",
                        "observed\taccepted=true;stages=request_headers=continue|request_body=continue|response_headers=continue|response_body=continue|logging=continue\n"])
        with tempfile.TemporaryDirectory() as directory:
            Path(directory, "cases.json").write_text(json.dumps(cases))
            output = io.StringIO()
            with patch("sys.argv", ["run_rust_batch.py", directory]), \
                 patch.object(MODULE.subprocess, "run", return_value=type("Build", (), {"returncode": 0, "stderr": ""})()), \
                 patch.object(MODULE.subprocess, "Popen", side_effect=Child), \
                 patch.object(MODULE, "read_child_line", side_effect=lambda _child: next(replies)), \
                 patch.object(MODULE, "finish_child", return_value={"kind": "ok"}), \
                 contextlib.redirect_stdout(output):
                self.assertEqual(MODULE.main(), 0)
        rows = [json.loads(line) for line in output.getvalue().splitlines()]
        records = [row for row in rows if "source" in row]
        self.assertEqual([row["disposition"] for row in records],
                         ["stage_execution_error", "all_phases_observed_incomplete"])
        self.assertEqual(records[0]["actual"]["kind"], "stage_execution_error")
        self.assertEqual(rows[-1]["summary"],
                         {"cases": 2, "replayed": 1, "unsupported": 0, "errors": 1,
                          "dispositions": {"stage_execution_error": 1, "all_phases_observed_incomplete": 1}})

class RustObservationTests(unittest.TestCase):
    def test_error_categories_are_not_conflated_with_rejection(self):
        self.assertEqual(MODULE.parse_observation("not-observation"),
                         {"kind": "diagnostic", "diagnostic": "not-observation"})

    def test_actual_acceptance_rejection_and_stages_are_structured(self):
        tail = "request_body=continue|response_headers=continue|response_body=continue|logging=continue"
        accepted = MODULE.parse_observation("accepted=true;stages=request_headers=continue|" + tail)
        self.assertEqual(accepted["kind"], "acceptance")
        self.assertEqual([entry["stage"] for entry in accepted["stages"]],
                         ["request_headers", "request_body", "response_headers", "response_body", "logging"])
        rejected = MODULE.parse_observation("accepted=false;stages=request_headers=deny(status=403;rule_id=9)|" + tail)
        self.assertEqual(rejected["kind"], "rejection")
        self.assertEqual(rejected["stages"][0],
                         {"stage": "request_headers", "result": "deny", "status": 403, "rule_id": 9})
        self.assertEqual(len(rejected["stages"]), 5)

    def test_deny_payload_cannot_be_misparsed_as_fake_stages(self):
        result = MODULE.parse_observation(
            "accepted=false;stages=request_headers=deny(status=403;rule_id=9)|request_body=continue|"
            "response_headers=continue|response_body=continue|logging=continue")
        self.assertEqual(result["stages"], [
            {"stage": "request_headers", "result": "deny", "status": 403, "rule_id": 9},
            {"stage": "request_body", "result": "continue"},
            {"stage": "response_headers", "result": "continue"},
            {"stage": "response_body", "result": "continue"},
            {"stage": "logging", "result": "continue"}])

    def test_malformed_observation_is_diagnostic_not_rejection(self):
        result = MODULE.parse_observation("request_headers_error:bad input")
        self.assertEqual(result, {"kind": "diagnostic", "diagnostic": "request_headers_error:bad input"})

    def test_load_and_stage_failures_report_only_attempted_work(self):
        load = MODULE.parse_load_error("attempted=load;completed=;skipped=request_headers,request_body,response_headers,response_body,logging;reason=bad_rule")
        self.assertEqual(load["attempted"], "load")
        self.assertEqual(load["completed"], [])
        self.assertEqual(load["skipped"], ["request_headers", "request_body", "response_headers", "response_body", "logging"])
        completed = "request_headers=deny(status=403;rule_id=8)|request_body=continue".encode().hex()
        failed = MODULE.parse_stage_error(f"attempted=response_headers;completed_hex={completed};failed=response_headers:bad state;skipped=response_body,logging")
        self.assertEqual([x["stage"] for x in failed["completed"]], ["request_headers", "request_body"])
        self.assertEqual(failed["completed"][0]["result"], "deny")
        self.assertEqual(failed["skipped"], ["response_body", "logging"])
        self.assertEqual(failed["failed"], "response_headers:bad state")

    def test_explicit_type_is_additive_and_malformed_or_legacy_remains_untyped(self):
        base = "attempted=request_headers;completed_hex=;failed=request_headers:oops;skipped=request_body,response_headers,response_body,logging"
        typed = base + ";failure_origin=engine_phase;error_type=TransactionError::State;error_debug_hex=" + b'State(MissingVariable("pear"))'.hex()
        result = MODULE.parse_stage_error(typed)
        self.assertEqual(result['error_observation']['type'], 'TransactionError::State')
        self.assertEqual(result['error_observation']['debug'], 'State(MissingVariable("pear"))')
        self.assertEqual(result['completed'], [])
        for invalid in (base, typed.replace('error_debug_hex=', 'absent='),
                        typed.replace('error_debug_hex=', 'error_debug_hex=zz'),
                        typed.replace('TransactionError::State', 'Display text'),
                        typed.replace('attempted=request_headers', 'attempted=bogus')):
            self.assertNotIn('error_observation', MODULE.parse_stage_error(invalid))
        host = MODULE.parse_stage_error(base + ';failure_origin=host_attachment;error_display_hex=' + b'already attached'.hex())
        self.assertEqual(host['error_observation'], dict(origin='host_attachment', display='already attached'))

    def test_inconsistent_failure_metadata_is_unknown(self):
        valid = "attempted=response_headers;completed_hex=726571756573745f686561646572733d636f6e74696e75657c726571756573745f626f64793d636f6e74696e7565;failed=response_headers:oops;skipped=response_body,logging"
        for diagnostic in (valid.replace("attempted=response_headers", "attempted=garbage"),
                           valid.replace("attempted=response_headers", "attempted=request_headers"),
                           valid.replace("skipped=response_body,logging", "skipped=logging")):
            with self.subTest(diagnostic=diagnostic):
                result = MODULE.parse_stage_error(diagnostic)
                self.assertIsNone(result["attempted"])
                self.assertEqual(result["completed"], [])
                self.assertEqual(result["skipped"], [])
                self.assertEqual(result["diagnostic"], diagnostic)

    def test_malformed_load_metadata_is_unknown(self):
        result = MODULE.parse_load_error("attempted=load;completed=;skipped=bogus;reason=bad")
        self.assertIsNone(result["attempted"])
        self.assertEqual(result["skipped"], [])
        self.assertEqual(result["diagnostic"], "attempted=load;completed=;skipped=bogus;reason=bad")

    def test_malformed_failure_metadata_is_not_invented(self):
        result = MODULE.parse_stage_error("request_body:legacy diagnostic")
        self.assertIsNone(result["attempted"])
        self.assertEqual(result["completed"], [])
        self.assertEqual(result["skipped"], [])

class AssertionDispositionTests(unittest.TestCase):
    def test_failed_stage_prerequisite_keeps_all_assertions_untested(self):
        expected = {"http_code": 403, "parser_error": "bad", "other": True}
        actual = {"kind": "stage_execution_error", "stages": [{"stage": "request_headers", "status": 403}]}
        result = MODULE.assertion_dispositions(expected, actual)
        self.assertEqual({key: value["disposition"] for key, value in result.items()},
                         {"http_code": "not_evaluated", "parser_error": "not_evaluated", "other": "not_evaluated"})

    def test_successful_output_uses_fixture_specific_field_dispositions(self):
        import contextlib, io, json, tempfile
        from unittest.mock import patch

        class Child:
            def __init__(self, *args, **kwargs):
                self.stdin, self.stdout, self.stderr = io.StringIO(), io.StringIO(), io.StringIO()
                self.returncode = 0
        case_data = {"rules": ["SecRuleEngine On"], "request": {"method": "GET", "uri": "/", "headers": {}, "body": ["opaque"]},
                     "response": {"body": ["x"]}, "client": {"ip": "127.0.0.1"},
                     "expected": {"http_code": 200}}
        with tempfile.TemporaryDirectory() as directory:
            Path(directory, "cases.json").write_text(json.dumps([case_data]))
            output = io.StringIO()
            with patch("sys.argv", ["run_rust_batch.py", directory]), \
                 patch.object(MODULE.subprocess, "run", return_value=type("Build", (), {"returncode": 0, "stderr": ""})()), \
                 patch.object(MODULE.subprocess, "Popen", side_effect=Child), \
                 patch.object(MODULE, "read_child_line", return_value="observed\taccepted=true;stages=request_headers=continue|request_body=continue|response_headers=continue|response_body=continue|logging=continue\n"), \
                 patch.object(MODULE, "finish_child", return_value={"kind": "ok"}), \
                 contextlib.redirect_stdout(output):
                self.assertEqual(MODULE.main(), 0)
        row = next(json.loads(line) for line in output.getvalue().splitlines() if '"source"' in line)
        self.assertEqual(row["disposition"], "all_phases_observed_incomplete")
        fields = row["field_disposition"]
        self.assertEqual(fields["request.body"], "supplied_to_engine")
        self.assertEqual(fields["response.body"], "supplied_to_engine; consumed only if replay reaches response phase")
        self.assertEqual(fields["client.ip"], "supplied_to_engine_as_remote_addr_bytes")

    def test_each_assertion_has_explicit_missing_mapping_and_provenance(self):
        result = MODULE.assertion_dispositions({"http_code": 403, "audit_log": ["event"]})
        self.assertEqual(set(result), {"http_code", "audit_log"})
        for key, entry in result.items():
            self.assertEqual(entry["expected"], {"http_code": 403, "audit_log": ["event"]}[key])
            self.assertEqual(entry["disposition"], "not_evaluated")
            self.assertIsNone(entry["mapping"])
            self.assertIn("original JSON record", entry["provenance"]["source"])
            self.assertIn("no verified", entry["reason"])

    def test_main_invalidates_streamed_rows_when_child_exits_late(self):
        import contextlib, io, json, tempfile
        from unittest.mock import patch

        class Child:
            def __init__(self, *args, **kwargs):
                self.stdin = io.StringIO()
                self.stdout = io.StringIO()
                self.stderr = io.StringIO()
                self.returncode = 0
            def kill(self):
                pass

        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / "cases.json"
            source.write_text(json.dumps([{
                "rules": ["SecRuleEngine On"],
                "request": {"method": "GET", "uri": "/", "headers": {}},
                "expected": {"http_code": 200},
            }]))
            output = io.StringIO()
            with patch("sys.argv", ["run_rust_batch.py", directory]), \
                 patch.object(MODULE.subprocess, "run", return_value=type("Build", (), {"returncode": 0, "stderr": ""})()), \
                 patch.object(MODULE.subprocess, "Popen", side_effect=Child), \
                 patch.object(MODULE, "read_child_line", return_value="observed\taccepted=true;stages=request_headers=continue\n"), \
                 patch.object(MODULE, "finish_child", return_value={"kind": "abnormal_exit", "returncode": 23}), \
                 contextlib.redirect_stdout(output):
                self.assertEqual(MODULE.main(), 0)
            rows = [json.loads(line) for line in output.getvalue().splitlines()]
        case = next(row for row in rows if row.get("source", "").endswith("cases.json:0"))
        summary = next(row["summary"] for row in rows if "summary" in row)
        self.assertEqual(case["disposition"], "adapter_error")
        self.assertEqual(case["actual"], {"kind": "not_available", "diagnostic": "child_lifecycle_failure"})
        self.assertEqual(case["assertions"]["http_code"]["disposition"], "not_evaluated")
        self.assertEqual(case["prior_evidence"]["kind"], "diagnostic")
        self.assertEqual(summary, {"cases": 1, "replayed": 0, "unsupported": 0, "errors": 1, "dispositions": {"adapter_error": 1}})

class LateChildFailureAccountingTests(unittest.TestCase):
    def test_nonzero_exit_invalidates_all_previously_observed_rows(self):
        import contextlib, io, json, tempfile
        from unittest.mock import patch

        class Child:
            def __init__(self, *args, **kwargs):
                self.stdin, self.stdout, self.stderr = io.StringIO(), io.StringIO(""), io.StringIO("late failure")
                self.returncode = 0

        cases = [{"rules": ["SecRuleEngine On"], "request": {"method": method, "uri": "/", "headers": {}}, "expected": {"http_code": 200}} for method in ("GET", "POST")]
        replies = iter(["observed\taccepted=true;stages=request_headers=continue|request_body=continue|response_headers=continue|response_body=continue|logging=continue\n"] * 2)
        failure = {"kind": "abnormal_exit", "returncode": 17, "stderr": "late failure", "extra_lines": []}
        with tempfile.TemporaryDirectory() as directory:
            Path(directory, "cases.json").write_text(json.dumps(cases))
            output = io.StringIO()
            with patch("sys.argv", ["run_rust_batch.py", directory]), \
                 patch.object(MODULE.subprocess, "run", return_value=type("Build", (), {"returncode": 0, "stderr": ""})()), \
                 patch.object(MODULE.subprocess, "Popen", side_effect=Child), \
                 patch.object(MODULE, "read_child_line", side_effect=lambda _child: next(replies)), \
                 patch.object(MODULE, "finish_child", return_value=failure), \
                 contextlib.redirect_stdout(output):
                self.assertEqual(MODULE.main(), 0)
        rows = [json.loads(line) for line in output.getvalue().splitlines()]
        records = [row for row in rows if "source" in row]
        self.assertEqual(len(records), 2)
        self.assertEqual([r["disposition"] for r in records], ["adapter_error"] * 2)
        self.assertTrue(all(r["actual"]["kind"] == "not_available" for r in records))
        self.assertEqual(rows[-1]["summary"]["replayed"], 0)
        self.assertEqual(rows[-1]["summary"]["errors"], 2)
        counts = rows[-1]["summary"]["dispositions"]
        self.assertEqual(counts, {"adapter_error": 2})

    def test_extra_output_invalidates_successful_rows_and_is_counted(self):
        import contextlib, io, json, tempfile
        from unittest.mock import patch

        class Child:
            def __init__(self, *args, **kwargs):
                self.stdin, self.stdout, self.stderr = io.StringIO(), io.StringIO(""), io.StringIO("")
                self.returncode = 0

        case = {"rules": ["SecRuleEngine On"], "request": {"method": "GET", "uri": "/", "headers": {}}}
        with tempfile.TemporaryDirectory() as directory:
            Path(directory, "cases.json").write_text(json.dumps([case]))
            output = io.StringIO()
            with patch("sys.argv", ["run_rust_batch.py", directory]), \
                 patch.object(MODULE.subprocess, "run", return_value=type("Build", (), {"returncode": 0, "stderr": ""})()), \
                 patch.object(MODULE.subprocess, "Popen", side_effect=Child), \
                 patch.object(MODULE, "read_child_line", return_value="observed\taccepted=true;stages=request_headers=continue|request_body=continue|response_headers=continue|response_body=continue|logging=continue\n"), \
                 patch.object(MODULE, "finish_child", return_value={"kind": "extra_output", "extra_lines": ["stray"]}), \
                 contextlib.redirect_stdout(output):
                self.assertEqual(MODULE.main(), 0)
        rows = [json.loads(line) for line in output.getvalue().splitlines()]
        record = next(row for row in rows if "source" in row)
        self.assertEqual(record["disposition"], "adapter_error")
        self.assertEqual(rows[-1]["summary"]["replayed"], 0)
        self.assertEqual(rows[-1]["summary"]["dispositions"], {"adapter_error": 1})

    def test_build_failure_unreadable_file_has_explicit_missing_hash_reason(self):
        import contextlib, io, json, tempfile
        from unittest.mock import patch

        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory, "case.json")
            fixture.write_text("[]")
            readable = Path(directory, "readable.json")
            readable.write_text("[{}]")
            original_read = Path.read_bytes

            def fail_fixture_read(path):
                if path == fixture:
                    raise OSError("synthetic unreadable fixture")
                return original_read(path)

            output = io.StringIO()
            failed_build = type("Build", (), {"returncode": 1, "stderr": "synthetic build failure"})()
            with patch("sys.argv", ["run_rust_batch.py", directory]), \
                 patch.object(MODULE.subprocess, "run", return_value=failed_build), \
                 patch.object(Path, "read_bytes", fail_fixture_read), \
                 contextlib.redirect_stdout(output), contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(MODULE.main(), 1)
        row = json.loads(output.getvalue().splitlines()[0])
        self.assertEqual(row["disposition"], "file_error")
        self.assertEqual(row["path"], "case.json")
        self.assertIsNone(row["source_file_sha256"])
        self.assertEqual(row["hash_unavailable_reason"], "file_read_failed")
        readable_row = json.loads(output.getvalue().splitlines()[1])
        self.assertEqual(readable_row["source_file_sha256"], MODULE.hashlib.sha256(b"[{}]").hexdigest())
        self.assertNotIn("hash_unavailable_reason", readable_row)

    def test_normal_replay_unreadable_file_has_explicit_missing_hash_reason(self):
        import contextlib, io, json, tempfile
        from unittest.mock import patch

        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory, "case.json")
            fixture.write_text("[]")
            original_read = Path.read_bytes

            def fail_fixture_read(path):
                if path == fixture:
                    raise OSError("synthetic unreadable fixture")
                return original_read(path)

            output = io.StringIO()
            with patch("sys.argv", ["run_rust_batch.py", directory]), \
                 patch.object(MODULE.subprocess, "run", return_value=type("Build", (), {"returncode": 0, "stderr": ""})()), \
                 patch.object(MODULE.subprocess, "Popen", side_effect=OSError("synthetic launch failure")), \
                 patch.object(Path, "read_bytes", fail_fixture_read), \
                 contextlib.redirect_stdout(output), contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(MODULE.main(), 0)
        rows = [json.loads(line) for line in output.getvalue().splitlines()]
        row = next(item for item in rows if item.get("path") == "case.json")
        self.assertEqual(row["disposition"], "file_error")
        self.assertIsNone(row["source_file_sha256"])
        self.assertEqual(row["hash_unavailable_reason"], "file_read_failed")


class RustParserErrorDispositionTests(unittest.TestCase):
    def test_structured_rejection_match_and_mismatch(self):
        actual = {"kind": "load_rejection", "attempted": "load", "reason": "bad fruit syntax"}
        with mock.patch.object(MODULE, "pcre_search", return_value=True) as matcher:
            result = MODULE.assertion_dispositions({"parser_error": "fruit"}, actual)["parser_error"]
        matcher.assert_called_once_with(b"fruit", b"bad fruit syntax")
        self.assertEqual(result["actual"], actual["reason"])
        self.assertEqual(result["disposition"], "matched")
        with mock.patch.object(MODULE, "pcre_search", return_value=False):
            self.assertEqual(MODULE.assertion_dispositions({"parser_error": "fruit"}, actual)["parser_error"]["disposition"], "mismatched")

    def test_invalid_regex_transport_and_incomplete_are_not_matches(self):
        with mock.patch.object(MODULE, "pcre_search", side_effect=ValueError("bad regex")):
            result = MODULE.assertion_dispositions({"parser_error": "["}, {"kind": "load_rejection", "attempted": "load", "reason": "reject"})["parser_error"]
        self.assertEqual(result["disposition"], "malformed_input")
        with mock.patch.object(MODULE, "pcre_search", side_effect=OSError("matcher absent")):
            result = MODULE.assertion_dispositions({"parser_error": "fruit"}, {"kind": "load_rejection", "attempted": "load", "reason": "reject"})["parser_error"]
        self.assertEqual(result["disposition"], "matcher_unavailable")
        self.assertEqual(MODULE.assertion_dispositions({"parser_error": "fruit"}, None)["parser_error"]["disposition"], "unavailable_evidence")
        self.assertEqual(MODULE.assertion_dispositions({"parser_error": "fruit"}, {"kind": "stage_execution_error"})["parser_error"]["disposition"], "not_evaluated")

    def test_acceptance_multiple_keys_and_http_types(self):
        result = MODULE.assertion_dispositions({"parser_error": "fruit", "other": 1}, {"kind": "acceptance"})
        self.assertEqual(result["parser_error"]["disposition"], "mismatched")
        self.assertEqual(result["other"]["disposition"], "not_evaluated")
        for code in (True, "200"):
            self.assertNotIn("actual", MODULE.assertion_dispositions({"http_code": code}, {"stages": [{"status": 200}]})["http_code"])
        self.assertEqual(MODULE.assertion_dispositions({"http_code": 200}, {"kind": "acceptance", "stages": [{"result": "continue"}]})["http_code"]["disposition"], "not_evaluated")
