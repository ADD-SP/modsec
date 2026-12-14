#!/usr/bin/env python3
"""Run one original ModSecurity regression JSON record through the native API probe."""
import json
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
    frame += text(request["method"], "method") + text(request["uri"], "URI") + text("HTTP/1.1", "protocol")
    frame += str(len(headers)) + "\n"
    for name, value in headers.items():
        frame += text(name, "header name") + text(value, "header value")
    frame += str(len(body)) + "\n" + "".join(text(part, "request body chunk") for part in body)
    result = subprocess.run(["/tmp/ms-reference-runner"], input=frame.encode("ascii"),
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
    if result.returncode:
        sys.stderr.buffer.write(result.stderr)
        return result.returncode
    observed = int(result.stdout.decode("ascii").strip())
    expected = case.get("expected", {}).get("http_code")
    if expected is not None and observed != expected:
        fail(f"{case.get('title')}: expected HTTP {expected}, observed {observed}")
    print(f"{case.get('title')}: HTTP {observed} matches fixture expectation")
    return 0


if __name__ == "__main__":
    sys.exit(main())
