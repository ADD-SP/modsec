from pathlib import Path
import json
p=Path(__file__).resolve().parent
modes=['Off','On','RelevantOnly']
ids=['fruit-a','fruit-b','fruit-c','fruit-d']
normalized={}; checks=[]
def load(name):
 records=[json.loads(l) for l in (p/'raw'/f'{name}.jsonl').read_text().splitlines()]
 assert len(records)==17,(name,len(records))
 rows={}
 associations={}
 for r in records:
  if 'step' not in r:
   if 'load' in r: assert r['load'] in [6,'accepted']
   if 'setup' in r and isinstance(r['setup'],list): assert r['setup']==[1]*6
   continue
  if 'counter' in r:
   expected = (r['step'] if ('prefinal' in name or 'reentry' in name) else 1) if r['id'] in ['fruit-a','fruit-c'] else 0
   assert r['counter']==f'Ok(Some([{48+expected}]))',(name,r)
   assert r['result']=='Ok(Continue)'
  else: assert r['result']==1
  if 'correlation' in r: assert r['correlation']==r['id']
  for m in r['messages']:
   if 'opaque_transaction' in m:
    associations.setdefault(r['id'],set()).add(m['opaque_transaction'])
  key=f"{r['id']}:{r['step']}"
  assert key not in rows
  rows[key]={'id':r['id'],'step':r['step'],'messages':[{k:m[k] for k in ['rule','phase','message','data']} for m in r['messages']]}
 assert all(len(v)==1 for v in associations.values())
 assert len({next(iter(v)) for v in associations.values()})==len(associations)
 assert len(rows)==12
 normalized[name]=rows
 return rows
for mode in modes:
 native=load(f'native-{mode}')
 before=load(f'before-{mode}-final')
 prefinal=load(f'before-{mode}-prefinal')
 for id in ids:
  positive=id in ['fruit-a','fruit-c']
  for step in range(1,4):
   key=f'{id}:{step}'
   expect=[87301,87302]
   for n in range(1,step+1):
    if positive:expect.append(87303)
    expect.append(87304)
    if positive and n==2:expect.append(87305)
   assert [m['rule'] for m in native[key]['messages']]==expect
   assert native[key]==prefinal[key],(mode,key,'prefinal')
   assert before[key]['messages']==native[f'{id}:1']['messages']
   witnesses=[m for m in native[key]['messages'] if m['rule']==87304]
   assert [m['message'] for m in witnesses]==[f'counter {n if positive else 0}' for n in range(1,step+1)]
   assert [m['data'] for m in witnesses]==[f'fruit {n if positive else 0}' for n in range(1,step+1)]
 checks.append(f'{mode}: native execution/counter/order/fresh-tx assertions PASS; before ordinary mismatch confirmed; existing prefinal semantic messages equal')
 if (p/'raw'/f'after-{mode}-reentry.jsonl').exists():
  after=load(f'after-{mode}-reentry');legacy=load(f'after-{mode}-final')
  assert after==native,(mode,'after-reentry')
  assert legacy==before,(mode,'legacy preservation')
  checks.append(f'{mode}: AFTER explicit reentry semantic messages equal native and legacy retained PASS')
(p/'normalized.json').write_text(json.dumps(normalized,indent=2)+'\n')
(p/'comparison.txt').write_text('\n'.join(checks)+'\n')
print('\n'.join(checks))
