#!/bin/sh
# End-to-end harness plumbing with genuine v3.0.17 reference and deliberately
# divergent synthetic candidate. This does not test candidate engine behavior.
set -eu
cd "$(dirname "$0")/.."
g++ -std=c++17 -O2 -Wall -Wextra -Werror reference.cpp -o /tmp/opal-reference-test \
  $(pkg-config --cflags --libs modsecurity) -lyajl -Wl,-rpath,/usr/local/lib
version=$(ldd /tmp/opal-reference-test | awk '/libmodsecurity.so/{print $3}')
test "$version" = /usr/local/lib/libmodsecurity.so.3
printf '%s\n' '{"v":1,"id":"opaque","rules":"SecRuleEngine On\nSecRule REQUEST_URI \"@streq /a\" \"id:1,phase:1,pass,setvar:tx.foo=bar\"","transactions":[{"uri":"/a"},{"uri":"/b"}],"probes":["TX:foo"]}' |
  cargo run --quiet --bin opal-diff -- tests/mock-candidate.py /tmp/opal-reference-test > /tmp/opal-live.jsonl
python3 - <<'PY'
import json
r=json.loads(open('/tmp/opal-live.jsonl').readline())
assert r['status']=='different',r
assert r['reference_raw']['version']=='ModSecurity v3.0.17 (Linux)',r
assert '/transactions/0/logs/0' in r['category'],r
assert r['reference_raw']['transactions'][0]['probes'][2]['TX:foo']==['bar'],r
assert r['reference_raw']['transactions'][1]['probes'][2]['TX:foo']==[],r
assert r['minimized_input']['transactions']==[{'uri':'/a'},{'uri':'/b'}],r
print('live reference + synthetic divergence plumbing passed; discrepancy retained')
PY
