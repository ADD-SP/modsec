import json,re
from pathlib import Path
root=Path('/tmp/paired2057'); data=json.loads((root/'normalized.json').read_text())
for name,v in data.items():
 def events(side):return [tuple(s.split(' ',4)[1:3]) for s in v['observations'][side]]
 assert events('post')==events('native'), name
for name,v in data.items():
 if not re.fullmatch(r'three_\d_\d',name):continue
 seedline=(root/(name+'.conf')).read_text().splitlines()[1]
 seeds=re.findall(r'setvar:TX.label_([amz])=([A-Z]+)',seedline)
 obs={s:{(int(l.split(' ',4)[1]),int(l.split(' ',4)[2])):l.split(' ',4)[4] for l in v['observations'][s]} for s in ['pre','post','native']}
 for tx,method in enumerate(['CITRON','UGLI','CITRON']):
  for rid,operand in [(205710,'CITRON'),(205714,method)]:
   last=next((k,val) for k,val in reversed(seeds) if val!=operand)
   first=next((k,val) for k,val in sorted(seeds) if val!=operand)
   assert obs['native'][tx,rid]==f'TX:label_{last[0]}|{last[1]}'
   assert obs['post'][tx,rid]==f'TX:label_{first[0]}|{first[1]}'
  equal=next((k,val) for k,val in seeds if val=='CITRON')
  assert obs['post'][tx,205711]==f'TX:n|TX:label_{equal[0]}'
  assert obs['post'][tx,205712]==f'TX:v|{equal[1]}'
  assert obs['post'][tx,205720]==f'TX:n|TX:label_{equal[0]}'
  assert obs['post'][tx,205721]==f'TX:v|{equal[1]}'
  dynamic_equal=next((k,val) for k,val in seeds if val==method)
  assert obs['post'][tx,205715]==f'TX:d|TX:label_{dynamic_equal[0]}'
 print(name,'native last-inserted qualifying; post first-sorted qualifying logdata; post equal-valued action context: confirmed all 3 tx')
print('24/24 post event sequences equal native; twelve three-value contrasts confirmed')
