#!/bin/sh
set -eu
if [ "$#" -ne 1 ]; then
    echo 'usage: selftest.sh ENGINE_WORKSPACE' >&2
    exit 2
fi
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
rules="$tmp/rules.conf"
exe="$tmp/candidate-observer"
cat >"$rules" <<'RULES'
SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:41,phase:1,pass,log,msg:'post'"
SecRule REQUEST_PROTOCOL "@streq HTTP/1.1" "id:42,phase:1,pass,log,msg:'request protocol'"
SecRule RESPONSE_PROTOCOL "@streq HTTP/1.1" "id:43,phase:3,pass,log,msg:'response protocol'"
RULES
"$root/candidate-observer/build.sh" "$1" "$exe"
python3 - "$exe" "$rules" <<'PY'
import json
import subprocess
import sys

exe, rules = sys.argv[1:]
rule_text = open(rules, encoding="utf-8").read()
def transaction(method):
    return {"client_ip":"127.0.0.1", "server_ip":"127.0.0.1", "method":method,
            "uri":"/", "version":"1.1", "protocol":"http", "request_body":[],
            "response_body":[], "request_headers":[], "response_headers":[],
            "client_port":1234, "server_port":80, "status":200, "wait_ms":0}
def scenario(identity, methods):
    return {"v":1, "id":identity, "rules":rule_text, "probes":[],
            "transactions":[transaction(method) for method in methods]}

unsupported = scenario("unsupported-wait", ["POST"])
unsupported["transactions"][0]["wait_ms"] = 7
rows = [json.dumps(scenario("batch-A", ["POST", "GET"])),
        json.dumps(unsupported),
        '{"v":1,"id":"broken",',
        json.dumps(scenario("batch-B", ["POST"]))]
proc = subprocess.run([exe, rules], input="\n".join(rows)+"\n", text=True,
                      capture_output=True, check=True)
assert not proc.stderr, proc.stderr
out = [json.loads(line) for line in proc.stdout.splitlines()]
assert len(out) == 4, len(out)
first, unsupported, malformed, fresh = out
assert unsupported["id"] == "unsupported-wait"
assert unsupported["load"]["status"] == "unsupported"
assert unsupported["transaction_count"] == 0 and unsupported["transactions"] == []
assert first["id"] == "batch-A" and first["load"]["status"] == "accepted"
assert first["transaction_count"] == 2 and len(first["transactions"]) == 2
assert [x["ordinal"] for x in first["transactions"]] == [0, 1]
assert [x["stage_id"] for x in first["transactions"]] == ["batch-A#0:derived", "batch-A#1:derived"]
assert all(x["stage_id_provenance"].startswith("derived") for x in first["transactions"])
assert len(first["transactions"][0]["server_logs"]) == 3
messages = {x["message"] for x in first["transactions"][0]["server_logs"]}
assert {"post", "request protocol", "response protocol"} <= messages
assert {x["message"] for x in first["transactions"][1]["server_logs"]} == {"request protocol", "response protocol"}
assert malformed["id"] is None and malformed["input_line"] == 3
assert malformed["load"]["outcome"] == "invalid_json"
assert malformed["load"]["detail"]["kind"] == "json_syntax"
assert malformed["transaction_count"] == 0 and malformed["transactions"] == []
assert malformed["observer_status"] == "not_processed"
assert fresh["id"] == "batch-B" and fresh["load"]["status"] == "accepted"
assert fresh["transaction_count"] == 1
assert fresh["transactions"][0]["stage_id"] == "batch-B#0:derived"
assert len(fresh["transactions"][0]["server_logs"]) == 3
print(proc.stdout, end="")
print("CLI selftest passed: 4 JSONL rows; accepted/unsupported batch results, identities/counts, derived stages, syntax error metadata, zero malformed-row executions, and scenario isolation asserted.")
PY
