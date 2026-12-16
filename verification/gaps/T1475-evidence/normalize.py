from pathlib import Path
import json
p=Path(__file__).parent
out={}
for side in ['native','rust']:
 rows=[]
 for line in (p/(side+'.raw')).read_text().splitlines():
  v=line.split('\t')
  if v[0]=='MSG':
   v[4:]=[bytes.fromhex(s).decode() for s in v[4:]]
   rows.append(dict(case=v[1],snapshot=int(v[2]),rule=int(v[3]),message=v[4],data=v[5]))
 out[side]=rows
(p/'normalized.json').write_text(json.dumps(out,indent=2)+'\n')
for case in ['AB','BA','AB_reverse_values','ABA','interleaved','missing','fresh','unique']:
 print(case)
 for side in out:
  rows=[r for r in out[side] if r['case']==case and r['snapshot']==1]
  print(side, [(r['rule'],r['message']) for r in rows])
