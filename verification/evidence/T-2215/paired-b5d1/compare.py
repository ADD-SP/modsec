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
n=parse(root/'before/native.raw'); r=parse(folder/'rust.raw')
(folder/'native.normalized.json').write_text(json.dumps(n,indent=2)+'\n')
(folder/'rust.normalized.json').write_text(json.dumps(r,indent=2)+'\n')
rows=[]
for case in n:
 same=n[case]==r.get(case)
 rows.append({'case':case,'equal':same,'native_messages':{k:len(v['messages']) for k,v in n[case]['tx'].items()},'rust_messages':{k:len(v['messages']) for k,v in r[case]['tx'].items()}})
(folder/'comparison.json').write_text(json.dumps(rows,indent=2)+'\n')
for v in rows: print(v['case'], 'MATCH' if v['equal'] else 'DIFFER',v['native_messages'],v['rust_messages'])
# Actual behavior and assertion results are separate: these are adapter sanity checks.
assert all(v['load']==['ok'] for v in n.values())
assert all(v['load']==['ok'] for v in r.values())
assert all(m['id']!=882011 for v in n.values() for t in v['tx'].values() for m in t['messages'])
assert all(any(m['id']==882001 for m in t['messages']) for v in n.values() for t in v['tx'].values())
assert n['literal-control']==r['literal-control']
assert [m['msg'] for m in n['public-reconstructed-msg']['tx']['writer']['messages'] if m['id']==882004]==['label=apricot']
assert [m['msg'] for m in n['public-reconstructed-msg']['tx']['reader']['messages'] if m['id']==882004]==['label=apricot']
assert [m['msg'] for m in n['wrong-key']['tx']['writer']['messages'] if m['id'] in (882004,882007)]==['wrong=','back=apricot']
assert [m['msg'] for m in n['bound-absent']['tx']['writer']['messages'] if m['id']==882004]==['absent=']
assert [m['msg'] for m in n['bound-empty']['tx']['writer']['messages'] if m['id']==882004]==['empty=']
print('adapter sanity assertions PASS; equality count',sum(v['equal'] for v in rows),'/',len(rows))
