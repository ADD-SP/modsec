import json
from pathlib import Path
p=Path(__file__).parent
x=json.loads((p/'normalized.json').read_text())
def record(side,case,rule):
 return next((z for z in x[side] if z['case']==case and z['rule']==rule and z['snapshot']==(1 if rule<4300 else 3)),None)
for side in x:
 assert not [z for z in x[side] if z['case']=='missing']
 for z in x[side]:
  if z['snapshot']==1:
   assert dict(z,snapshot=3) in x[side], 'phase1 retained message changed by response processing'
for case in ['AB','BA','AB_reverse_values','ABA','AA','AA_reverse','interleaved','missing','fresh','unique']:
 for base in [4100,4300]:
  for offset in [20,21,22,23,30,31,32,33]:
   assert record('native',case,base+offset)==record('rust',case,base+offset), (case,base,offset)
for side in x:
 for case in ['fresh','unique']:
  assert [z for z in x[side] if z['case']==case]==[z for z in x['native'] if z['case']==case]
for case,last in [('AB','pear'),('BA','apple'),('AB_reverse_values','apple'),('ABA','plum'),('AA','pear'),('AA_reverse','apple')]:
 for base in [4100,4300]:
  assert record('native',case,base+10)['message'].startswith('candidate='+last+';')
  assert record('native',case,base+11)['message'].startswith('saved='+last+';')
 assert record('rust',case,4111)['message'].startswith('saved='+last+';')
assert all('Continue' in line for line in (p/'rust.raw').read_text().splitlines() if line.startswith('RET\t'))
assert all(line.split('\t')[3:] == ['0','200','0'] for line in (p/'native.raw').read_text().splitlines() if line.startswith('INTERVENTION\t'))
print('PASS: controls, exact predicates/action effects, response retention, scoped native latest-within-label observation; 10 transactions x 2 phases per client.')
