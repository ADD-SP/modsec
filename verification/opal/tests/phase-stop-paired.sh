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
base='SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecRule REQUEST_URI "@streq /deny" "id:990001,phase:{phase},deny,status:403,log,msg:\'blocked\'"'
print(json.dumps({'rules':base.format(phase=1),'transactions':[{'uri':'/deny'}]}))
print(json.dumps({'rules':base.format(phase=3),'transactions':[{'uri':'/deny'}]}))
PY
python3 - <<'PY'
import json
rows=[json.loads(x) for x in open('/tmp/opal-phase-stop.jsonl')]
assert len(rows)==2 and all(x['accepted'] for x in rows),rows
p1,p3=[x['transactions'][0] for x in rows]
for tx in (p1,p3):
    audit=json.loads(tx['audit_raw'])
    assert audit['transaction']['is_interrupted'] is True,audit
    assert len(audit['transaction']['messages'])==1,audit
assert p1['phase_ids']==[1,2,3,7],p1['phase_ids']
assert p3['phase_ids']==[1,2,3,4,5,7],p3['phase_ids']
for tx in (p1,p3):
    assert tx['intervention'] is not None and tx['intervention']['status']==403,tx
print('reference phase-stop intervention checks passed')
PY
OPAL_ENGINE_SOURCE=${OPAL_ENGINE_SOURCE:-/tmp/engine} ./build-candidate.sh /tmp/opal-candidate
python3 - <<'PY' | /tmp/opal-candidate > /tmp/opal-phase-candidate.jsonl
import json
base='SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecRule REQUEST_URI "@streq /deny" "id:990001,phase:{phase},deny,status:403,log,msg:\'blocked\'"'
for phase in (1,3): print(json.dumps({'rules':base.format(phase=phase),'transactions':[{'uri':'/deny'}]}))
PY
python3 - <<'PY'
import json
rows=[json.loads(x) for x in open('/tmp/opal-phase-candidate.jsonl')]
assert len(rows)==2 and all(x['accepted'] for x in rows),rows
p1,p3=[x['transactions'][0] for x in rows]
assert p1['phase_ids']==[1,2,3,7],p1
assert p3['phase_ids']==[1,2,3,4,5,7],p3
for tx in (p1,p3):
    assert tx['intervention']=={'kind':'deny','status':403},tx
print('candidate phase-stop intervention checks passed')
PY
