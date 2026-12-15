"""Offline regression checks for the public-API fixture adapter."""
import json
import base64
import os
import pathlib
import subprocess
import tempfile
import unittest
import shutil
import sys
sys.path.insert(0, str(pathlib.Path(__file__).parent))
from run_batch import compare_redirect_url, compare_log_predicate, account_expected_keys
from run_batch import pcre_search
import run_batch
import contextlib
import io
from unittest import mock

HERE = pathlib.Path(__file__).parent
FIXTURE = pathlib.Path("/opt/modsecurity-3.0.17/test/test-cases/regression/action-block.json")
SCRIPT = HERE / "run_fixture.py"
RUNNER = pathlib.Path(os.environ.get("MODSEC_REFERENCE_RUNNER", "/tmp/ms-reference-runner"))


def compare_messages(expected, actual):
    """Compare ordered message records without collapsing repeats."""
    remaining = list(actual)
    missing = []
    for item in expected:
        try:
            remaining.remove(item)
        except ValueError:
            missing.append(item)
    return {"missing": missing, "unexpected": remaining,
            "matches": not missing and not remaining}


class MessageComparisonTests(unittest.TestCase):
    def test_expected_key_dispositions_are_independent_and_explicit(self):
        raw = base64.b64encode(b"fruit marker").decode()
        obs = {"observed_http_code": 403, "http_assertion": "mismatch",
               "debug_log_raw_base64": raw, "server_log_raw_base64": raw,
               "stages": [{"intervention": True, "url": ""}]}
        d = account_expected_keys({"http_code": 200, "error_log": "fruit", "redirect_url": "",
                                   "future_key": 7}, obs)
        self.assertEqual(d["http_code"]["assertion"], "mismatch")
        self.assertEqual(d["error_log"]["assertion"], "matched")
        self.assertEqual(d["redirect_url"]["assertion"], "matched")
        self.assertEqual(d["future_key"]["assertion"], "unknown_expectation")
        self.assertEqual(account_expected_keys({}, obs), {})
        self.assertEqual(account_expected_keys({"http_code": "200"}, obs)["http_code"]["assertion"],
                         "malformed_input")
        absent = account_expected_keys({"redirect_url": "x", "audit_log": "x"}, {"stages": []})
        self.assertEqual(absent["redirect_url"]["assertion"], "unavailable_evidence")
        self.assertEqual(absent["audit_log"]["assertion"], "unavailable_evidence")
        self.assertEqual(account_expected_keys({"http_code": 200}, {})["http_code"]["assertion"],
                         "unavailable_evidence")

    def test_log_predicates_match_mismatch_malformed_and_bytes(self):
        encoded = base64.b64encode(b"prefix \xff marker\n").decode("ascii")
        self.assertEqual(compare_log_predicate("marker", encoded)["assertion"], "matched")
        self.assertEqual(compare_log_predicate("absent", encoded)["assertion"], "mismatch")
        self.assertEqual(compare_log_predicate("[", encoded)["assertion"], "malformed_input")
        self.assertEqual(compare_log_predicate("x", None)["assertion"], "unavailable_evidence")
        self.assertEqual(compare_log_predicate("x", "!!!")["assertion"], "malformed_input")
        # PCRE2's \K resets the reported match start; Python re rejects it.
        self.assertTrue(pcre_search(b"marker\\Ktail", b"prefix markertail"))
        self.assertFalse(pcre_search(b"marker\\Kmissing", b"prefix markertail"))
        with self.assertRaises(ValueError):
            pcre_search(b"[", b"anything")
    def test_missing_expected_unexpected_and_repetition_are_distinct(self):
        same = {"rule_id": 1, "phase": 1, "disruptive": False, "message": "repeat"}
        other = {"rule_id": 2, "phase": 1, "disruptive": False, "message": "extra"}
        result = compare_messages([same, same], [same, other])
        self.assertEqual(result["missing"], [same])
        self.assertEqual(result["unexpected"], [other])
        self.assertFalse(result["matches"])
        self.assertEqual(compare_messages([same, same], [same, same])["missing"], [])
        self.assertEqual(compare_messages([same, same], [same])["missing"], [same])


