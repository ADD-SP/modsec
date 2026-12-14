#!/bin/sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
TMP=$(mktemp -d "${TMPDIR:-/tmp}/juniper-reference-check.XXXXXXXX")
REPORT_DIR=${JUNIPER_REPORT_DIR:-${TMPDIR:-/tmp}/juniper-reference-report}
VERSION=$(pkg-config --modversion modsecurity)
[ "$VERSION" = "3.0.17" ] || {
    echo "expected ModSecurity 3.0.17, found $VERSION" >&2
    exit 2
}
mkdir -p "$REPORT_DIR"
trap 'rm -rf -- "$TMP"' EXIT HUP INT TERM

cd "$ROOT"
cargo run --quiet --locked -- --seed 7 --count 4 --mode foundation >"$TMP/foundation.jsonl"
cargo run --quiet --locked -- --seed 991737 --count 512 --mode mutation >"$TMP/mutation.jsonl"
cargo run --quiet --locked -- --seed 24301 --count 512 --mode combination >"$TMP/combination.jsonl"
for seed in 62912 99123 20261214; do
    cargo run --quiet --locked -- --seed "$seed" --count 1024 --mode grammar \
        >"$TMP/grammar-$seed.jsonl"
done
python3 - "$TMP" <<'PY'
import json
import pathlib
import sys

directory = pathlib.Path(sys.argv[1])
for profile in ("foundation", "mutation", "combination", "grammar"):
    files = sorted(directory.glob(f"{profile}-*.jsonl")) if profile == "grammar" else [directory / f"{profile}.jsonl"]
    for source in files:
      for index, line in enumerate(source.open()):
        case = json.loads(line)
        assert case["v"] == 1
        assert isinstance(case["id"], str) and isinstance(case["rules"], str)
        assert isinstance(case["transactions"], list)
        if profile == "mutation":
            assert case["transactions"], "mutation candidate lacks transaction context"
        if profile == "combination":
            assert len(case["transactions"]) == 1
        (directory / f"{source.stem}-{index}.rules").write_text(case["rules"])
PY

g++ -std=c++17 -Wall -Wextra -Werror \
    "$ROOT/reference-loader-check.cpp" $(pkg-config --cflags --libs modsecurity) \
    -o "$TMP/loader"
g++ -std=c++17 -Wall -Wextra -Werror \
    "$ROOT/reference-smoke.cpp" $(pkg-config --cflags --libs modsecurity) \
    -o "$TMP/smoke"
g++ -std=c++17 -Wall -Wextra -Werror \
    "$ROOT/reference-batch.cpp" $(pkg-config --cflags --libs modsecurity yajl) \
    -o "$TMP/batch"
g++ -std=c++17 -Wall -Wextra -Werror \
    "$ROOT/stateful-pairing.cpp" $(pkg-config --cflags --libs modsecurity) \
    -o "$TMP/stateful-pairing"
"$TMP/stateful-pairing" >"$TMP/stateful-pairing.out"
grep -q '^same-ip transaction 1 typed RuleMessage IDs: 810001 810002$' "$TMP/stateful-pairing.out"
grep -q '^same-ip transaction 2 typed RuleMessage IDs: 810001 810002 810003$' "$TMP/stateful-pairing.out"
grep -q '^different-ip negative control typed RuleMessage IDs: 810002$' "$TMP/stateful-pairing.out"
grep -q '^fresh-engine isolation typed RuleMessage IDs: 810001 810002$' "$TMP/stateful-pairing.out"

# Exercise actual seeded stateful CLI shards through one persistent reference
# batch process. Distinctness excludes case/rule IDs and unrelated URI salt.
for seed in 73191 84203; do
    cargo run --quiet --locked -- --seed "$seed" --count 12 --mode stateful >"$TMP/stateful-$seed.jsonl"
