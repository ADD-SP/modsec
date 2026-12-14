#!/bin/sh
# Compare deny rules in phases 1 and 3 against the unmodified v3.0.17 engine.
set -eu
cd "$(dirname "$0")/.."
g++ -std=c++17 -Wall -Wextra -Werror -I/usr/local/include reference.cpp \
  -L/usr/local/lib -Wl,-rpath,/usr/local/lib -lmodsecurity -lyajl -o /tmp/opal-ref
test "$(pkg-config --modversion modsecurity)" = 3.0.17
test "$(ldd /tmp/opal-ref | awk '/libmodsecurity.so/{print $3}')" = /usr/local/lib/libmodsecurity.so.3
python3 - <<'PY' | /tmp/opal-ref > /tmp/opal-phase-stop.jsonl
import json
base='SecRuleEngine On\nSecRule REQUEST_URI "@streq /deny" "id:990001,phase:{phase},deny,block,status:403"'
print(json.dumps({'rules':base.format(phase=1),'transactions':[{'uri':'/deny'}]}))
print(json.dumps({'rules':base.format(phase=3),'transactions':[{'uri':'/deny'}]}))
PY
python3 - <<'PY'
import json
rows=[json.loads(x) for x in open('/tmp/opal-phase-stop.jsonl')]
assert len(rows)==2 and all(x['accepted'] for x in rows),rows
p1,p3=[x['transactions'][0] for x in rows]
# v3.0.17 records the disruptive match in audit JSON. Its host intervention
# API returns null here, while the transaction audit marks it interrupted.
for tx in (p1,p3):
    audit=json.loads(tx['audit_raw'])
    assert audit['transaction']['is_interrupted'] is True,audit
    assert len(audit['transaction']['messages'])==1,audit
assert p1['phase_ids']==[1,2,3,5,6,7],p1['phase_ids']
assert p3['phase_ids']==[1,2,3,4,5,7],p3['phase_ids']
# phase-1 deny allows later phases in this host API; phase-3 deny stops only
# response-body phase. Check these observable differences explicitly.
assert p1['returns'][3]==0 and p1['returns'][5]==1,p1['returns']
assert p3['returns'][3]==1 and p3['returns'][5]==0,p3['returns']
print('phase 1/phase 3 denial and post-intervention stop checks passed')
PY
