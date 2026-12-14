#!/bin/sh
set -eu
: "${OPAL_CANDIDATE:?set OPAL_CANDIDATE to separately built candidate adapter}"
: "${OPAL_REFERENCE:?set OPAL_REFERENCE to built reference adapter}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cat >"$tmp/cases" <<'JSONL'
{"v":1,"id":"opaque","rules":"","transactions":[]}
{"v":1,"id":"opaque","rules":"SecRuleEngine On\n","transactions":[{"request_headers":[["X-D","1"],["X-D","2"]],"request_body":[[65,0],[255,66]]}]}
{"v":1,"rules":"","transactions":[{"unknown":null}]}
{"v":1,"rules":"","transactions":[{"method":null}]}
{"v":1,"rules":"","transactions":[{"request_body":null}]}
{"v":1,"rules":"","transactions":[{"request_headers":[["X",null]]}]}
{"v":1,"rules":null,"transactions":[]}
{"v":1,"rules":"","transactions":[{}],"probes":null}
{"v":1,"rules":"","transactions":[{"wait_ms":"0"}]}
{"v":1,"rules":"","transactions":[{"request_body":[[256]]}]}
{"v":1,"rules":"","transactions":[{}],"extra":false}
JSONL
"$OPAL_CANDIDATE" <"$tmp/cases" >"$tmp/candidate"
"$OPAL_REFERENCE" <"$tmp/cases" >"$tmp/reference"
python3 - "$tmp/candidate" "$tmp/reference" <<'PY'
import json,sys
left=[json.loads(x) for x in open(sys.argv[1])]
right=[json.loads(x) for x in open(sys.argv[2])]
assert len(left)==len(right)==11
assert left[0].get('accepted') and right[0].get('accepted'), (left[0],right[0])
assert left[0]['transactions']==right[0]['transactions']==[], (left[0],right[0])
assert left[1].get('accepted') and right[1].get('accepted') and len(left[1]['transactions'])==len(right[1]['transactions'])==1, (left[1],right[1])
for key in ('phase_ids','returns','probe_phase_ids','probes','intervention'):
    assert left[1]['transactions'][0].get(key)==right[1]['transactions'][0].get(key), (key,left[1],right[1])
for i,(a,b) in enumerate(zip(left[2:],right[2:]),2):
    assert a.get('status')=='invalid_input' and b.get('status')=='invalid_input', (i,a,b)
    assert a.get('error') and b.get('error'), (i,a,b)
print('paired schema policy: normalized phase observations agree; nine malformed inputs rejected with diagnostics')
PY