done
python3 - "$TMP" <<'PYSTATE'
import json, pathlib, re, sys
p=pathlib.Path(sys.argv[1]); signatures=[]; by_seed={}
for seed in (73191,84203):
    rows=[json.loads(x) for x in open(p/f"stateful-{seed}.jsonl")]
    assert len(rows)==12 and all(len(c['transactions'])==2 for c in rows)
    assert all(all('expected_callback_rule_ids' in t for t in c['transactions']) for c in rows)
    for c in rows:
        rule_lines=[x for x in c['rules'].splitlines() if x.startswith('SecRule ')]
        # Semantic signature deliberately excludes IDs, URI salt and case ID.
        signatures.append((rule_lines[0].split('"')[1],rule_lines[1].split('"')[1],
                           c['transactions'][0]['client_ip'],c['transactions'][0]['method']))
    by_seed[seed]=rows
assert len(set(signatures)) >= 4, 'stateful semantic conditions did not vary'
different=0
for ordinal, (a,b) in enumerate(zip(by_seed[73191],by_seed[84203])):
    def semantic(c):
        rules=re.sub(r'id:\d+,', 'id:ID,', c['rules'])
        rules=re.sub(r'counter_[0-9a-f]+', 'counter_KEY', rules)
        tx=[{k:v for k,v in t.items() if k not in ('uri','expected_callback_rule_ids')}
            for t in c['transactions']]
        return rules,tx
    different += semantic(a) != semantic(b)
assert different >= 6, f'insufficient same-ordinal semantic diversity across seeds: {different}/12'
PYSTATE
cat "$TMP"/stateful-*.jsonl >"$TMP/stateful.jsonl"
"$TMP/batch" "$TMP/stateful.jsonl" >"$TMP/stateful-observed.jsonl" 2>"$TMP/stateful-summary"
python3 - "$TMP/stateful-observed.jsonl" <<'PYEXPECT'
import json,sys
rows=[json.loads(x) for x in open(sys.argv[1])]
assert len(rows)==24
assert all(r['load']=='accepted' and r['case_expectation']=='checked-pass' for r in rows)
for r in rows:
    txs=r['transactions']; assert len(txs)==2
    assert [t['expectation'] for t in txs]==['checked-pass','checked-pass']
    assert txs[0]['rule_ids'] and txs[1]['rule_ids']
    ids0=[x['id'] for x in txs[0]['rule_ids']]; ids1=[x['id'] for x in txs[1]['rule_ids']]
    assert len(ids1)==len(ids0)+1, (ids0,ids1)
    assert ids1[:2]==ids0[:2] and ids1[-1]==ids0[-1]
PYEXPECT

# Case aggregation must fail closed across ordered transactions: one failed
# expectation dominates passes, while an unobserved transaction blocks pass.
cat >"$TMP/case-aggregation.jsonl" <<'JSONL'
{"v":1,"id":"pass-fail-unobserved","rules":"SecRule REQUEST_URI \"@contains hit\" \"id:990001,phase:1,pass,log\"","transactions":[{"uri":"/hit","expected_rule_ids":[990001]},{"uri":"/hit","expected_rule_ids":[]},{"uri":"/miss"}]}
{"v":1,"id":"pass-unobserved","rules":"SecRule REQUEST_URI \"@contains hit\" \"id:990002,phase:1,pass,log\"","transactions":[{"uri":"/hit","expected_rule_ids":[990002]},{"uri":"/miss"}]}
JSONL
set +e
"$TMP/batch" "$TMP/case-aggregation.jsonl" >"$TMP/case-aggregation.out" 2>"$TMP/case-aggregation.err"
aggregation_status=$?
set -e
test "$aggregation_status" -eq 1
python3 - "$TMP/case-aggregation.out" <<'PYAGG'
import json, sys
rows = [json.loads(line) for line in open(sys.argv[1])]
assert [row["case_expectation"] for row in rows] == ["checked-fail", "observed-only, no expected field"]
assert [tx["expectation"] for tx in rows[0]["transactions"]] == ["checked-pass", "checked-fail", "observed-only, no expected field"]
assert [tx["expectation"] for tx in rows[1]["transactions"]] == ["checked-pass", "observed-only, no expected field"]
PYAGG


