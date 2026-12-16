from pathlib import Path
import json
from collections import defaultdict
rows=defaultdict(list); callbacks=defaultdict(list); retained=defaultdict(list)
for line in Path('counts-copy.raw.txt').read_text().splitlines():
 a=line.split('|')
 if a[0]=='CALLBACK':
  rows[a[1]].append(a[2:]); callbacks[a[1].split('/')[0]].append(a[2:])
 elif a[0]=='RETAINED':retained[a[1].split('/')[0]].append(a[2:])
 elif a[0] in ('ADD','RETURN'):assert a[-1]=='1'
expected={'pre':[(3,2)]*3,'between':[(0,0),(3,2),(3,2)],'late':[(0,0),(0,0),(3,2)],'missing':[(0,0)]*3,'empty':[(1,1)]*3,'fresh':[(0,0)]*3,'incremental':[(1,1),(3,2),(3,2)],'interleaved':[(3,2)]*3,'single':[(1,1)]*3}
for mode,counts in expected.items():
 assert callbacks[mode]==retained[mode]
 for phase,(total,named) in enumerate(counts,1):
  rr=rows[f'{mode}/p{phase}']; assert len(rr)==8
  for label,n in [('total',total),('named',named),('names-total',total),('names-named',named)]:
   match=[r for r in rr if r[1]==label]; read=[r for r in rr if r[1]=='read-'+label]
   assert len(match)==len(read)==1
   assert match[0][2].startswith(f'value={n};name=')
   assert read[0][2]==f'value={n};name=TX:{label}{phase}'
Path('counts-copy.normalized.json').write_text(json.dumps(dict(rows),indent=2)+'\n')
print('PASS: 27 count snapshots; all four count selectors copied to TX and read back exactly; 9 callback/retained sequences equal')
