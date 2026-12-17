from pathlib import Path
import json,sys
root=Path(__file__).resolve().parents[1]
j=json.loads((root/'comparison.json').read_text())
checks=json.loads((root/'assertions.json').read_text())
def fields(s):return dict(x.split('=',1) for x in s.split(';'))
for row in j['records']:
 for side in ['native','rust']:
  r=row[side];w=[m for m in r['messages'] if m['message'].startswith('witness')]
  checks.append(dict(label=row['label'],configuration=row['configuration'],index=r['index'],side=side,assertion='phase 1/2/5 witnesses retain final state',passed=len(w)==3 and len({m['logdata'] for m in w})==1))
  if side=='rust':
   v=fields(w[-1]['logdata']);checks.append(dict(label=row['label'],configuration=row['configuration'],index=r['index'],side=side,assertion='direct public TX equals final witness',passed=all(r['tx'][k]==v[{'0':'c0','1':'c1'}.get(k,k)] for k in r['tx'])))
  ev=[m for m in r['messages'] if m['message']=='fruit']
  if '-mm1-' in row['configuration'] or '-mm' not in row['configuration']:
   path='seed';pairs='start';ok=True
   for i,m in enumerate(ev,1):
    v=fields(m['logdata']);fruit=v['v'];pairs+=f'[{path}/{fruit}]';path+='>'+fruit
    ok=ok and (v['n'],v['path'],v['pairs'])==(str(i),path,pairs)
   checks.append(dict(label=row['label'],configuration=row['configuration'],index=r['index'],side=side,assertion='each retained multiMatch event preserves sequential RHS dependencies',passed=ok))
(root/'assertions.json').write_text(json.dumps(checks,indent=2)+'\n')
from collections import Counter
print(Counter((x['assertion'],x['passed']) for x in checks))