class BatchIntegrationKats(unittest.TestCase):
    def invoke_batch(self, root, child_results):
        output = io.StringIO()
        with mock.patch.object(sys, "argv", ["run_batch.py", str(root)]), \
             mock.patch.object(run_batch.subprocess, "run", side_effect=child_results), \
             mock.patch.object(run_batch, "pcre_search", side_effect=lambda pattern, subject: (_ for _ in ()).throw(ValueError("synthetic invalid regex")) if pattern == b"[" else pattern.strip(b"\\\\d").lower() in subject.lower()), \
             contextlib.redirect_stdout(output):
            self.assertEqual(run_batch.main(), 0)
        rows = [json.loads(line) for line in output.getvalue().splitlines()]
        return rows[:-1], rows[-1]["summary"]

    def child(self, stdout="", stderr="", code=0):
        return subprocess.CompletedProcess(["synthetic-child"], code, stdout, stderr)

    def test_nonzero_child_json_retains_reliable_observation_but_stays_failure(self):
        observation = {"stages": [{"intervention": True, "url": ""}],
                       "observed_http_code": 418, "http_assertion": "mismatch",
                       "server_log_raw_base64": base64.b64encode(b"fruit").decode()}
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "case.json").write_text(json.dumps([{"expected": {
                "http_code": 200, "error_log": "fruit", "redirect_url": "",
                "extra": "unknown"}}]), encoding="utf8")
            rows, summary = self.invoke_batch(root, [self.child(json.dumps(observation), code=7)])
        row = rows[0]
        self.assertEqual(row["status"], "failure")
        self.assertEqual(row["execution"], "child_nonzero_result_valid")
        self.assertEqual(row["observation"], observation)
        self.assertEqual(row["child_exit_code"], 7)
        self.assertEqual(row["expected_key_dispositions"]["http_code"]["assertion"], "mismatch")
        self.assertEqual(row["expected_key_dispositions"]["error_log"]["assertion"], "matched")
        self.assertEqual(row["expected_key_dispositions"]["redirect_url"]["assertion"], "matched")
        self.assertEqual(row["expected_key_dispositions"]["extra"]["assertion"], "unknown_expectation")
        self.assertEqual(summary["failures"], 1)

    def test_load_rejection_and_unavailable_are_distinguished(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "case.json").write_text(json.dumps([
                {"expected": {"parser_error": "bad", "http_code": 200}},
                {"expected": {"parser_error": "[", "future": 1}},
                {"expected": {"error_log": "fruit", "redirect_url": "", "debug_log": "["}}]), encoding="utf8")
            rows, _ = self.invoke_batch(root, [
                self.child(stderr="reference rejected fixture rules parser_error=bad syntax", code=2),
                self.child(stderr="native reference runner not found", code=127),
                self.child(stderr="reference rejected fixture rules parser_error=bad syntax", code=2)])
        self.assertEqual(rows[0]["execution_disposition"], "load_rejected")
        self.assertEqual(rows[0]["expected_key_dispositions"]["parser_error"]["assertion"], "matched")
        self.assertEqual(rows[0]["expected_key_dispositions"]["http_code"]["assertion"], "not_evaluated")
        self.assertEqual(rows[1]["execution_disposition"], "adapter_unavailable")
        self.assertEqual(rows[1]["expected_key_dispositions"]["parser_error"]["assertion"], "malformed_input")
        self.assertEqual(rows[1]["expected_key_dispositions"]["future"]["assertion"], "unknown_expectation")
        dispositions = rows[2]["expected_key_dispositions"]
        self.assertEqual(dispositions["error_log"]["assertion"], "not_evaluated")
        self.assertEqual(dispositions["redirect_url"]["assertion"], "not_evaluated")
        self.assertEqual(dispositions["debug_log"]["assertion"], "malformed_input")

    def test_incomplete_transcript_timeout_and_empty_expectations(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "case.json").write_text(json.dumps([
                {"expected": {}}, {"expected": {"http_code": 200}}]), encoding="utf8")
            timeout = subprocess.TimeoutExpired(["synthetic-child"], 1, output="partial")
            rows, _ = self.invoke_batch(root, [self.child("{incomplete", code=0), timeout])
        self.assertEqual(rows[0]["category"], "malformed_child_result")
        self.assertEqual(rows[0]["failure_scope"], "case")
        self.assertEqual(rows[0]["expected_key_dispositions"], {})
        self.assertEqual(rows[1]["category"], "child_timeout")
        self.assertEqual(rows[1]["expected_key_dispositions"]["http_code"]["assertion"], "not_evaluated")

    def test_unknown_expectations_never_pass_completed_or_load_rejection(self):
        observation = {"stages": [], "observed_http_code": 200, "http_assertion": "matched"}
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "case.json").write_text(json.dumps([
                {"expected": {"future": "value"}},
                {"expected": {"parser_error": "bad", "future": "value"}}]), encoding="utf8")
            rows, summary = self.invoke_batch(root, [
                self.child(json.dumps(observation)),
                self.child(stderr="reference rejected fixture rules parser_error=bad syntax", code=2)])
        self.assertEqual(rows[0]["expected_key_dispositions"]["future"]["assertion"], "unknown_expectation")
        self.assertNotEqual(rows[0]["status"], "observed")
        self.assertEqual(rows[1]["expected_key_dispositions"]["parser_error"]["assertion"], "matched")
        self.assertEqual(rows[1]["expected_key_dispositions"]["future"]["assertion"], "unknown_expectation")
        self.assertNotEqual(rows[1]["status"], "observed")
        self.assertEqual(summary["observed"], 0)


