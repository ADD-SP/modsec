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
base='SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecRule REQUEST_URI "@streq /deny" "id:990001,phase:{phase},{action},log,msg:\'blocked\'"'
for phase,action in ((1,'deny,status:403'),(3,'deny,status:403'),(1,'deny,status:418'),(1,'redirect:/blocked')):
 print(json.dumps({'v':1,'rules':base.format(phase=phase,action=action),'transactions':[{'uri':'/deny'}]}))
PY
python3 - <<'PY'
import json
rows=[json.loads(x) for x in open('/tmp/opal-phase-stop.jsonl')]
assert len(rows)==4 and all(x['accepted'] for x in rows),rows
p1,p3=[x['transactions'][0] for x in rows[:2]]
for tx in (p1,p3):
    audit=json.loads(tx['audit_raw'])
    assert audit['transaction']['is_interrupted'] is True,audit
    assert audit['transaction']['is_interrupted'] is True,audit
    assert len(audit['transaction']['messages'])==1,audit
assert p1['phase_ids']==[1,2,3,7],p1['phase_ids']
# Record only callbacks actually invoked. These vectors are raw ordered observations;
# the keyed view below must preserve each value rather than synthesize missing stages.
assert p1['returns']==[1,1,1,1],p1['returns']
assert p1['probe_phase_ids']==[1,2,3],p1['probe_phase_ids']
assert len(p1['probes'])==len(p1['probe_phase_ids']),p1
assert p3['phase_ids']==[1,2,3,4,5,7],p3['phase_ids']
assert p3['returns']==[1,1,1,1,1,1],p3['returns']
assert p3['probe_phase_ids']==[1,2,3,4,5],p3['probe_phase_ids']
assert len(p3['probes'])==len(p3['probe_phase_ids']),p3
assert list(zip(p1['phase_ids'],p1['returns']))==[(1,1),(2,1),(3,1),(7,1)]
assert list(zip(p3['phase_ids'],p3['returns']))==[(1,1),(2,1),(3,1),(4,1),(5,1),(7,1)]
for tx in (p1,p3):
    assert tx['intervention'] is not None and tx['intervention']['status']==403,tx
assert rows[2]['transactions'][0]['intervention']['status']==418,rows[2]
assert rows[3]['transactions'][0]['intervention']['url']=='/blocked',rows[3]
print('reference phase-stop intervention checks passed')
PY
OPAL_ENGINE_SOURCE=${OPAL_ENGINE_SOURCE:-/tmp/engine} ./build-candidate.sh /tmp/opal-candidate
OPAL_ENGINE_SOURCE=${OPAL_ENGINE_SOURCE:-/tmp/engine} ./tests/candidate-unit-tests.sh
python3 - <<'PY' | /tmp/opal-candidate > /tmp/opal-phase-candidate.jsonl
import json
base='SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecRule REQUEST_URI "@streq /deny" "id:990001,phase:{phase},{action},log,msg:\'blocked\'"'
for phase in (1,3): print(json.dumps({'v':1,'rules':base.format(phase=phase,action='deny,status:403'),'transactions':[{'uri':'/deny'}]}))
for phase,action,uri in ((1,'deny,status:418','/deny'),(1,'redirect:/blocked','/deny')): print(json.dumps({'v':1,'rules':base.format(phase=phase,action=action),'transactions':[{'uri':uri}]}))
PY
python3 - <<'PY'
import json
rows=[json.loads(x) for x in open('/tmp/opal-phase-candidate.jsonl')]
assert len(rows)==4 and all(x['accepted'] for x in rows),rows
p1,p3=[x['transactions'][0] for x in rows[:2]]
assert p1['phase_ids']==[1,2,3,7],p1
assert p3['phase_ids']==[1,2,3,4,5,7],p3
assert p1['probe_phase_ids']==[1,2,3] and len(p1['probes'])==3,p1
assert p3['probe_phase_ids']==[1,2,3,4,5] and len(p3['probes'])==5,p3
assert p1['returns']==[1,1,1,1],p1
assert p3['returns']==[1,1,1,1,1,1],p3
for tx in (p1,p3):
    assert tx['intervention']['kind']=='deny',tx
    assert tx['intervention']['status']==403,tx
    assert tx['intervention']['raw']=={'kind':'deny','status':None},tx
    assert tx['logs']==[],tx
    assert tx['audit_logs'][0]['rule']=='990001' and tx['audit_logs'][0]['message']=='blocked' and tx['audit_logs'][0]['disruptive'],tx
    audit=json.loads(tx['audit_raw'])
    assert audit['transaction']['messages'][0]['details']['ruleId']=='990001',audit
    assert 'blocked' in audit['transaction']['messages'][0]['message'],audit
assert rows[2]['transactions'][0]['intervention']['status']==418,rows[2]
assert rows[3]['transactions'][0]['intervention']['kind']=='redirect',rows[3]
print('candidate phase-stop and explicit outcome assertions passed')
PY
# A logging-only match must not be reported as a delivered intervention or
# mark the nested audit transaction interrupted; its disruptive pair must.
python3 - <<'PY' | /tmp/opal-candidate > /tmp/opal-phase-paired-disruption.jsonl
import json
for action in ('log,msg:\'observed\'','deny,status:403,log,msg:\'observed\''):
 print(json.dumps({'v':1,'rules':f'SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecRule REQUEST_URI "@streq /deny" "id:990002,phase:1,{action}"','transactions':[{'uri':'/deny'}]}))
PY
python3 - <<'PY'
import json
rows=[json.loads(line)['transactions'][0] for line in open('/tmp/opal-phase-paired-disruption.jsonl')]
assert len(rows)==2
assert rows[0]['intervention'] is None and json.loads(rows[0]['audit_raw'])['transaction']['is_interrupted'] is False,rows[0]
assert rows[1]['intervention']['status']==403 and json.loads(rows[1]['audit_raw'])['transaction']['is_interrupted'] is True,rows[1]
assert rows[0]['audit_logs'][0]['disruptive'] is False
assert rows[1]['logs']==[] and rows[1]['audit_logs'][0]['disruptive'] is True
print('candidate non-disruptive/disruptive audit interruption pair passed')
PY
# Unconfigured SecRuleEngine suppresses disruptive delivery. The explicit-On
# control confirms the fixture itself is capable of requesting the intervention.
python3 - <<'PY' | /tmp/opal-candidate > /tmp/opal-engine-mode.jsonl
import json
for prefix in ('', 'SecRuleEngine On\n'):
 print(json.dumps({'v':1,'rules':'SecAuditEngine On\nSecAuditLogFormat JSON\n'+prefix+'SecRule REQUEST_URI "@streq /deny" "id:990003,phase:1,deny,status:403"','transactions':[{'uri':'/deny'}]}))
PY
python3 - <<'PY'
import json
rows=[json.loads(line)['transactions'][0] for line in open('/tmp/opal-engine-mode.jsonl')]
assert len(rows)==2
assert rows[0]['intervention'] is None,rows[0]
assert json.loads(rows[0]['audit_raw'])['transaction']['is_interrupted'] is False,rows[0]
assert rows[1]['intervention']['status']==403,rows[1]
assert json.loads(rows[1]['audit_raw'])['transaction']['is_interrupted'] is True,rows[1]
print('unconfigured/explicit-On intervention control passed')
PY
cp /tmp/opal-phase-stop.jsonl evidence/phase-stop-reference.jsonl
cp /tmp/opal-phase-candidate.jsonl evidence/phase-stop-candidate.jsonl
python3 tests/compare-phase-stop-evidence.py evidence/phase-stop-reference.jsonl evidence/phase-stop-candidate.jsonl
