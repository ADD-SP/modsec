import json,sys
from pathlib import Path
root=Path(__file__).parent
folder=root/sys.argv[1]
def parse(path):
 out={}
 for line in path.read_text().splitlines():
  f=line.split('|'); case,tx,stage,kind=f[:4]; r=out.setdefault(case,{'load':None,'tx':{}})
  if stage=='load': r['load']=f[3:]; continue
  if not stage.isdigit(): continue
  t=r['tx'].setdefault(tx,{'returns':{},'messages':[]})
  if kind=='return': t['returns'][stage]='continue' if f[4] in ('1','Ok(Continue)') else f[4]
  if kind=='message': t['messages'].append({'stage':int(stage),'id':int(f[4]),'msg':bytes.fromhex(f[5]).decode(),'logdata':bytes.fromhex(f[6]).decode()})
 return out
n=parse(folder/'native.raw'); r=parse(folder/'rust.raw')
(folder/'native.normalized.json').write_text(json.dumps(n,indent=2)+'\n')
(folder/'rust.normalized.json').write_text(json.dumps(r,indent=2)+'\n')
rows=[]
for case in n:
 same=n[case]==r.get(case)
 rows.append({'case':case,'equal':same,'native_messages':{k:len(v['messages']) for k,v in n[case]['tx'].items()},'rust_messages':{k:len(v['messages']) for k,v in r[case]['tx'].items()}})
(folder/'comparison.json').write_text(json.dumps(rows,indent=2)+'\n')
for v in rows: print(v['case'], 'MATCH' if v['equal'] else 'DIFFER',v['native_messages'],v['rust_messages'])


# Assertions about adapter validity and explicitly observed native controls,
# distinct from behavioral equality (which is reported, never assumed).
assert set(n)==set(r)
for observed in (n,r):
 assert all(v['load']==['ok'] for v in observed.values())
 assert all(set(t['returns'])==set('012345') and all(v=='continue' for v in t['returns'].values()) for v in observed.values() for t in v['tx'].values())
 assert all(m['id']!=883011 for v in observed.values() for t in v['tx'].values() for m in t['messages'])
for case in n:
 for tx,t in n[case]['tx'].items():
  expected='pear' if case in ('selected-write','unbound-write','empty-selected-write') else ''
  read=[m for m in t['messages'] if m['id']==883004]
  assert len(read)==1 and read[0]['msg']=='fruit='+expected and read[0]['logdata']==expected
  for phase in (2,3,5):
   follow=[m for m in t['messages'] if m['id']==883000+phase*10]
   assert len(follow)==1 and follow[0]['msg']==f'phase{phase}='+expected and follow[0]['logdata']==expected
print('adapter/native observed-value assertions PASS; equality count',sum(v['equal'] for v in rows),'/',len(rows))
