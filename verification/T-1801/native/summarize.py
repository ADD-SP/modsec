from pathlib import Path
from collections import defaultdict
p=Path(__file__).parent
rows=[x.split('\t') for x in (p/'raw.tsv').read_text().splitlines()]
msg=defaultdict(dict); tx=[]; loads=[]
for r in rows:
 if r[0]=='MSG': msg[r[1],int(r[2])][r[4]]=r[5]
 elif r[0]=='TX': tx.append(r)
 elif r[0]=='LOAD': loads.append(r)
assert len(loads)==42 and all(int(x[2])>0 for x in loads)
assert len(tx)==756 and all(x[3]=='1,1,1' for x in tx)
out=['fixture\tseeded_TX\tobserved_TX\tselected_mark\tsibling_values_after_write\tsibling_values_after_delete']
for l in loads:
 name=l[1]; a=msg[name,8]
 def data(label): return dict(x.split('=',1) for x in a[label].split(';'))
 seed=data('seeded')['tx']; before=data('exercise_before'); bucket=before['mark']; assert bucket in ['apple','pear','plum','empty','']
 # unbound collection has mark empty, not the initialized empty-string bucket
 expected_bucket = bucket if bucket else 'unbound'
 for j in range(4):
  q=msg[name,j]; assert 'control_before_count_0' in q and 'control_after_count_0' in q
 for j,fruit in enumerate(['apple','pear','plum','empty']):
  q=msg[name,j+4]; assert q['control_after']==f'tx=;value={fruit};mark={fruit}'
 values=[]; deleted=[]
 for j,fruit in enumerate(['apple','pear','plum','empty']):
  v=msg[name,j+9]['control_before']; d=msg[name,j+14]['control_before']
  want='cherry' if fruit==bucket else fruit; wantd='' if fruit==bucket else fruit
  assert v==f'tx=;value={want};mark={fruit}',(name,v,want)
  assert d==f'tx=;value={wantd};mark={fruit}',(name,d,wantd)
  assert ('control_before_count_0' in msg[name,j+14]) == (fruit==bucket)
  values.append(want); deleted.append(wantd or '<absent>')
 assert 'exercise_after_value_cherry' in a
 assert 'exercise_before_value_cherry' in msg[name,13]
 assert 'exercise_after_count_0' in msg[name,13]
 out.append('\t'.join([name,seed or '<empty/missing>',before['tx'] or '<empty/missing>',expected_bucket,','.join(values),','.join(deleted)]))
(p/'summary.tsv').write_text('\n'.join(out)+'\n')
print('PASS: 42 accepted fixtures, 756 successful header-stage transactions; fresh state, seed writes, selected write/read/delete, value counts, all sibling controls checked.')
