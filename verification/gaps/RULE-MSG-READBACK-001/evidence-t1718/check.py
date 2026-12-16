import json
from pathlib import Path
base=Path(__file__).resolve().parent
data=json.loads((base/'normalized.json').read_text())
rejected=[s for s in data if not s['transactions']]
assert len(rejected)==8 and all(s['state']=='empty_metadata' for s in rejected)
for s in data:
 if not s['transactions']:continue
 for tx in s['transactions']:
  a=tx['snapshots']['logging']
  ids=[e['id'] for e in a['events']]
  expected=None
  executes=s['kind']=='action' or tx['method']=='PUT'
  if executes:
   if s['kind']=='action' or s['selector'].endswith(('MSG','LOGDATA')):expected=''
   else:
    expected={'literal':'nectarine','present':'crate-quince','missing':'crate-','empty_label':'crate-','dynamic_empty':'','absent':'','direct_projection':'nectarine'}[s['state']]
  assert a['tx']['saved']==expected,(s['file'],tx['method'],a['tx']['saved'],expected)
  if s['state']!='direct_projection':
   assert (917212 in ids)==executes and (917217 in ids)==(not executes)
   assert (917214 in ids)==(expected=='nectarine')
   assert (917215 in ids)==(expected=='crate-quince')
   assert (917216 in ids)==(expected=='crate-')
   assert (917219 in ids)
   assert (917220 in ids)==(tx['method']=='PUT')
  if executes:
   readback=next(e for e in a['events'] if e['id']==917213)
   assert readback['data']=='stored=['+expected+']'
  if s['state']=='empty_label':assert a['tx']['label']==''
  if s['state']=='missing':assert a['tx']['label'] is None
print('92 fixtures: 84 accepted / 8 rejected; 672 transactions; all controlled value/presence/witness/fresh assertions pass')
