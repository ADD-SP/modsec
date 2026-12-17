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
def ids(case,side,tx,phase):
 return next(x['ids'] for x in records[case][side]['snapshots'] if x['tx']==tx and x['phase']==phase)
positive=['public-bare','public-double-target','public-single-token','altered-single','altered-multi-double','public-multi-double','literal-hit','padding']
negative=['public-no-update','selector-case-miss','literal-near-miss','absent-label-no-update','empty-selector-near-empty']
for side in ['rust','native']:
 for c in positive:
  assert ids(c,side,'added-hit',1)==[863100,863101,863102],(c,side)
  assert ids(c,side,'added-hit',2)==[863100,863101,863102,863103],(c,side)
  assert ids(c,side,'added-hit-again',5)==[863100,863101,863102,863103],(c,side)
  for tx in ['added-miss','wrong-key']:assert ids(c,side,tx,5)==[863100,863101],(c,side,tx)
 for c in negative:
  if records[c][side]['load']=='accepted':
   for tx in ['added-hit','added-miss','added-hit-again','wrong-key']:assert ids(c,side,tx,5)==[863100,863101],(c,side,tx)
 for c in ['public-single-target','include-invalid','missing-target','extra-operand','unterminated-double','unsupported-target','empty-label-no-update','empty-label-single','empty-label-double']:
  assert records[c][side]['load']=='rejected',(c,side)
 for c in ['public-original-hit','absent-original-no-update']:
  for tx in ['added-hit','added-miss','added-hit-again','wrong-key']:assert ids(c,side,tx,5)==[863100,863101,863102,863103],(c,side,tx)
for c in ['public-empty','absent-label-single']:
 for tx in ['added-hit','added-miss','added-hit-again','wrong-key']:assert ids(c,'native',tx,5)==[863100,863101],(c,tx)
for tx in ['added-hit','added-miss','added-hit-again','wrong-key']:assert ids('absent-original-single','native',tx,5)==[863100,863101,863102,863103]
if endpoint=='before':
 assert {s['case'] for s in summary if not s['same_load']}=={'public-multi-single','altered-multi-single','single-tab','public-empty','absent-label-single','absent-original-single','empty-selector-near-empty'},summary
else:
 assert {s['case'] for s in summary if not s['same_load']} == {'absent-label-double'}, summary
 assert records['absent-label-double']['rust']['load']=='accepted'
 assert records['absent-label-double']['native']['load']=='rejected'
 assert all(s['same_public_messages'] is not False for s in summary), summary
(p/(endpoint+'-normalized.json')).write_text(json.dumps(records,indent=2))
(p/(endpoint+'-comparison.json')).write_text(json.dumps(summary,indent=2))
print(json.dumps({'endpoint':endpoint,'configurations':len(summary),'rust_accepted':sum(s['rust_load']=='accepted' for s in summary),'native_accepted':sum(s['native_load']=='accepted' for s in summary),'admission_differences':[s['case'] for s in summary if not s['same_load']],'common_accepted':sum(s['rust_load']==s['native_load']=='accepted' for s in summary),'paired_phase_snapshots':sum(len(records[s['case']]['rust']['snapshots']) for s in summary if s['rust_load']==s['native_load']=='accepted'),'assertions':'controls and known one-mismatch characterization passed; compatibility failed'},indent=2))
