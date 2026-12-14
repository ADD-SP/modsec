#!/bin/sh
# Offline author regression: execute the source-built candidate and public-API
# reference through opal-diff on one persistent, fixed synthetic JSONL stream.
set -eu
HERE=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
: "${OPAL_ENGINE_SOURCE:?set OPAL_ENGINE_SOURCE to the authorized engine checkout}"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM

cargo build --manifest-path "$HERE/Cargo.toml" --release --locked
"$HERE/build-candidate.sh" "$TMP/candidate"
g++ -std=c++17 -O2 -Wall -Wextra -Werror "$HERE/reference.cpp" -o "$TMP/reference" \
  $(pkg-config --cflags --libs modsecurity) -lyajl -Wl,-rpath,/usr/local/lib
linked=$(ldd "$TMP/reference" | awk '/libmodsecurity.so/{print $3}')
test "$linked" = /usr/local/lib/libmodsecurity.so.3

cat >"$TMP/cases.jsonl" <<'EOF'
{"v":1,"id":"color-path","rules":"SecRuleEngine On\nSecRule REQUEST_URI \"@streq /blue/item\" \"id:9101,phase:1,pass,log,msg:'blue path'\"","transactions":[{"uri":"/blue/item"},{"uri":"/red/item"}]}
{"v":1,"id":"genuine-syntax-rejection","rules":"SecRule REQUEST_URI \"@streq /x\" \"id:9102,phase:1,pass,not-an-action\"","transactions":[{"uri":"/x"}]}
{"v":1,"id":"status-marker","rules":"SecRuleEngine On\nSecRule REQUEST_URI \"@streq /deny\" \"id:9103,phase:1,pass,status:403,setvar:tx.marker=seen,log,msg:'blocked'\"","transactions":[{"uri":"/deny"}],"probes":["TX:marker"]}
{"v":1,"id":"phase1-early-deny","rules":"SecRuleEngine On\nSecRule REQUEST_URI \"@streq /stop\" \"id:9104,phase:1,deny,status:403,setvar:tx.marker=denied,log,msg:'early stop'\"","transactions":[{"uri":"/stop"}],"probes":["TX:marker"]}
EOF
"$HERE/target/release/opal-diff" "$TMP/candidate" "$TMP/reference" \
  <"$TMP/cases.jsonl" >"$TMP/results.jsonl"
# Keep the exact inputs and adapter observations as a local reproducible result.
cp "$TMP/results.jsonl" "$HERE/evidence/live-candidate-paired.jsonl"
python3 - "$TMP/cases.jsonl" "$TMP/results.jsonl" <<'PY'
import json, sys
cases = [json.loads(line) for line in open(sys.argv[1])]
results = [json.loads(line) for line in open(sys.argv[2])]
assert len(cases) == len(results) == 4
for case, result in zip(cases, results, strict=True):
    assert result['input'] == case, case['id']
    assert result['id'] == case['id'], case['id']
    assert result['status'] != 'execution_error', result
    assert result['actual_raw'] is not None and result['reference_raw'] is not None, result
assert results[0]['status'] in ('different', 'equal'), results[0]
assert results[1]['status'] in ('different', 'inconclusive'), results[1]
assert results[2]['status'] in ('different', 'equal'), results[2]
assert results[3]['status'] in ('different', 'equal'), results[3]
assert results[1]['actual_raw']['accepted'] is False
assert results[1]['reference_raw']['accepted'] is False
for result in (results[0], results[2]):
    for side in ('actual_raw', 'reference_raw'):
        for transaction in result[side]['transactions']:
            assert transaction['phase_ids'] == list(range(1, len(transaction['phase_ids']) + 1))
            assert transaction['returns']
marker = results[2]
for side in ('actual_raw', 'reference_raw'):
    tx = marker[side]['transactions'][0]
    assert tx['probes'][2]['TX:marker'] == ['seen']
    assert tx['probe_phase_ids'] == list(range(1, 7))
assert marker['actual_raw']['transactions'][0]['probes'] == marker['reference_raw']['transactions'][0]['probes']
assert results[2]['input']['rules'] == cases[2]['rules']
stop = results[3]
for side in ('actual_raw', 'reference_raw'):
    tx = stop[side]['transactions'][0]
    assert tx['phase_ids'] == [1, 2, 3, 7], (side, tx)
    assert tx['probe_phase_ids'] == [1, 2, 3], (side, tx)
    assert len(tx['returns']) == 4
    assert tx['intervention'] is not None, (side, tx)
    assert tx['probes'][0]['TX:marker'] == []
    assert tx['probes'][1]['TX:marker'] == []
    assert tx['probes'][2]['TX:marker'] == ['denied']
assert stop['actual_raw']['transactions'][0]['intervention']['status'] == 403
assert stop['reference_raw']['transactions'][0]['intervention']['status'] == 403
print('live candidate/reference batch completed; statuses:', ', '.join(r['status'] for r in results))
PY
