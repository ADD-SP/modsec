from pathlib import Path
import json
p=Path(__file__).resolve().parent
exec((p/'compare.py').read_text().split("print('retained rows'")[0])
# Retained scalar/TX snapshots, later reads, counts and exact candidate predicates.
control_ids={str(phase*100+i*10+j) for phase in [1,3] for i in range(4) for j in [2,3]}
core_a=[r for r in a if r[2] not in control_ids]
core_b=[r for r in b if r[2] not in control_ids]
assert core_a==core_b
expected={'AB':('x-Fruit-Stand','pear',2),'BA':('X-Fruit-Stand','apple',2),'AB_reverse_values':('x-Fruit-Stand','apple',2),'BA_reverse_values':('X-Fruit-Stand','pear',2),'missing':('','',0),'only_A':('X-Fruit-Stand','apple',1),'only_B':('x-Fruit-Stand','pear',1),'empty_value':('X-Fruit-Stand','',1),'value_only':('','',0),'fresh':('X-Fruit-Stand','apple',1)}
for rows in [a,b]:
 for label,(name,value,count) in expected.items():
  p1=[r for r in rows if r[0]==label and r[1]=='1'];p3=[r for r in rows if r[0]==label and r[1]=='3']
  assert [r[2:] for r in p1]==[r[2:] for r in p3[:len(p1)]]
  for phase in [1,3]:
   snapshot=[r for r in rows if r[0]==label and r[1]==str(phase)]
   for i in range(4):
    want='' if i>=2 and phase==1 else (name if i%2==0 else value)
    id=phase*100+i*10
    for offset,prefix in [(0,'ordinary='),(1,'later=')]:
     matches=[r for r in snapshot if r[2]==str(id+offset)]
     assert len(matches)==1,(label,phase,id+offset)
     assert matches[0][3]==prefix+want,(label,phase,id,matches,want)
    counts=[r[3] for r in snapshot if r[2]==str(id+4)]
    assert counts==['count='+str(0 if i>=2 and phase==1 else count)]
  assert [r[3] for r in p3 if r[2] in ['392','393']]==['early=','early=']
# Differences are fully retained, not normalized away: direct MATCHED_VAR_NAME and
# bare collection candidate context only. Core keyed scalar text remains equal.
assert all(x['native'][2] in control_ids for x in diff)
assert all(x==y or x[2] in control_ids for x,y in zip(a,b))
for x,y in zip(a,b):
 if x[2] in {str(phase*100+i*10+2) for phase in [1,3] for i in range(4)}:
  assert x[:4]==y[:4]  # candidate and keyed scalar agree; exact name metadata differs
native=(p/'native.raw').read_text().splitlines();rust=(p/'rust.raw').read_text().splitlines()
assert all(l.endswith('\t1') for l in native if l.startswith('RET\t'))
assert all(l.endswith('\tContinue') for l in rust if l.startswith('RET\t'))
assert all(l.split('\t')[3:] == ['0','200','0'] for l in native if l.startswith('INTERVENTION\t'))
print(json.dumps({'cases':len(expected),'retained_rows_each':len(a),'core_equal_rows':len(core_a),'control_differing_rows':len(diff),'targeted_assertions':'passed','overall_full_row_parity':False},indent=2))
