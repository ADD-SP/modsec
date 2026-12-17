from pathlib import Path
import re,json
root=Path(__file__).parent
out={}
for p in sorted((root/'fixtures').glob('*.conf')):
 key=p.stem
 raw=(root/'results'/f'native-{key}.raw').read_text().splitlines()
 associations=[]
 for line in raw:
  f=line.split('\t')
  if f[0]=='TX':associations.extend([f'{key}/{f[1]}']*int(f[-1]))
 logs=(root/'results'/f'native-{key}.stderr').read_text().splitlines()
 if len(logs)!=len(associations):raise ValueError((key,len(logs),len(associations)))
 mapping={};records=[]
 for tx,line in zip(associations,logs):
  for uid in re.findall(r'\[unique_id "([^"]*)"\]',line):
   if uid in mapping and mapping[uid]!=tx:raise ValueError('ID shared across distinct transactions')
   mapping[uid]=tx
  normalized=re.sub(r'\[unique_id "([^"]*)"\]',lambda m:'[unique_id "'+mapping[m[1]]+'"]',line)
  records.append({'transaction':tx,'normalized_log':normalized})
 out[key]={'unique_id_mapping':mapping,'records':records}
(root/'results'/'native-stderr-normalized.json').write_text(json.dumps(out,indent=2)+'\n')
print('native log association/normalization:',sum(len(v['records']) for v in out.values()),'ordered records')