@unittest.skipUnless(RUNNER.is_file(), "compiled local reference runner is unavailable")
class NativeMessageTests(unittest.TestCase):
    def test_native_phase_ledger_from_synthetic_fruit_runs(self):
        # Exercise actual producer output through its parser using only local,
        # synthetic fruit cases. Never follow the URL field in observations.
        cases = [
            {"title": "fruit pear absent body", "rules": ["SecRuleEngine On",
             'SecRule REQUEST_URI "@streq /fruit/pear" "id:987681,phase:1,pass,log,msg:\'pear marker\'"'],
             "request": {"method": "GET", "uri": "/fruit/pear", "headers": {}},
             "response": {"status": 204}},
            {"title": "fruit plum supplied body", "rules": ["SecRuleEngine On",
             'SecRule REQUEST_URI "@streq /fruit/plum" "id:987682,phase:1,deny,status:418,log,msg:\'plum marker\'"'],
             "request": {"method": "POST", "uri": "/fruit/plum", "headers": {},
                         "body": ["fruit:plum"]}, "response": {"status": 204}},
        ]
        observations = []
        for case in cases:
            with tempfile.TemporaryDirectory() as directory:
                fixture = pathlib.Path(directory) / "fruit.json"
                fixture.write_text(json.dumps([case]), encoding="utf-8")
                result = subprocess.run(["python3", str(SCRIPT), str(fixture), "0"],
                                        text=True, capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            observations.append(json.loads(result.stdout))
        order = ["request_headers", "request_body", "response_headers",
                 "response_body", "logging"]
        self.assertEqual([[call["stage"] for call in row["phase_calls"]]
                          for row in observations], [order, order])
        self.assertEqual(observations[0]["phase_calls"][1], {
            "stage": "request_body", "state": "omitted", "return_code": None,
            "return_code_availability": "unavailable"})
        self.assertEqual(observations[1]["phase_calls"][1], {
            "stage": "request_body", "state": "called", "return_code": 1,
            "return_code_availability": "available"})
        for row in observations:
            self.assertEqual(row["phase_calls"][-1], {
                "stage": "logging", "state": "called", "return_code": None,
                "return_code_availability": "unavailable"})
            self.assertIn(b"marker", base64.b64decode(row["server_log_raw_base64"]))
        self.assertEqual(observations[0]["http_status_observation"]["source"],
                         "supplied_host_status")
        self.assertEqual(observations[0]["observed_http_code"], 204)
        self.assertIn(b"pear marker", base64.b64decode(
            observations[0]["server_log_raw_base64"]))
        self.assertFalse(any(stage["intervention"] for stage in observations[0]["stages"]))
        self.assertEqual(observations[1]["http_status_observation"]["source"],
                         "public_intervention")
        self.assertEqual(observations[1]["observed_http_code"], 418)
        self.assertTrue(any(stage["intervention"] and stage["status"] == 418
                            for stage in observations[1]["stages"]))

    def test_native_phase_ledger_from_synthetic_fruit_runs(self):
        # Exercise both ends of the actual producer/consumer boundary. The
        # first transaction has no request-body call; the second supplies a
        # body and receives a real disruptive intervention. No corpus fixture
        # is read, and URLs in observations are never followed.
        cases = [
            {"title": "fruit pear absent body Continue",
             "rules": ["SecRuleEngine On",
                       'SecRule REQUEST_URI "@streq /fruit/pear" "id:987681,phase:1,pass,log,msg:\'pear marker\'"'],
             "request": {"method": "GET", "uri": "/fruit/pear", "headers": {}},
             "response": {"status": 204}},
            {"title": "fruit plum supplied body intervention",
             "rules": ["SecRuleEngine On",
                       'SecRule REQUEST_URI "@streq /fruit/plum" "id:987682,phase:1,deny,status:418,log,msg:\'plum marker\'"'],
             "request": {"method": "POST", "uri": "/fruit/plum", "headers": {},
                         "body": ["fruit:plum"]},
             "response": {"status": 204}},
        ]
        observations = []
        for case in cases:
            with tempfile.TemporaryDirectory() as directory:
                fixture = pathlib.Path(directory) / "fruit.json"
                fixture.write_text(json.dumps([case]), encoding="utf-8")
                result = subprocess.run(["python3", str(SCRIPT), str(fixture), "0"],
                                        text=True, capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            observations.append(json.loads(result.stdout))

        expected_order = ["request_headers", "request_body", "response_headers",
                          "response_body", "logging"]
        self.assertEqual([[call["stage"] for call in item["phase_calls"]]
                          for item in observations], [expected_order, expected_order])
        absent, supplied = [item["phase_calls"][1] for item in observations]
        self.assertEqual(absent, {"stage": "request_body", "state": "omitted",
                                  "return_code": None,
                                  "return_code_availability": "unavailable"})
        self.assertEqual(supplied, {"stage": "request_body", "state": "called",
                                    "return_code": 1,
                                    "return_code_availability": "available"})
        for item in observations:
            self.assertEqual(item["phase_calls"][-1], {
                "stage": "logging", "state": "called", "return_code": None,
                "return_code_availability": "unavailable"})
            called = [call for call in item["phase_calls"]
                      if call["return_code_availability"] == "available"]
            self.assertTrue(all(isinstance(call["return_code"], int) for call in called))
        self.assertEqual(observations[0]["http_status_observation"]["source"],
                         "supplied_host_status")
        self.assertEqual(observations[0]["observed_http_code"], 204)
        self.assertIn(b"pear marker", base64.b64decode(
            observations[0]["server_log_raw_base64"]))
        self.assertFalse(any(stage["intervention"] for stage in observations[0]["stages"]))
        self.assertEqual(observations[1]["http_status_observation"]["source"],
                         "public_intervention")
        self.assertEqual(observations[1]["observed_http_code"], 418)
        self.assertTrue(any(stage["intervention"] and stage["status"] == 418
                            for stage in observations[1]["stages"]))

    def test_load_rejection_exposes_distinct_public_parser_diagnostics(self):
        def rejected(rule):
            record = {"title": "isolated rejected-rule diagnostic KAT",
                      "rules": ["SecRuleEngine On", rule],
                      "request": {"method": "GET", "uri": "/", "headers": {}}}
            with tempfile.TemporaryDirectory() as directory:
                path = pathlib.Path(directory) / "case.json"
                path.write_text(json.dumps([record]), encoding="utf-8")
                return subprocess.run(["python3", str(SCRIPT), str(path), "0"],
                                      text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        first = rejected('SecRule REQUEST_URI')
        second = rejected('SecRule REQUEST_URI "@streq x" "id:987660,phase:1,pass"\nSecRule REQUEST_URI "@streq y" "id:987660,phase:1,pass"')
        for result in (first, second):
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("reference rejected fixture rules", result.stderr)
            self.assertIn("parser_error=", result.stderr)
        self.assertNotEqual(first.stderr, second.stderr)

    def test_native_messages_retain_repeats_and_order(self):
        record = {"title": "benign synthetic repeated messages",
                  "rules": ["SecRuleEngine On",
                            'SecRule REQUEST_URI "@streq /" "id:987651,phase:1,pass,log,msg:\'duplicate\'"',
                            'SecRule REQUEST_URI "@streq /" "id:987652,phase:1,pass,log,msg:\'duplicate\'"'],
                  "request": {"method": "GET", "uri": "/", "headers": {}},
                  # Supply the host response explicitly; an absent status is not
                  # an observation of the harness default (200).
                  "response": {"status": 200},
                  "expected": {"http_code": 200}}
        with tempfile.NamedTemporaryFile("w", encoding="utf-8") as f:
            json.dump([record], f)
            f.flush()
            result = subprocess.run(["python3", str(SCRIPT), f.name, "0"], text=True,
                                    stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                    env={**os.environ, "MODSEC_REFERENCE_LOG_MODE": "rule_message"})
        self.assertEqual(result.returncode, 0, result.stderr)
        messages = json.loads(result.stdout)["rule_messages"]
        self.assertEqual([m["rule_id"] for m in messages], [987651, 987652])
        # The callback exposes rendered server-log text, not RuleMessage::m_message.
        self.assertEqual(len(messages), 2)
        self.assertTrue(all("duplicate" in m["message"] for m in messages))

    def test_method_and_protocol_known_answers_use_public_transaction_path(self):
        base = {"title": "synthetic processURI argument known answer",
                "rules": ["SecRuleEngine On",
                          'SecRule REQUEST_METHOD "@streq POST" "id:987658,phase:1,deny,status:419"',
                          'SecRule REQUEST_PROTOCOL "@streq HTTP/1.1" "id:987659,phase:1,deny,status:420"'],
                "request": {"method": "POST", "uri": "/", "headers": {}},
                "expected": {"http_code": 419}}
        with tempfile.NamedTemporaryFile("w", encoding="utf-8") as f:
            json.dump([base], f); f.flush()
            result = subprocess.run(["python3", str(SCRIPT), f.name, "0"], text=True, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)

        self.assertEqual(json.loads(result.stdout)["observed_http_code"], 419)
        base["request"]["method"] = "GET"
        base["expected"]["http_code"] = 420
        with tempfile.NamedTemporaryFile("w", encoding="utf-8") as f:
            json.dump([base], f); f.flush()
            result = subprocess.run(["python3", str(SCRIPT), f.name, "0"], text=True, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(result.stdout)["observed_http_code"], 420)
        # Protocol's public variable must be derived from the third processURI argument.
        base["rules"] = ["SecRuleEngine On",
                         'SecRule REQUEST_PROTOCOL "@streq HTTP/1.1" "id:987659,phase:1,deny,status:420"']
        base["expected"]["http_code"] = 420
        with tempfile.NamedTemporaryFile("w", encoding="utf-8") as f:
            json.dump([base], f); f.flush()
            result = subprocess.run(["python3", str(SCRIPT), f.name, "0"], text=True, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)


    def test_supplied_version_and_connection_metadata_reach_public_variables(self):
        # Each real native producer run differs in one supplied dimension. The
        # omitted/default control is exercised separately from explicit values.
        cases = [
            ({"http_version": "2.0"}, 'REQUEST_PROTOCOL "@streq HTTP/2.0"', 431),
            ({}, 'REQUEST_PROTOCOL "@streq HTTP/1.1"', 432),
            ({"client": {"ip": "192.0.2.17", "port": 2717}}, 'REMOTE_ADDR "@streq 192.0.2.17"', 433),
            ({"client": {"port": 2717}}, 'REMOTE_PORT "@streq 2717"', 434),
            ({"server": {"ip": "198.51.100.23", "port": 8023}}, 'SERVER_ADDR "@streq 198.51.100.23"', 435),
            ({"server": {"port": 8023}}, 'SERVER_PORT "@streq 8023"', 436),
            # Harness defaults are also passed through the real producer. These
            # cases distinguish omitted connection facts from supplied values.
            ({}, 'REMOTE_ADDR "@rx ^$"', 437),
            ({}, 'REMOTE_PORT "@streq 0"', 438),
            ({}, 'SERVER_ADDR "@rx ^$"', 439),
            ({}, 'SERVER_PORT "@streq 0"', 440),
        ]
        for supplied, condition, status in cases:
            record = {"title": "synthetic supplied metadata known answer", **{k: v for k, v in supplied.items() if k in ("client", "server")},
                      "rules": ["SecRuleEngine On", f'SecRule {condition} "id:{status},phase:1,deny,status:{status}"'],
                      "request": {"method": "GET", "uri": "/metadata", "headers": {}, **({"http_version": supplied["http_version"]} if "http_version" in supplied else {})}}
            with tempfile.NamedTemporaryFile("w", encoding="utf-8") as f:
                json.dump([record], f); f.flush()
                result = subprocess.run(["python3", str(SCRIPT), f.name, "0"], text=True, capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(json.loads(result.stdout)["observed_http_code"], status)

    def test_invalid_metadata_types_are_rejected_before_runner(self):
        for request, expected in (({"http_version": 2}, "request http_version"),
                                  ({"client": {"port": True}}, "client.port"),
                                  ({"server": {"ip": 4}}, "server.ip")):
            record = {k: v for k, v in request.items() if k in ("client", "server")}
            record.update({"rules": [], "request": {"method": "GET", "uri": "/", "headers": {}, **({"http_version": request["http_version"]} if "http_version" in request else {})}})
            with tempfile.NamedTemporaryFile("w", encoding="utf-8") as f:
                json.dump([record], f); f.flush()
                result = subprocess.run(["python3", str(SCRIPT), f.name, "0"], text=True, capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(expected, result.stderr)

    def test_disruptive_rule_uses_transaction_channel_not_log_callback(self):
        record = {"title": "synthetic disruptive message control",
                  "rules": ["SecRuleEngine On",
                            "SecRule REQUEST_URI \"@streq /\" \"id:987653,phase:1,deny,status:418,msg:\'blocked\'\"" ],
                  "request": {"method": "GET", "uri": "/", "headers": {}},
                  "expected": {"http_code": 418}}
        with tempfile.NamedTemporaryFile("w", encoding="utf-8") as f:
            json.dump([record], f)
            f.flush()
            result = subprocess.run(["python3", str(SCRIPT), f.name, "0"], text=True,
                                    stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertEqual(result.returncode, 0, result.stderr)
        observed = json.loads(result.stdout)
        self.assertEqual(observed["observed_http_code"], 418)
        self.assertEqual(observed["rule_messages"], [])
        stage = observed["stages"][0]
        self.assertTrue(stage["intervention"])
        self.assertEqual(stage["status"], 418)

    def test_server_log_callback_records_are_delimited_and_transaction_scoped(self):
        rules = ["SecRuleEngine On",
                 'SecRule REQUEST_URI "@streq /logged" "id:987670,phase:1,pass,log,msg:\'first marker\'"',
                 'SecRule REQUEST_URI "@streq /logged" "id:987671,phase:1,pass,log,msg:\'second marker\'"']

        def observe(uri):
            record = {"title": "benign transaction log callback isolation", "rules": rules,
                      "request": {"method": "GET", "uri": uri, "headers": {}}}
            with tempfile.NamedTemporaryFile("w", encoding="utf-8") as f:
                json.dump([record], f)
                f.flush()
                result = subprocess.run(["python3", str(SCRIPT), f.name, "0"],
                                        text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            self.assertEqual(result.returncode, 0, result.stderr)
            return base64.b64decode(json.loads(result.stdout)["server_log_raw_base64"])

        first = observe("/logged")
        # Two expected native callback records must be present, in order, and
        # separated by the newline appended by the native callback.
        self.assertEqual(first.count(b"first marker"), 1)
        self.assertEqual(first.count(b"second marker"), 1)
        self.assertLess(first.index(b"first marker"), first.index(b"second marker"))
        self.assertIn(b"\n", first[first.index(b"first marker"):first.index(b"second marker")])
        # A distinct transaction with no matching rule must not inherit either
        # prior callback record (or a stale callback context).
        self.assertEqual(observe("/quiet"), b"")


@unittest.skipUnless(FIXTURE.exists(), "official local fixture corpus is unavailable")
class RunnerTests(unittest.TestCase):
    def test_http_observation_does_not_depend_on_expectation(self):
        transcript = ("request_headers\t0\t0\t0\t\nresponse_headers\t0\t0\t0\t\nresponse_body\t0\t0\t0\t\n"
                      "phase_call\trequest_headers\tcalled\t0\tavailable\n"
                      "phase_call\trequest_body\tomitted\t\tunavailable\n"
                      "phase_call\tresponse_headers\tcalled\t0\tavailable\n"
                      "phase_call\tresponse_body\tcalled\t0\tavailable\n"
                      "phase_call\tlogging\tcalled\t\tunavailable\n")
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            runner = root / "runner"
            runner.write_text("#!/bin/sh\nprintf '%b' " + repr(transcript) + "\n", encoding="utf-8")
            runner.chmod(0o755)
            results = []
            for expected in (None, 200, 403):
                case = {"rules": ["SecRuleEngine On"], "request": {"method": "GET", "uri": "/", "headers": {}}, "response": {"status": 201}}
                if expected is not None:
                    case["expected"] = {"http_code": expected}
                fixture = root / f"{len(results)}.json"
                fixture.write_text(json.dumps([case]), encoding="utf-8")
                result = subprocess.run(["python3", str(SCRIPT), str(fixture), "0"], env={**os.environ, "MODSEC_REFERENCE_RUNNER": str(runner)}, text=True, capture_output=True)
                results.append((result, json.loads(result.stdout)))
        self.assertEqual([o["observed_http_code"] for _, o in results], [201, 201, 201])
        self.assertEqual([o["http_status_observation"]["source"] for _, o in results], ["supplied_host_status"] * 3)
        self.assertIsNone(results[0][1]["http_assertion"])
        self.assertEqual(results[1][1]["http_assertion"], "mismatch")
        self.assertEqual(results[2][1]["http_assertion"], "mismatch")
        self.assertEqual([o["stages"] for _, o in results], [results[0][1]["stages"]] * 3)

    def test_server_log_regex_is_evaluated_against_retained_bytes(self):
        record = {"title": "benign server log regex KAT", "rules": ["SecRuleEngine On",
                  'SecRule REQUEST_URI "@streq /" "id:987657,phase:1,pass,log,msg:\'benign marker\'"'],
                  "request": {"method": "GET", "uri": "/", "headers": {}}}
        for expression in ("benign marker", "never present", ""):
            record["expected"] = {"error_log": expression}
            with tempfile.TemporaryDirectory() as directory:
                root = pathlib.Path(directory)
                (root / "case.json").write_text(json.dumps([record]), encoding="utf-8")
                result = subprocess.run(["python3", str(HERE / "run_batch.py"), str(root)],
                                        text=True, capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            row = json.loads(result.stdout.splitlines()[0])
            expected_assertion = {"benign marker": "matched", "never present": "mismatch", "": "matched"}[expression]
            self.assertEqual(row["status"], "failure" if expected_assertion == "mismatch" else "observed")
            raw = base64.b64decode(row["observation"]["server_log_raw_base64"])
            self.assertIn(b"benign marker", raw)
            self.assertEqual(row["assertions"]["error_log"]["assertion"], expected_assertion)
            summary = json.loads(result.stdout.splitlines()[-1])["summary"]
            self.assertEqual((summary["cases"], summary["observed"], summary["failures"],
                              summary["unhandled"]), (1, int(expected_assertion != "mismatch"),
                                                       int(expected_assertion == "mismatch"), 0))
            self.assertEqual(sum(summary["categories"].values()), summary["cases"])

    def test_redirect_url_missing_stage_evidence_is_not_negative(self):
        self.assertEqual(compare_redirect_url("https://example.invalid/", None),
                         {"expected": "https://example.invalid/", "assertion": "unavailable_evidence"})

    def test_debug_log_assertion_is_missing_but_raw_debug_bytes_retained(self):
        record = {"title": "benign non-HTTP evidence assertion",
                  "rules": ["SecRuleEngine On", 'SecRule REQUEST_URI "@streq /" "id:987654,phase:1,pass"'],
                  "request": {"method": "GET", "uri": "/", "headers": {}},
                  # This KAT asserts host HTTP status, so provide it rather than
                  # relying on the runner's non-observed default.
                  "response": {"status": 200},
                  "expected": {"http_code": 200, "debug_log": "Executing operator.*REQUEST_URI",
                               "redirect_url": ""}}
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            fixture = root / "synthetic.json"
            fixture.write_text(json.dumps([record]), encoding="utf-8")
            result = subprocess.run(["python3", str(HERE / "run_batch.py"), str(root)],
                                    text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertEqual(result.returncode, 0, result.stderr)
        rows = [json.loads(line) for line in result.stdout.splitlines()]
        observed = rows[0]
        self.assertEqual(observed["status"], "observed")
        debug_bytes = base64.b64decode(observed["observation"]["debug_log_raw_base64"])
        self.assertIn(b"Executing operator", debug_bytes)
        self.assertEqual(observed["assertions"]["debug_log"]["assertion"], "matched")
        self.assertEqual(observed["assertions"]["redirect_url"],
                         {"expected": "", "actual": "", "assertion": "matched"})
        self.assertEqual(rows[-1]["summary"]["observed"], 1)

    def test_debug_log_negative_regex_is_a_predicate_mismatch(self):
        record = {"title": "debug log negative KAT", "rules": ["SecRuleEngine On",
                  'SecRule REQUEST_URI "@streq /" "id:987653,phase:1,pass"'],
                  "request": {"method": "GET", "uri": "/", "headers": {}},
                  "expected": {"debug_log": "distinctive absent marker"}}
        result = self.run_batch_record(record)
        self.assertEqual(result.returncode, 0, result.stderr)
        rows = [json.loads(line) for line in result.stdout.splitlines()]
        self.assertEqual(rows[0]["status"], "failure")
        self.assertEqual(rows[0]["assertions"]["debug_log"]["assertion"], "mismatch")

    def test_redirect_url_positive_and_negative_known_answers(self):
        base = {"title": "benign redirect URL predicate", "rules": ["SecRuleEngine On",
                'SecRule REQUEST_URI "@streq /" "id:987655,phase:1,redirect:https://example.invalid/next"'],
                "request": {"method": "GET", "uri": "/", "headers": {}}}
        base["expected"] = {"redirect_url": "https://example.invalid/next"}
        matched = self.run_batch_record(base)
        self.assertEqual(matched.returncode, 0, matched.stderr)
        self.assertEqual(json.loads(matched.stdout.splitlines()[0])["assertions"]["redirect_url"]["assertion"], "matched")
        base["expected"] = {"redirect_url": "https://example.invalid/wrong"}
        mismatch = self.run_batch_record(base)
        self.assertEqual(mismatch.returncode, 0, mismatch.stderr)
        row = json.loads(mismatch.stdout.splitlines()[0])
        self.assertEqual(row["status"], "failure")
        self.assertEqual(row["assertions"]["redirect_url"]["assertion"], "mismatch")

    def test_redirect_url_expected_absence_is_observed_negative(self):
        record = {"title": "benign no-redirect predicate", "rules": ["SecRuleEngine On",
                  'SecRule REQUEST_URI "@streq /" "id:987656,phase:1,pass"'],
                  "request": {"method": "GET", "uri": "/", "headers": {}},
                  "expected": {"redirect_url": "https://example.invalid/absent"}}
        result = self.run_batch_record(record)
        self.assertEqual(result.returncode, 0, result.stderr)
        row = json.loads(result.stdout.splitlines()[0])
        self.assertEqual(row["assertions"]["redirect_url"]["actual"], "")
        self.assertEqual(row["assertions"]["redirect_url"]["assertion"], "mismatch")

    def run_record(self, record, index="0"):
        with tempfile.NamedTemporaryFile("w", encoding="utf-8") as f:
            json.dump([record], f)
            f.flush()
            return subprocess.run(["python3", str(SCRIPT), f.name, index], text=True,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    def run_batch_record(self, record):
        with tempfile.TemporaryDirectory() as directory:
            path = pathlib.Path(directory) / "case.json"
            path.write_text(json.dumps([record]), encoding="utf-8")
            return subprocess.run(["python3", str(HERE / "run_batch.py"), directory], text=True,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    def test_known_answer_match(self):
        cases = json.loads(FIXTURE.read_text())
        result = subprocess.run(["python3", str(SCRIPT), str(FIXTURE), "1"], text=True,
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertEqual(result.returncode, 0, result.stderr)
        observed = json.loads(result.stdout)
        self.assertEqual(observed["expected_http_code"], 400)
        self.assertEqual(observed["observed_http_code"], 400)
        self.assertIn("request_headers", [stage["stage"] for stage in observed["stages"]])
        self.assertEqual([call["stage"] for call in observed["phase_calls"]],
                         ["request_headers", "request_body", "response_headers", "response_body", "logging"])
        self.assertEqual(observed["phase_calls"][1]["state"], "called")
        self.assertEqual(observed["phase_calls"][-1], {"stage": "logging", "state": "called",
                         "return_code": None, "return_code_availability": "unavailable"})

    def test_wrong_expected_status_fails(self):
        record = json.loads(FIXTURE.read_text())[1]
        record["expected"]["http_code"] = 403
        result = self.run_record(record)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(result.stderr, "")
        observed = json.loads(result.stdout)
        self.assertEqual(observed["expected_http_code"], 403)
        self.assertEqual(observed["observed_http_code"], 400)
        self.assertEqual(observed["http_assertion"], "mismatch")

    def test_actual_response_status_reaches_native_phase(self):
        record = json.loads(FIXTURE.read_text())[1]
        record["rules"] = ["SecRuleEngine On", 'SecRule RESPONSE_STATUS "@streq 201" "id:998877,phase:3,deny,status:418"']
        record["response"]["status"] = 201
        record["expected"]["http_code"] = 418
        result = self.run_record(record)
        self.assertEqual(result.returncode, 0, result.stderr)
        observed = json.loads(result.stdout)
        self.assertEqual(observed["observed_http_code"], 418)
        response_stage = next(stage for stage in observed["stages"] if stage["stage"] == "response_headers")
        self.assertTrue(response_stage["intervention"])
        self.assertEqual(response_stage["status"], 418)

    def test_malformed_response_status_fails_closed(self):
        record = json.loads(FIXTURE.read_text())[1]
        record["response"]["status"] = True
        result = self.run_record(record)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("expected integer HTTP status", result.stderr)

    def test_malformed_body_fails_closed(self):
        record = json.loads(FIXTURE.read_text())[1]
        record["request"]["body"] = "not-an-array"
        result = self.run_record(record)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("expected array of strings", result.stderr)

    def test_missing_native_runner_is_actionable(self):
        record = json.loads(FIXTURE.read_text())[1]
        with tempfile.TemporaryDirectory() as directory:
            env = os.environ.copy()
            env["MODSEC_REFERENCE_RUNNER"] = str(pathlib.Path(directory) / "missing")
            with tempfile.NamedTemporaryFile("w", encoding="utf-8") as f:
                json.dump([record], f)
                f.flush()
                result = subprocess.run(["python3", str(SCRIPT), f.name, "0"], env=env,
                                        text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("compile it first with:", result.stderr)
        self.assertNotIn("Traceback", result.stderr)


if __name__ == "__main__":
    unittest.main()

class DispositionReliabilityTests(unittest.TestCase):
    def test_every_unavailable_path_still_validates_unknown_and_malformed_keys(self):
        from run_batch import unavailable_expected_keys
        got = unavailable_expected_keys({"http_code": True, "parser_error": "[", "mystery": 3,
                                         "redirect_url": ""})
        self.assertEqual(got["http_code"]["assertion"], "malformed_input")
        self.assertEqual(got["parser_error"]["assertion"], "malformed_input")
        self.assertEqual(got["mystery"]["assertion"], "unknown_expectation")
        self.assertEqual(got["redirect_url"]["assertion"], "malformed_input")
        self.assertEqual(unavailable_expected_keys({}) , {})
        self.assertEqual(unavailable_expected_keys(None)["assertion"], "malformed_input")

    def test_parser_error_disposition_has_single_completed_outcome(self):
        completed = account_expected_keys({"parser_error": "expected"}, {})
        self.assertEqual(completed["parser_error"]["assertion"], "mismatch")
        rejected = account_expected_keys({"parser_error": "expected"},
                                         {"actual_parser_error": "expected parse failure"},
                                         load_rejected=True)
        self.assertEqual(rejected["parser_error"]["assertion"], "matched")
        invalid = account_expected_keys({"parser_error": "["},
                                        {"actual_parser_error": "failure"}, load_rejected=True)
        self.assertEqual(invalid["parser_error"]["assertion"], "malformed_input")