"$TMP/loader" "$TMP"/mutation-*.rules >"$TMP/mutation.tsv" 2>"$TMP/mutation.summary"
cat "$TMP/mutation.summary"
grep -qx 'accepted=342 rejected=170 total=512' "$TMP/mutation.summary"
python3 - "$TMP" <<'PY'
import json
import pathlib
import sys

directory = pathlib.Path(sys.argv[1])
results = {}
for row in (directory / "mutation.tsv").read_text().splitlines():
    filename, result = row.split("\t")
    results[int(pathlib.Path(filename).stem.rsplit("-", 1)[1])] = result
for index, line in enumerate((directory / "mutation.jsonl").open()):
    rules = json.loads(line)["rules"]
    result = results[index]
    if "@rx [" in rules or "invalidAction" in rules:
        assert result == "rejected", f"malformed mutation {index} was {result}"
    elif index % 8 not in (0, 1) and index % 9 != 8:
        assert result == "accepted", f"valid node mutation {index} was {result}"
PY
"$TMP/loader" "$TMP"/combination-*.rules >"$TMP/combination.tsv" 2>"$TMP/combination.summary"
grep -qx 'accepted=512 rejected=0 total=512' "$TMP/combination.summary"
for seed in 62912 99123 20261214; do
    "$TMP/loader" "$TMP"/grammar-"$seed"-*.rules >"$TMP/grammar-$seed.tsv" 2>"$TMP/grammar-$seed.summary"
    grep -qx 'accepted=1024 rejected=0 total=1024' "$TMP/grammar-$seed.summary"
done
# Batch execution also validates exact record count and accepted load outcomes.
for seed in 62912 99123 20261214; do
    "$TMP/batch" "$TMP/grammar-$seed.jsonl" >"$TMP/grammar-$seed-batch.jsonl" 2>"$TMP/grammar-$seed-batch.summary" || test "$?" -eq 3
    test "$(wc -l <"$TMP/grammar-$seed-batch.jsonl")" -eq 1024
    test "$(grep -c '"load":"accepted"' "$TMP/grammar-$seed-batch.jsonl")" -eq 1024
    grep -qx 'checked=0 observed_only=1024 mismatched=0 total=1024' "$TMP/grammar-$seed-batch.summary"
done
set +e
"$TMP/batch" "$TMP/combination.jsonl" >"$TMP/combination-observed.jsonl" 2>"$TMP/combination-observed.summary"
combination_status=$?
set -e
test "$(wc -l <"$TMP/combination-observed.jsonl")" -eq 512
grep -q '"load":"accepted"' "$TMP/combination-observed.jsonl"
# Combination expectations are diagnostic metadata, not a pinned pass quota.
# Require every row to expose observed callback/audit IDs and compare paired
# variants by their semantic rule IDs, never by case IDs or assumed firing.
python3 - "$TMP/combination.jsonl" "$TMP/combination-observed.jsonl" "$REPORT_DIR" <<'PYCOMBO'
import json, pathlib, re, sys
generated = [json.loads(x) for x in open(sys.argv[1])]
# Batch observations preserve the input record and expectation; use the
# generated stream as the authoritative source for rule text and paired input.
observed=[json.loads(x) for x in open(sys.argv[2])]
assert len(observed)==512 and all(r["load"]=="accepted" for r in observed)
classes={}
features={}
report=[]
for case,row in zip(generated, observed):
    tx=row["transactions"][0]
    callback=[x["id"] for x in tx["rule_ids"]]
    audit=tx["audit_rule_ids"]
    # Do not require callback and audit sets to coincide: disruptive rules
    # may stop phase execution while still producing an audit message.
    assert isinstance(callback,list) and isinstance(audit,list)
    rule=next((line for line in case["rules"].splitlines() if line.startswith("SecRule ")), "")
    var=rule.split()[1] if rule else "unknown"
    op=re.search(r'"(@[^ ]+)',rule)
    trans=re.search(r'transform(?:ation)?=([^,\"]+)|(?:^|,)t:([^,\"]+)',rule)
    action=re.search(r'"[^\"]*"\s*$',rule)
    expected=case["transactions"][0]
    cls=tx["expectation"]
    key="|".join([var,op.group(1) if op else "unknown", (trans.group(1) or trans.group(2)) if trans else "none", "deny" if action and "deny" in action.group(0) else "non-disruptive"])
    classes[cls]=classes.get(cls,0)+1
    features.setdefault(key,{"total":0,"pass":0,"fail":0})["total"]+=1
    features[key]["pass" if cls=="checked-pass" else "fail"]+=1
    report.append({"id":case["id"],"rules":case["rules"],"expected":expected,"observed":{"callback_rule_ids":callback,"audit_rule_ids":audit,"expectation":cls,"intervention":tx.get("intervention")},"features":{"variable":var,"operator":op.group(1) if op else None,"transformation":(trans.group(1) or trans.group(2)) if trans else None,"rule":rule}})
