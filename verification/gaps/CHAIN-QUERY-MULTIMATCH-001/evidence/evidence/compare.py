import json
from pathlib import Path
p=Path(__file__).resolve().parent

def read(path):
 rows=[]
 for line in path.read_text().splitlines():
  v=line.split('\t')
  if v[0]=='LOAD': assert v[1]=='accepted'
  elif v[0]=='TX':
   row={'index':int(v[1]),'uri':bytes.fromhex(v[2]).decode(),'stages':[],'messages':[]}; rows.append(row)
  elif v[0]=='STAGE':row['stages'].append(v[1:])
  elif v[0]=='URI_RETURN':row['uri_return']=v[1]
  elif v[0]=='MSG':row['messages'].append({'id':int(v[1]),'phase':int(v[2]),'message':bytes.fromhex(v[3]).decode(),'logdata':bytes.fromhex(v[4]).decode()})
  else: raise ValueError(v)
 return rows
out=[]
for f in sorted((p/'fixtures').glob('*.conf')):
 native=read(p/'raw'/f'native-{f.stem}.tsv')
 for endpoint in ['before','checkpoint','prototype','refined','after']:
  file=p/'raw'/f'{endpoint}-{f.stem}.tsv'
  if not file.exists():continue
  rust=read(file);assert len(native)==len(rust)
  for n,r in zip(native,rust):
   assert n['uri']==r['uri'] and n['index']==r['index']
   # Returns retained raw; native success 1 and Rust Continue semantically comparable.
   valid=len(n['stages'])==6 and len(r['stages'])==6 and all(s[1]=='1' for s in n['stages']) and all(s[1]=='Continue' for s in r['stages']) and n['uri_return']=='1'
   known_n=[m['id'] for m in n['messages'] if m['id']>=213590];known_r=[m['id'] for m in r['messages'] if m['id']>=213590]
   expected=([213590] if n['uri']=='/known-answer' else [])+[213591,213592]
   assertions={'stage_success':valid,'native_known_answers':known_n==expected,'rust_known_answers':known_r==expected}
   out.append({'fixture':f.stem,'endpoint':endpoint,'index':n['index'],'uri':n['uri'],'native':n,'rust':r,'ordered_messages_equal':n['messages']==r['messages'],'adapter_assertions':assertions})
(p/'comparison.json').write_text(json.dumps(out,indent=2)+'\n')
for endpoint in ['before','checkpoint','prototype','refined','after']:
 for f in sorted((p/'fixtures').glob('*.conf')):
  rows=[r for r in out if r['endpoint']==endpoint and r['fixture']==f.stem]
  if rows:print(endpoint,f.stem,'agree',sum(r['ordered_messages_equal'] for r in rows),'/',len(rows),'adapter_assertions',all(all(r['adapter_assertions'].values()) for r in rows))
for r in out:
 if r['fixture']=='chain' and r['index'] in [0,1,7,8]:
  print(r['endpoint'],r['uri'])
  for side in ['native','rust']:
   print(side,[(m['id'],m['logdata']) for m in r[side]['messages'] if m['id'] in [213501,213511]])
