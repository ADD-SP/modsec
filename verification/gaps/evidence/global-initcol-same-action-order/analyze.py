from pathlib import Path
import json
p=Path(__file__).parent
out={}
for c in sorted(list(p.glob('*.conf'))+list((p/'variants').glob('*.conf'))):
 rows=[x.split('\t') for x in p.joinpath(c.stem+'.native.raw').read_text().splitlines()]
 assert rows[0]==['VERSION','ModSecurity v3.0.17 (Linux)']
 assert int(rows[1][1])>0
 assert all(r[2:]==['1']*4 for r in rows if r[0]=='PHASE')
 out[c.name]={'load':rows[1][1],'phases':[r[1:] for r in rows if r[0]=='PHASE'],'messages':[r[1:] for r in rows if r[0]=='MESSAGE']}
for name in ['minimal-global-combined','minimal-global-reversed']:
 assert not out[name+'.conf']['messages']
assert out['minimal-global-separate.conf']['messages']==[['fresh','95801','global-label','seed'],['repeat','95801','global-label','seed']]
for key in ['unbound','A','B']:
 assert out[key+'-init-set-fruit.conf']['messages']==out[key+'-set-init-fruit.conf']['messages']
assert out['seeded-combined.conf']['messages']==out['seeded-reversed.conf']['messages']
p.joinpath('observations.json').write_text(json.dumps(out,indent=2)+'\n')
print('12 configurations accepted; phase returns all 1; ordered declaration-order, combined absence and split seed assertions passed.')
for k,v in out.items():print(k,len(v['phases']),len(v['messages']))
