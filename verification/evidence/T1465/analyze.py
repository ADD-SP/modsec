from pathlib import Path
import json,collections
p=Path(__file__).resolve().parent
def read(name):
 rows=[]
 for l in (p/name).read_text().splitlines():
  v=l.split('\t')
  if v[0]=='MSG': rows.append(v[1:4]+[bytes.fromhex(x).decode() for x in v[4:]])
 (p/(name+'.decoded.tsv')).write_text('\n'.join('\t'.join(r) for r in rows)+'\n')
 return rows
summary={}
for scope in ['original','keyed']:
 a=read('native.'+scope+'.raw')
 summary[scope]={}
 for side in ['base','head']:
  b=read(side+'.'+scope+'.raw')
  assert len(a)==len(b),(scope,side,len(a),len(b))
  dif=[dict(native=x,rust=y) for x,y in zip(a,b) if x!=y]
  (p/(side+'.'+scope+'.differences.json')).write_text(json.dumps(dif,indent=2)+'\n')
  summary[scope][side]={'rows':len(a),'differences':len(dif),'rule_ids':dict(collections.Counter(x['native'][2] for x in dif))}
 # A fresh transaction matches the earlier unique-header transaction.
 for side in ['native','base','head']:
  r=read(side+'.'+scope+'.raw')
  assert [x[1:] for x in r if x[0]=='only_A']==[x[1:] for x in r if x[0]=='fresh']
  raw=(p/(side+'.'+scope+'.raw')).read_text().splitlines()
  rets=[x.split('\t')[-1] for x in raw if x.startswith('RET\t')]
  assert set(rets)==({'1'} if side=='native' else {'Continue'})
  if side=='native':
   assert all(x.split('\t')[3:]==['0','200','0'] for x in raw if x.startswith('INTERVENTION\t'))
 # Missing and unrelated-key controls never trigger keyed direct rule.
 if scope=='keyed':
  for side in ['native','base','head']:
   r=read(side+'.'+scope+'.raw')
   assert not [x for x in r if x[0] in ['missing','value_only'] and x[2] in ['4000','4010','4020','4030']]
(p/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