pathlib.Path(sys.argv[3],"combination-cases.jsonl").write_text("".join(json.dumps(x,sort_keys=True)+"\n" for x in report))
pathlib.Path(sys.argv[3],"combination-classification.json").write_text(json.dumps({"counts":classes,"by_rule_features":features},indent=2,sort_keys=True)+"\n")
print("combination expectations:",classes,"; durable per-case report:",pathlib.Path(sys.argv[3],"combination-cases.jsonl"))
if classes != {"checked-pass": 512}:
    raise SystemExit("combination classification is not exactly 512 checked-pass")
PYCOMBO
test "$combination_status" -eq 0
# Exercise the documented RuleMessage callback with exact positive/near-miss
# expectations across request/response collections and ordered transactions.
cat >"$TMP/assertions.jsonl" <<'JSONL'
{"v":1,"id":"assertion-profile","rules":"SecRuleEngine On\nSecResponseBodyAccess On\nSecRule REQUEST_COOKIES:session \"@streq abc123\" \"id:710001,phase:1,pass,log\"\nSecRule ARGS_GET:x \"@streq hit\" \"id:710002,phase:1,pass,log\"\nSecRule REQUEST_HEADERS:X-Probe \"@streq yes\" \"id:710003,phase:1,pass,log\"\nSecRule REQUEST_BODY \"@contains body-hit\" \"id:710004,phase:2,pass,log\"\nSecRule RESPONSE_HEADERS:Content-Type \"@contains text/plain\" \"id:710005,phase:3,pass,log\"\nSecRule TX.juniper \"@streq kept\" \"id:710006,phase:1,pass,log\"\nSecRule TX.juniper \"@streq kept\" \"id:710007,phase:1,pass,nolog,setvar:tx.juniper=done\"\n","transactions":[{"method":"GET","uri":"/p?x=hit","request_headers":[["Cookie","session=abc123"],["X-Probe","yes"]],"request_body":["body-hit"],"response_headers":[["Content-Type","text/plain"]],"status":200,"expected_rule_ids":[710001,710002,710003,710004,710005]},{"method":"GET","uri":"/p?x=miss","request_headers":[["Cookie","session=wrong"],["X-Probe","no"]],"request_body":["no"],"response_headers":[["Content-Type","application/json"]],"status":200,"expected_rule_ids":[]}]}
JSONL
"$TMP/batch" "$TMP/assertions.jsonl" >"$TMP/assertions.tsv"
grep -q '"expectation":"checked-pass"' "$TMP/assertions.tsv"
grep -q '"id":710005' "$TMP/assertions.tsv"
python3 - "$TMP/assertions.tsv" <<'PY'
import json, sys
row = json.loads(open(sys.argv[1]).readline())
assert len(row["transactions"]) == 2
for tx in row["transactions"]:
    assert isinstance(tx["audit"], dict)
    assert "transaction" in tx["audit"]
