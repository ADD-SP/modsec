from pathlib import Path
from collections import Counter
import json
p=Path(__file__).resolve().parent
def read(name):
 rows=[]
 for l in (p/name).read_text().splitlines():
  v=l.split('\t')
  if v[0]=='MSG': rows.append(v[1:4]+[bytes.fromhex(x).decode() for x in v[4:]])
 return rows
a=read('native.raw');b=read('rust.raw')
(p/'native.decoded.tsv').write_text('\n'.join('\t'.join(x) for x in a)+'\n')
(p/'rust.decoded.tsv').write_text('\n'.join('\t'.join(x) for x in b)+'\n')
assert len(a)==len(b),(len(a),len(b))
diff=[{'native':x,'rust':y} for x,y in zip(a,b) if x!=y]
(p/'differences.json').write_text(json.dumps(diff,indent=2)+'\n')
print('retained rows',len(a),'differences',len(diff))
for label in ['AB','BA','AB_reverse_values','BA_reverse_values','missing','only_A','only_B','empty_value','fresh']:
 print(label)
 for rows,name in [(a,'native'),(b,'rust')]:
  print(name,[(x[2],x[3]) for x in rows if x[0]==label and x[1]=='3' and x[2] in ['100','110','120','130','300','310','320','330']])
print('difference rule ids',Counter(x['native'][2] for x in diff))
