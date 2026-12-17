#!/usr/bin/env python3
"""Compare exact f0 candidate against preserved BEFORE and v3.0.17 observations."""
import json,pathlib
root=pathlib.Path(__file__).resolve().parent
r=json.loads((root/'records/normalized.json').read_text())
def observable(x):return {k:v for k,v in x.items() if k!='error'}
rows=['case\treference_load\tbefore_load\tafter4a_load\tafterf0_load\tbefore_equal\tafter4a_equal\tafterf0_equal']
checks=[]
for f in sorted((root/'rules').glob('*.conf')):
 n=f.stem;ref,before,old,now=[r[p+'-'+n] for p in ('reference','before','after','afterf0')]
 eq=lambda x:observable(x)==observable(ref)
 rows.append('\t'.join([n,ref['load'],before['load'],old['load'],now['load'],str(eq(before)),str(eq(old)),str(eq(now))]))
 if n.startswith('core-') and n!='core-unbound':checks.append({'assertion':n+' all three ordered transactions equal reference','pass':eq(now)})
checks.append({'assertion':'equals grammar acceptance now matches reference','pass':r['reference-grammar-equals']['load']=='ACCEPT' and r['afterf0-grammar-equals']['load']=='ACCEPT'})
checks.append({'assertion':'all 28 updated AFTER observations present','pass':sum(k.startswith('afterf0-') for k in r)==28})
(root/'records/comparison-updated.tsv').write_text('\n'.join(rows)+'\n')
(root/'records/assertions-updated.json').write_text(json.dumps(checks,indent=2)+'\n')
assert all(c['pass'] for c in checks)
print(len(checks),'updated AFTER evidence assertions passed')
