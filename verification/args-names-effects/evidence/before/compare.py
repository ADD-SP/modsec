from pathlib import Path
import json,sys
p=Path(__file__).resolve().parent; ep=sys.argv[1]; report={}
def decode(path):
 records=[]
 for line in path.read_text().splitlines():
  if not line.startswith('MSG\t'):continue
  _,case,phase,rid,msg,data=line.split('\t')
  records.append(dict(case=case,phase=phase,id=int(rid),message=bytes.fromhex(msg).decode(),data=bytes.fromhex(data).decode()))
 return records
for conf in ['duplicate','literal','peach-bare','peach-literal','lychee-bare','lychee-literal','peach-plain']:
 native=decode(p/f'{conf}.native-{ep}.raw');rust=decode(p/f'{conf}.rust-{ep}.raw')
 (p/f'{conf}.{ep}.normalized.json').write_text(json.dumps(dict(native=native,rust=rust),indent=2)+'\n')
 diffs=[]
 keys=sorted({(x['case'],x['phase']) for x in native+rust})
 for case,phase in keys:
  n=[x for x in native if (x['case'],x['phase'])==(case,phase)]
  r=[x for x in rust if (x['case'],x['phase'])==(case,phase)]
  if n!=r:diffs.append(dict(case=case,phase=phase,native=n,rust=r))
 summary=dict(native_records=len(native),rust_records=len(rust),equal=native==rust,differences=diffs)
 report[conf]=summary
 print(conf, 'equal',native==rust,'records',len(native),len(rust))
 for case in ['exact','mixed','reverse','duplicates','query','body']:
  n=[(x['id'],x['data']) for x in native if x['case']==case and x['phase']=='final']
  r=[(x['id'],x['data']) for x in rust if x['case']==case and x['phase']=='final']
  if n:print(case, 'native',n,'rust',r)
 # No name matches or nonzero counters on negative controls; method/URI controls still retained.
 for records in [native,rust]:
  for x in records:
   if x['case'] in ['negative','fresh-negative','values-negative']:
    assert x['id'] in [229202,229212,229222,229232,229242,229252,229290,229291], x
    if x['id'] not in [229290,229291]: assert x['data']=='0|seed',x
 if conf not in ['duplicate','literal']:
  for records in [native,rust]:
   cases={x['case'] for x in records}
   for case in cases:
    ids=[x['id'] for x in records if x['case']==case and x['phase']=='p1']
    assert 229290 in ids and 229291 in ids,(case,ids)
    assert 229221 not in ids,(case,ids) # POST names absent in phase 1
(p/f'{ep}.comparison.json').write_text(json.dumps(report,indent=2)+'\n')
print('Negative, method/URI and phase-1 POST-absence controls passed. Equality above is observation, not required assertion.')
