from pathlib import Path
import json,collections
p=Path('/tmp/paired2171')
before=json.loads((p/'normalized-before.json').read_text())
allrows=[];counts=collections.Counter()
for mode in dict.fromkeys(r['mode'] for r in before):
 d={}
 for line in (p/f'after-{mode}.out').read_text().splitlines():
  f=line.split('\t');tag=f[0]
  if tag not in ['VIEW','MESSAGES','VISIBILITY','TX','SELECTED','HOST-H']:continue
  v=d.setdefault((f[1],f[2]),{'messages':[],'tx':{},'host_h':[],'visibility':[]})
  if tag=='MESSAGES':v['messages'].append({'id':int(f[3]),'msg':f[4],'data':f[5]})
  elif tag=='VISIBILITY':v['visibility'].append({'id':int(f[3]),'server_log':f[4]=='true','audit_retained':f[5]=='true'})
  elif tag=='TX':v['tx'][f[3]]=f[4]
  elif tag=='SELECTED':v.update(decision=f[3],selected=f[4]=='true')
  elif tag=='HOST-H':v['host_h'].append(int(f[3]))
 for b in (r for r in before if r['mode']==mode):
  a=d[(b['id'],b['stage'])];n=b['native'];projected=[m for m,v in zip(a['messages'],a['visibility'],strict=True) if v['audit_retained']]
  assert a['messages']==b['rust']['messages'],('legacy messages changed',mode,b['id'],b['stage'])
  assert a['tx']==b['rust']['tx']==n['tx'],('TX changed',mode,b['id'],b['stage'])
  assert a['host_h']==b['rust']['host_h'] and a['selected']==b['rust']['selected'] and a['decision']==b['rust']['decision'],('audit host behavior changed',mode,b['id'],b['stage'])
  checks={'legacy_messages_equal_native':a['messages']==n['messages'],'projected_retained_equal_native':projected==n['messages'],'projected_retained_equal_callback':projected==b['native_callback_cumulative'],'tx_equal':a['tx']==n['tx']}
  if b['native_emission'] is not None:
   e=b['native_emission'];checks['selection_equal_emission']=a['selected']==e['present'];checks['host_h_equal_emitted_ids']=a['host_h']==e['ids'] if e['present'] else a['host_h']==[]
  for name,val in checks.items():counts[name+'_mismatches']+=not val
  allrows.append({'mode':mode,'id':b['id'],'stage':b['stage'],'native_before':n,'native_callback_before':b['native_callback_cumulative'],'native_emission_before':b['native_emission'],'rust_before':b['rust'],'rust_after':a,'projected_retained_after':projected,'checks':checks})
(p/'normalized-combined.json').write_text(json.dumps(allrows,indent=2)+'\n')
(p/'summary-after.json').write_text(json.dumps({'snapshots':len(allrows),'counts':dict(counts),'assertions':'all 268 legacy messages/TX/host H/selection unchanged assertions passed'},indent=2)+'\n')
print((p/'summary-after.json').read_text())
