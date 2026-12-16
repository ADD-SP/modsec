import json,re,hashlib
from pathlib import Path
p=Path(__file__).parent
rows=[]
for f in sorted((p/'fixtures').glob('*.conf')):
 row={'fixture':str(f.relative_to(p)),'sha256':hashlib.sha256(f.read_bytes()).hexdigest(),'bytes':len(f.read_bytes()),'clients':{}}
 for side in ['native','rust-before','rust-after']:
  raw=(p/'raw'/f'{side}-{f.stem}.out').read_text()
  load=next(x for x in raw.splitlines() if x.startswith('LOAD'))
  obs={'load_raw':load,'load_accepted':not ('return=-1' in load or 'LOAD Err' in load),'transactions':[]}
  for l in raw.splitlines():
   if l.startswith('TX method='): obs['transactions'].append({'method':l.split('=')[1].split()[0],'events':[],'readbacks':[]})
   elif l.startswith('PHASE '):obs['transactions'][-1]['phase_raw']=l
   elif l.startswith('EVENT '):
    m=re.fullmatch(r'EVENT id=(\d+) message_hex=(\w*) data_hex=(\w*)',l)
    obs['transactions'][-1]['events'].append({'id':int(m[1]),'message':bytes.fromhex(m[2]).decode(),'data':bytes.fromhex(m[3]).decode()})
   elif l.startswith('READ '):obs['transactions'][-1]['readbacks'].append(l)
  row['clients'][side]=obs
 def normalized(v):
  return {'load_accepted':v['load_accepted'],'transactions':[{'method':t['method'],'phase_ok':t['phase_raw'] in ['PHASE request_headers=1','PHASE request_headers=Ok(Continue)'],'events':t['events'],'readbacks':t['readbacks']} for t in v['transactions']]}
 for s in ['rust-before','rust-after']:row[s+'_matches_native_measured']=normalized(row['clients'][s])==normalized(row['clients']['native'])
 rows.append(row)
(p/'results.json').write_text(json.dumps({'role':'participating author evidence; not independent verification','before':'70b67677794283ddb61deb30f851e4f80b63e4b0','after':'27e5693adf0db832eaf7e3f6e2248fa21067128d','native':'unmodified public local v3.0.17','normalization':'Only native request_headers=1 vs Rust Ok(Continue) and load acceptance mapped; message bytes, readbacks, order retained. No assertion of universal equivalence. Official stderr unnormalized in raw/.','cases':rows},indent=2)+'\n')
for r in rows:print(f"{Path(r['fixture']).name:35} before={r['rust-before_matches_native_measured']} after={r['rust-after_matches_native_measured']}")
