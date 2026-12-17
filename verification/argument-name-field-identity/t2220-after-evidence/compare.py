from pathlib import Path
import json
p=Path(__file__).parent
rs={}
for engine in ('rust','native'):
 r=[]
 for line in (p/f'{engine}.raw').read_text().splitlines():
  if line.startswith('MSG\t'):
   a=line.split('\t');r.append(a[1:4]+[bytes.fromhex(x).decode() for x in a[4:]])
 rs[engine]=r
 (p/f'{engine}.normalized.json').write_text(json.dumps(r,indent=2)+'\n')
a,b=rs['rust'],rs['native']
d=[dict(index=i,rust=x,native=y) for i,(x,y) in enumerate(zip(a,b)) if x!=y]
s=dict(records={k:len(v) for k,v in rs.items()},ordered_ids_equal=[r[:3] for r in a]==[r[:3] for r in b],differences=d)
(p/'comparison.json').write_text(json.dumps(s,indent=2)+'\n')
print('records',s['records'],'ordered IDs',s['ordered_ids_equal'],'differences',len(d),'final',sum(x['rust'][1]=='final' for x in d))
for x in d:
 if x['rust'][1]=='final': print(x['rust'],x['native'])
