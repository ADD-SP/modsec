#!/usr/bin/env python3
"""Compare exact integrated 480 candidate against preserved BEFORE and v3.0.17 observations."""
import json,pathlib
root=pathlib.Path(__file__).resolve().parent
r=json.loads((root/'records/normalized.json').read_text())
def observable(x):return {k:v for k,v in x.items() if k!='error'}
rows=['case\treference_load\tbefore_load\tafter4a_load\tafter480_load\tbefore_equal\tafter4a_equal\tafter480_equal']
checks=[]
for f in sorted((root/'rules').glob('*.conf')):
 n=f.stem;ref,before,old,now=[r[p+'-'+n] for p in ('reference','before','after','after480')]
 eq=lambda x:observable(x)==observable(ref)
 rows.append('\t'.join([n,ref['load'],before['load'],old['load'],now['load'],str(eq(before)),str(eq(old)),str(eq(now))]))
 if n.startswith('core-') and n!='core-unbound':checks.append({'assertion':n+' all three ordered transactions equal reference','pass':eq(now)})
checks.append({'assertion':'equals grammar acceptance now matches reference','pass':r['reference-grammar-equals']['load']=='ACCEPT' and r['after480-grammar-equals']['load']=='ACCEPT'})
checks.append({'assertion':'all 28 updated AFTER observations present','pass':sum(k.startswith('after480-') for k in r)==28})
(root/'records/comparison-480.tsv').write_text('\n'.join(rows)+'\n')
(root/'records/assertions-480.json').write_text(json.dumps(checks,indent=2)+'\n')
assert all(c['pass'] for c in checks)
print(len(checks),'updated AFTER evidence assertions passed')

old_equal=sum(observable(r['aftere62-'+f.stem])==observable(r['after480-'+f.stem]) for f in sorted((root/'rules').glob('*.conf')))
ref_equal=sum(observable(r['reference-'+f.stem])==observable(r['after480-'+f.stem]) for f in sorted((root/'rules').glob('*.conf')))
print('equal to prior e62:',old_equal,'/28; equal to reference:',ref_equal,'/28')
