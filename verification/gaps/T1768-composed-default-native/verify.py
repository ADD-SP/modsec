"""Assert the explicit expected ordinary-label observations, not just admission."""
from pathlib import Path
import json
root=Path(__file__).resolve().parent
actual=json.loads((root/'normalized.json').read_text())
# Explicit expected IDs, associated position labels and MATCHED_VAR data.
spec={
 'lower-upper-split':[(1102,'early-2-APPLE','APPLE'),(1202,'middle-2-APPLE','APPLE'),(1302,'late-2-APPLE','APPLE'),(1400,'reset-0-Apple','Apple')],
 'upper-lower-split':[(1101,'early-1-apple','apple'),(1201,'middle-1-apple','apple'),(1301,'late-1-apple','apple'),(1400,'reset-0-Apple','Apple')],
 'hex-single':[(1101,'early-1-666967','666967'),(1201,'middle-1-666967','666967'),(1301,'late-1-666967','666967'),(1400,'reset-0-fig','fig')],
 'hex-double-split':[(1102,'early-2-363636393637','363636393637'),(1202,'middle-2-363636393637','363636393637'),(1302,'late-2-363636393637','363636393637'),(1400,'reset-0-fig','fig')],
 'trim-lower-split':[(1101,'early-1-apple','apple'),(1201,'middle-1-apple','apple'),(1301,'late-1-apple','apple')],
 'local-reset-then-lower':[(1102,'early-2-APPLE','APPLE'),(1302,'late-2-APPLE','APPLE'),(1401,'reset-1-apple','apple')],
}
for order in ['lower-upper','upper-lower']:
 s=spec[order+'-split']
 spec[order+'-prologue']=[s[0],s[2]]
 spec[order+'-one-default']=s[2:]
spec['hex-double-one-default']=spec['hex-double-split'][2:]
spec['hex-double-prologue']=spec['hex-double-split']
spec['hex-then-empty-default']=[spec['hex-single'][i] for i in [0,2,3]]
reject={
 'lower-upper-joined-duplicate':'once per phase',
 'upper-lower-joined-duplicate':'once per phase',
 'hex-double-joined-duplicate':'once per phase',
 'default-none-after-hex':'none is not suitable',
 'default-none-then-upper':'none is not suitable',
 'invalid-transform':'Expecting an action',
}
assert set(actual)==set(spec)|set(reject)
for name,c in actual.items():
 assert c['exit']==0,name
 assert not (root/'raw'/(name+'.stderr')).read_text(),name
 records=c['records']
 loads=[r for r in records if r['kind']=='load']
 assert records[0]=={'kind':'version','value':'ModSecurity v3.0.17 (Linux)'}
 if name in reject:
  assert loads[-1]['rc']==-1 and reject[name] in loads[-1]['error'],name
  assert all(r['kind']!='begin' for r in records),name
  continue
 assert all(r['rc']>=0 and r['error']=='' for r in loads),name
 tx=[]
 for r in records:
  if r['kind']=='begin':
   tx.append({'host':[],'retained':[],'returns':None})
  elif r['kind'] in ['host','retained']:
   tx[-1][r['kind']].append((r['id'],r['message'],r['data']))
  elif r['kind']=='returns':tx[-1]['returns']=r
 assert len(tx)==3,name
 for i,t in enumerate(tx):
  expect=[] if i==1 else spec[name]
  assert t['host']==expect and t['retained']==expect,(name,i,t,expect)
  assert t['returns']=={'kind':'returns','connection':1,'uri':1,'headers':1},(name,i,t)
(root/'expected.json').write_text(json.dumps({'accepted':spec,'rejected':reject},indent=2)+'\n')
print(f"PASS: {len(spec)} accepted cases, {len(reject)} rejected controls; {len(spec)*3} transactions; ordered host and retained ID/message/data, returns, negative/repeated isolation.")
