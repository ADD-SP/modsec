#!/usr/bin/env python3
"""Compare preserved public observations, separately from measurement assertions."""
import json,pathlib
root=pathlib.Path(__file__).resolve().parent
r=json.loads((root/'records/normalized.json').read_text())
def observable(x):return {k:v for k,v in x.items() if k!='error'}
rows=['case\treference_load\tbefore_load\tafter_load\tbefore_equal\tafter_equal']
checks=[]
for f in sorted((root/'rules').glob('*.conf')):
 n=f.stem;ref,before,after=[r[p+'-'+n] for p in ('reference','before','after')]
 eq=lambda x:observable(x)==observable(ref)
 rows.append('\t'.join([n,ref['load'],before['load'],after['load'],str(eq(before)),str(eq(after))]))
 if n.startswith('core-') and n!='core-unbound':checks.append({'assertion':n+' all three ordered transactions equal reference','pass':eq(after)})
checks.append({'assertion':'equals grammar acceptance difference preserved','pass':r['reference-grammar-equals']['load']=='ACCEPT' and r['after-grammar-equals']['load']=='REJECT'})
checks.append({'assertion':'all 28 AFTER observations present','pass':sum(k.startswith('after-') for k in r)==28})
(root/'records/comparison-combined.tsv').write_text('\n'.join(rows)+'\n')
(root/'records/assertions-after.json').write_text(json.dumps(checks,indent=2)+'\n')
assert all(c['pass'] for c in checks)
print(len(checks),'AFTER evidence assertions passed')
