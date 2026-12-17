from pathlib import Path
import json,sys,collections
p=Path(__file__).parent;label=sys.argv[1];out=p/label;summary=[]
for name in json.loads((p/'fixtures.json').read_text()):
 streams={}
 for engine in ['native','rust']:
  records=[];statuses=[]
  for line in (out/(name+'.'+engine+'.raw')).read_text().splitlines():
   if line.startswith('MSG\t'):
    _,tx,phase,rid,msg,data=line.split('\t');records.append({'tx':tx,'phase':phase,'rule':int(rid),'message':bytes.fromhex(msg).decode(),'data':bytes.fromhex(data).decode()})
   elif line.startswith('STATUS '):statuses.append(line)
  (out/(name+'.'+engine+'.normalized.json')).write_text(json.dumps(records,indent=2)+'\n');streams[engine]=records
  (out/(name+'.'+engine+'.status.json')).write_text(json.dumps(statuses,indent=2)+'\n')
 cases=[]
 for line in (p/(name+'.tsv')).read_text().splitlines():
  tx,method,uri,body=line.split('\t');a=[r for r in streams['native'] if r['tx']==tx];b=[r for r in streams['rust'] if r['tx']==tx]
  cases.append({'tx':tx,'equal':a==b,'native_final':[r for r in a if r['phase']=='final'],'rust_final':[r for r in b if r['phase']=='final']})
 summary.append({'configuration':name,'equal':streams['native']==streams['rust'],'cases':cases})
(out/'comparison.json').write_text(json.dumps(summary,indent=2)+'\n')
print('configurations',len(summary),'transactions',sum(len(s['cases']) for s in summary),'equal',sum(c['equal'] for s in summary for c in s['cases']))
for s in summary:
 print(s['configuration'],sum(not c['equal'] for c in s['cases']),'different transactions')
