#!/usr/bin/env python3
"""Run one original ModSecurity regression JSON record through the native API probe."""
import json
import base64
import os
import pathlib
import re
import subprocess
import sys


def fail(message):
    raise SystemExit(message)


def text(value, where):
    if not isinstance(value, str):
        fail(f"unsupported {where}: expected a JSON string")
    return value.encode("utf-8").hex() + "\n"


def main():
    if len(sys.argv) != 3:
        fail("usage: run_fixture.py FIXTURE.json RECORD_INDEX")
    with open(sys.argv[1], "rb") as source:
        cases = json.load(source)
    try:
        case = cases[int(sys.argv[2])]
    except (ValueError, IndexError):
        fail("invalid record index")
    request = case["request"]
    body = request.get("body")
    if body is None:
        body = []
    if not isinstance(body, list) or not all(isinstance(part, str) for part in body):
        fail("unsupported request body representation (expected array of strings)")
    headers = request["headers"]
    if not isinstance(headers, dict):
        fail("unsupported request headers representation")
    rules = case["rules"]
    if not isinstance(rules, list):
        fail("unsupported rules representation")
    frame = str(len(rules)) + "\n"
    frame += "".join(text(rule, "rule") for rule in rules)
    version = request.get("http_version", "1.1")
    if not isinstance(version, str):
        fail("unsupported request http_version (expected string)")
    client = case.get("client", {})
    server = case.get("server", {})
    if not isinstance(client, dict) or not isinstance(server, dict):
        fail("unsupported client/server connection representation")
    client_ip, client_port = client.get("ip", ""), client.get("port", 0)
    server_ip, server_port = server.get("ip", ""), server.get("port", 0)
    for label, address in (("client.ip", client_ip), ("server.ip", server_ip)):
        if not isinstance(address, str):
            fail(f"unsupported {label} (expected string)")
    for label, port in (("client.port", client_port), ("server.port", server_port)):
        if not isinstance(port, int) or isinstance(port, bool):
            fail(f"unsupported {label} (expected integer)")
    frame += text(request["method"], "method") + text(request["uri"], "URI") + text(version, "protocol version")
    frame += text(client_ip, "client address") + str(client_port) + "\n"
    frame += text(server_ip, "server address") + str(server_port) + "\n"
    frame += str(len(headers)) + "\n"
    for name, value in headers.items():
        frame += text(name, "header name") + text(value, "header value")
    frame += str(len(body)) + "\n" + "".join(text(part, "request body chunk") for part in body)
    response = case.get("response", {})
    if not isinstance(response, dict):
        fail("unsupported response representation")
    response_headers = response.get("headers", {})
    if not isinstance(response_headers, dict) or not all(isinstance(k, str) and isinstance(v, str) for k, v in response_headers.items()):
        fail("unsupported response headers representation")
    response_body = response.get("body", [])
    if not isinstance(response_body, list) or not all(isinstance(part, str) for part in response_body):
        fail("unsupported response body representation (expected array of strings)")
    response_status_supplied = "status" in response
    response_status = response.get("status", 200)
    if not isinstance(response_status, int) or isinstance(response_status, bool) or not 100 <= response_status <= 999:
        fail("unsupported response status (expected integer HTTP status)")
    frame += str(response_status) + "\n"
    frame += str(len(response_headers)) + "\n"
    for name, value in response_headers.items():
        frame += text(name, "response header name") + text(value, "response header value")
    frame += str(len(response_body)) + "\n" + "".join(text(part, "response body chunk") for part in response_body)
    runner = pathlib.Path(os.environ.get("MODSEC_REFERENCE_RUNNER", "/tmp/ms-reference-runner"))
    if not runner.is_file():
        fail(f"native reference runner not found: {runner}; compile it first with: "
             "g++ -std=c++17 verification/reference-regression/smoke.cpp "
             "$(pkg-config --cflags --libs modsecurity) -o /tmp/ms-reference-runner")
    # The upstream test-suite.sh changes to the source's test/ directory before
    # invoking regression_tests. Inline fixture rules therefore resolve paths
    # from test/, not from the JSON file's directory. Accept only the pinned
    # local corpus layout; never guess a fallback directory.
    fixture = pathlib.Path(sys.argv[1]).resolve()
    if (fixture.parent.name == "regression" and
            fixture.parent.parent.name == "test-cases" and
            fixture.parent.parent.parent.name == "test"):
        upstream_test_cwd = fixture.parent.parent.parent
    else:
        http_assertion = None
        # Unit tests use isolated synthetic fixtures; their explicit temporary
        # directory is their working directory, not a guessed source location.
        upstream_test_cwd = fixture.parent
    result = subprocess.run([str(runner)], input=frame.encode("ascii"),
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False,
                            cwd=upstream_test_cwd)
    if result.returncode:
        sys.stderr.buffer.write(result.stderr)
        return result.returncode
    try:
        observations = []
        logs = []
        server_logs = []
        debug_logs = []
        phase_calls = []
        for line in result.stdout.decode("utf-8").splitlines():
            if line.startswith("phase_call\t"):
                fields = line.split("\t")
                if len(fields) != 5:
                    raise ValueError("invalid phase call field count")
                _, name, state, rc, availability = fields
                if state not in {"called", "omitted"} or availability not in {"available", "unavailable"}:
                    raise ValueError("invalid phase call state")
                phase_calls.append({"stage": name, "state": state,
                                    "return_code": int(rc) if rc else None,
                                    "return_code_availability": availability})
                continue
            if line.startswith("server_log\t"):
                server_logs.append(bytes.fromhex(line.split("\t", 1)[1]))
                continue
            if line.startswith("debug_log\t"):
                debug_logs.append(bytes.fromhex(line.split("\t", 1)[1]))
                continue
            if line.startswith("log\t"):
                _, rule_id, phase, disruptive, message = line.split("\t", 4)
                logs.append({"rule_id": int(rule_id), "phase": int(phase),
                             "disruptive": bool(int(disruptive)),
                             "message": bytes.fromhex(message).decode("utf-8")})
                continue
            fields = line.split("\t", 4)
            # The native tab-delimited record has an optional trailing URL.
            # An empty URL is serialized as a final tab followed by newline;
            # splitlines() removes that delimiter's newline, leaving four
            # fields. Accept precisely that encoding, not arbitrary truncation.
            if len(fields) == 4:
                stage, rc, intervention, status = fields
                url = ""
            elif len(fields) == 5:
                stage, rc, intervention, status, url = fields
            else:
                raise ValueError("invalid stage field count")
            if stage not in {"request_headers", "request_body", "response_headers", "response_body"}:
                raise ValueError("invalid stage name")
            observations.append({"stage": stage, "return_code": int(rc), "intervention": bool(int(intervention)),
                                 "status": int(status), "url": url, "disruptive": bool(int(intervention))})
    except (UnicodeDecodeError, ValueError):
        fail("reference runner returned malformed stage observations")
    if not observations:
        fail("reference runner returned no stage observations")
    expected_calls = ["request_headers", "request_body", "response_headers", "response_body", "logging"]
    if [item["stage"] for item in phase_calls] != expected_calls:
        fail("reference runner returned malformed or unordered phase-call ledger")
    expected_phase_contract = {
        "request_headers": ("called", "available"),
        "request_body": None,  # The host may omit this call entirely.
        "response_headers": ("called", "available"),
        "response_body": ("called", "available"),
        "logging": ("called", "unavailable"),  # Native API returns void.
    }
    invalid_phase_record = False
    for item in phase_calls:
        contract = expected_phase_contract[item["stage"]]
        state, availability = item["state"], item["return_code_availability"]
        if item["stage"] == "request_body":
            expected_contract = (("omitted", "unavailable") if state == "omitted"
                                 else ("called", "available"))
        else:
            expected_contract = contract
        if (state, availability) != expected_contract:
            invalid_phase_record = True
        if ((availability == "available") != (item["return_code"] is not None)
                or (item["return_code"] is not None
                    and (not isinstance(item["return_code"], int)
                         or isinstance(item["return_code"], bool)))):
            invalid_phase_record = True
    if invalid_phase_record:
        fail("reference runner returned inconsistent phase-call availability")
    expected = case.get("expected", {}).get("http_code")
    if expected is not None:
        if not isinstance(expected, int) or isinstance(expected, bool):
            fail("unsupported fixture expected.http_code (expected integer)")
    interventions = [item for item in observations if item["intervention"]]
    if interventions:
        observed = interventions[-1]["status"]
        status_source = "public_intervention"
    elif response_status_supplied:
        observed = response_status
        status_source = "supplied_host_status"
    else:
        observed = None
        status_source = "unavailable_host_status"
    # Keep the original native records untouched; this normalized observation
    # identifies its source and never fabricates a 200 on an absent intervention.
    actual_http = {"status": observed, "source": status_source,
                   "host_status": response_status if response_status_supplied else None,
                   "harness_default_status": None if response_status_supplied else response_status}
    http_assertion = None
    if expected is not None:
        if not isinstance(expected, int) or isinstance(expected, bool):
            fail("unsupported fixture expected.http_code (expected integer)")
        http_assertion = "unavailable_evidence" if observed is None else (
            "matched" if observed == expected else "mismatch")
    print(json.dumps({"title": case.get("title"), "expected_http_code": expected,
                          "observed_http_code": observed, "http_status_observation": actual_http,
                          "stages": observations, "phase_calls": phase_calls,
                          "http_assertion": http_assertion,
                          "rule_messages": logs,
                          "server_log_raw_base64": base64.b64encode(b"".join(server_logs)).decode("ascii"),
                          "debug_log_raw_base64": base64.b64encode(b"".join(debug_logs)).decode("ascii")}, sort_keys=True))
    return 0 if http_assertion in (None, "matched") else 1


if __name__ == "__main__":
    sys.exit(main())
