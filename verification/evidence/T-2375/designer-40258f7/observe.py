from pathlib import Path
import re,json,sys
p=Path(__file__).resolve().parent
endpoint=sys.argv[1] if len(sys.argv)>1 else 'before'
def parse(file):
 text=file.read_text()
 match=re.search(r'LOAD\t(accepted|rejected)',text);assert match,file
 messages=[];returns=[];snapshots={}
 for l in text.splitlines():
  fields=l.split('\t')
  if fields[0]=='MESSAGE':
   _,tx,phase,rule,msg,data,tags=fields
   messages.append({'tx':tx,'phase':int(phase),'rule':int(rule),'msg':bytes.fromhex(msg).decode(),'data':bytes.fromhex(data).decode(),'tags':[bytes.fromhex(t).decode() for t in tags.split(',') if t]})
   snapshots.setdefault((tx,int(phase)),[]).append(int(rule))
  if fields[0]=='RETURN':returns.append(fields)
  if fields[0]=='END':snapshots.setdefault((fields[1],int(fields[2])),[])
 return {'load':match[1],'messages':messages,'returns':returns,'snapshots':[{'tx':tx,'phase':phase,'ids':ids} for (tx,phase),ids in snapshots.items()]}
records={};summary=[]
for f in sorted((p/endpoint).glob('*.rust.stdout')):
 name=f.name.removesuffix('.rust.stdout')
 rust=parse(f);native=parse(p/'before'/(name+'.native.stdout'))
 records[name]={'rust':rust,'native':native}
 summary.append({'case':name,'rust_load':rust['load'],'native_load':native['load'],'same_load':rust['load']==native['load'],'same_public_messages':rust['messages']==native['messages'] if rust['load']==native['load']=='accepted' else None})
(p/(endpoint+'-normalized.json')).write_text(json.dumps(records,indent=2))
(p/(endpoint+'-comparison.json')).write_text(json.dumps(summary,indent=2))
print(json.dumps({'endpoint':endpoint,'configurations':len(summary),'rust_accepted':sum(s['rust_load']=='accepted' for s in summary),'native_accepted':sum(s['native_load']=='accepted' for s in summary),'admission_differences':[s['case'] for s in summary if not s['same_load']],'common_accepted':sum(s['rust_load']==s['native_load']=='accepted' for s in summary),'paired_phase_snapshots':sum(len(records[s['case']]['rust']['snapshots']) for s in summary if s['rust_load']==s['native_load']=='accepted'),'assertions':'not evaluated; see after-analysis.txt'},indent=2))