PY
# The separate audit ID output must include a disruptive rule actually
# represented in the structured audit messages, not a callback-only witness.
"$TMP/batch" "$TMP/foundation.jsonl" >"$TMP/foundation-observed.jsonl" 2>/dev/null || test "$?" -eq 3
python3 - "$TMP/foundation-observed.jsonl" <<'PY'
import json, sys
rows=[json.loads(line) for line in open(sys.argv[1])]
found=False
for row in rows:
  for tx in row["transactions"]:
    ids=tx["audit_rule_ids"]
    messages=tx["audit"].get("transaction",{}).get("messages",[])
    structured=[]
    for message in messages:
        rid=message.get("details",{}).get("ruleId")
        if isinstance(rid,int) or (isinstance(rid,str) and rid.isdecimal()):
          structured.append(int(rid))
    assert ids == structured
    # The final intervention is consumed by the host when it is queried.
    # A disruptive action is therefore evidenced at the stage where it was
    # raised, not by the final summary field.
    witnessed = any((stage.get("intervention") or {}).get("status") == 418
                    and (stage.get("intervention") or {}).get("disruptive")
                    for stage in tx.get("stages", []))
    if witnessed:
      assert 1100001 in ids, "418 deny absent from audit rule IDs"
      found=True
assert found, "no disruptive rule ID observed in structured H JSON audit messages"
PY
# Missing expectations are explicitly observed-only (never a pass), malformed
# assertions are rejected, and a validly typed mismatch increments failures.
printf '%s\n' '{"v":1,"id":"missing","rules":"SecRule REQUEST_METHOD \"@streq GET\" \"id:720001,phase:1,pass,log\"","transactions":[{}]}' >"$TMP/missing.jsonl"
if "$TMP/batch" "$TMP/missing.jsonl" >"$TMP/missing.out" 2>"$TMP/missing.err"; then exit 1; else test "$?" -eq 3; fi
grep -q 'observed-only, no expected field' "$TMP/missing.out"
grep -qx 'checked=0 observed_only=1 mismatched=0 total=1' "$TMP/missing.err"
printf '%s\n' '{"v":1,"id":"malformed","rules":"","transactions":[{"expected_rule_ids":"bad"}]}' >"$TMP/malformed.jsonl"
if "$TMP/batch" "$TMP/malformed.jsonl" >"$TMP/malformed.out" 2>"$TMP/malformed.err"; then exit 1; else test "$?" -eq 2; fi
printf '%s\n' '{"v":1,"id":"mismatch","rules":"SecRule REQUEST_METHOD \"@streq GET\" \"id:720001,phase:1,pass,log\"","transactions":[{"expected_rule_ids":[999]}]}' >"$TMP/mismatch.jsonl"
if "$TMP/batch" "$TMP/mismatch.jsonl" >"$TMP/mismatch.out" 2>"$TMP/mismatch.err"; then exit 1; else test "$?" -eq 1; fi
grep -qx 'checked=0 observed_only=0 mismatched=1 total=1' "$TMP/mismatch.err"
# A deny is a positive witness even when it terminates execution; independently
# assert the callback and structured audit IDs, then reject deliberately wrong IDs.
cat >"$TMP/denied-witness.jsonl" <<'JSONL'
{"v":1,"id":"denied-witness","rules":"SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:720101,phase:1,deny,status:418,log\"","transactions":[{"method":"GET","expected_callback_rule_ids":[],"expected_audit_rule_ids":[720101],"expected_intervention_status":418}]}
JSONL
"$TMP/batch" "$TMP/denied-witness.jsonl" >"$TMP/denied-witness.out"
grep -q '"expectation":"checked-pass"' "$TMP/denied-witness.out"
cat >"$TMP/wrong-ids.jsonl" <<'JSONL'
{"v":1,"id":"wrong-ids","rules":"SecRule REQUEST_METHOD \"@streq GET\" \"id:720102,phase:1,deny,status:418,log\"","transactions":[{"method":"GET","expected_callback_rule_ids":[999],"expected_audit_rule_ids":[998]}]}
JSONL
if "$TMP/batch" "$TMP/wrong-ids.jsonl" >"$TMP/wrong-ids.out" 2>"$TMP/wrong-ids.err"; then exit 1; else test "$?" -eq 1; fi
grep -q '"expectation":"checked-fail"' "$TMP/wrong-ids.out"
