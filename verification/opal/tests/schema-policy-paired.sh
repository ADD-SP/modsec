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
{"v":1,"rules":"","transactions":[{"response_headers":[["X",null]]}]}
{"v":1,"rules":"","transactions":[{"response_headers":null}]}
{"v":1,"rules":"","transactions":[{"response_headers":"not headers"}]}
{"v":1,"rules":"","transactions":[{"status":null}]}
{"v":1,"rules":"","transactions":[{"status":"200"}]}
{"v":1,"rules":"","transactions":[{"protocol":null}]}
{"v":1,"rules":"","transactions":[{"protocol":7}]}
{"v":1,"rules":"","transactions":[{}],"probes":[{"phase":"1"}]}
{"v":1,"rules":"","transactions":[{}],"probes":[{"phase":null}]}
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
assert len(left)==len(right)==20
assert left[0].get('accepted') and right[0].get('accepted'), (left[0],right[0])
assert left[0]['transactions']==right[0]['transactions']==[], (left[0],right[0])
assert left[1].get('accepted') and right[1].get('accepted') and len(left[1]['transactions'])==len(right[1]['transactions'])==1, (left[1],right[1])
for key in ('phase_ids','returns','probe_phase_ids','probes','intervention'):
    assert key in left[1]['transactions'][0] and key in right[1]['transactions'][0], (key,left[1],right[1])
    assert left[1]['transactions'][0][key]==right[1]['transactions'][0][key], (key,left[1],right[1])
tx=left[1]['transactions'][0]
assert tx['phase_ids']==[1,2,3,4,5,6,7], tx
assert tx['probe_phase_ids']==[1,2,3,4,5,6], tx
assert len(tx['returns'])==len(tx['phase_ids']), tx
assert len(tx['probes'])==len(tx['probe_phase_ids']), tx
assert tx['intervention'] is None, tx
for i,(a,b) in enumerate(zip(left[2:],right[2:]),2):
    assert a.get('status')=='invalid_input' and b.get('status')=='invalid_input', (i,a,b)
    assert a.get('error') and b.get('error'), (i,a,b)
    # Field names in diagnostics are part of the policy where the schema reports them.
    # Both adapters must provide nonempty diagnostics; exact field wording varies.
print('paired schema policy: phase observations agree; eighteen malformed inputs rejected with diagnostics')
PY
