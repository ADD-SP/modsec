from pathlib import Path
import json,collections
p=Path(__file__).parent
before=json.loads((p/'paired2171/normalized-before.json').read_text()); rows=[];counts=collections.Counter()
for mode in dict.fromkeys(r['mode'] for r in before):
 d={}
 for line in (p/f'trial-{mode}.out').read_text().splitlines():
  f=line.split('\t');tag=f[0]
  if tag not in ['VIEW','MESSAGES','RETAINED','VISIBILITY','TX','SELECTED','HOST-H']:continue
  v=d.setdefault((f[1],f[2]),{'messages':[],'retained':[],'tx':{},'host_h':[]})
  if tag in ['MESSAGES','RETAINED']:v['messages' if tag=='MESSAGES' else 'retained'].append({'id':int(f[3]),'msg':f[4],'data':f[5]})
  elif tag=='TX':v['tx'][f[3]]=f[4]
  elif tag=='SELECTED':v.update(decision=f[3],selected=f[4]=='true')
  elif tag=='HOST-H':v['host_h'].append(int(f[3]))
 for b in (r for r in before if r['mode']==mode):
  a=d[b['id'],b['stage']];n=b['native'];checks={'legacy_preserved':a['messages']==b['rust']['messages'],'retained_native':a['retained']==n['messages'],'retained_callback':a['retained']==b['native_callback_cumulative'],'tx_native':a['tx']==n['tx']}
  e=b['native_emission']
  if e is not None: checks.update(selection=a['selected']==e['present'],host_h=a['host_h']==(e['ids'] if e['present'] else []))
  for key,value in checks.items():counts[key+'_mismatches']+=not value
  rows.append({'mode':mode,'id':b['id'],'stage':b['stage'],'rust_trial':a,'native_before':n,'native_callback':b['native_callback_cumulative'],'native_emission':e,'checks':checks})
(p/'normalized-trial.json').write_text(json.dumps(rows,indent=2)+'\n');summary={'snapshots':len(rows),'mismatch_counts':dict(counts)};(p/'summary-trial.json').write_text(json.dumps(summary,indent=2)+'\n'); print(json.dumps(summary,indent=2))
