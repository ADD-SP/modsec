from pathlib import Path
import json,re,sys
root=Path(__file__).parent
rust_dir=sys.argv[1] if len(sys.argv)>1 else 'before'
def parse(path,native):
 records=[];tx=None;record=None;h=False;htext=[];callbacks=[]
 for line in path.read_text().splitlines():
  if line.startswith('TX '): tx=int(line.split()[1]);callbacks=[]
  elif line.startswith('PHASE '):
   _,phase,result=line.split(' ',2)
   record={'tx':tx,'phase':int(phase),'phase_success':result=='1' if native else result=='Ok(Continue)','retained':[],'legacy':[]}
   records.append(record)
  elif line.startswith('CALLBACK '):callbacks.append(line.removeprefix('CALLBACK '))
  elif line.startswith('LEGACY '):record['legacy'].append(line.removeprefix('LEGACY '))
  elif line.startswith('RETAIN '):record['retained'].append(line.removeprefix('RETAIN '))
  elif line.startswith('MESSAGES '):
   record['message_count']=int(line.split()[1])
   if native: record['callbacks_cumulative']=list(callbacks)
   else:record['audit_raw']=line.split(' AUDIT ',1)[1]
  elif line=='H_BEGIN':h=True;htext=[]
  elif line=='H_END':
   h=False
   record['rendered_ids']=re.findall(r'\[id "(\d+)"\]', '\n'.join(htext))
  elif h:htext.append(line)
 return records
summary=[]
for case in (root/'inputs/cases.txt').read_text().splitlines():
 name=case.removesuffix('.conf')
 a=parse(root/'reference'/f'{name}.txt',True);b=parse(root/rust_dir/f'{name}.txt',False)
 (root/'reference'/f'{name}.json').write_text(json.dumps(a,indent=2)+'\n')
 (root/rust_dir/f'{name}.json').write_text(json.dumps(b,indent=2)+'\n')
 differences=[];annotations=[];legacy=[];checks=[]
 for x,y in zip(a,b):
  native_ids=[s.split()[0] for s in x['retained']]
  rust_ids=[s.split()[0] for s in y['retained']]
  check={'tx':x['tx'],'phase':x['phase'],'phase_success_equal':x['phase_success']==y['phase_success'],'retained_id_order_equal':native_ids==rust_ids,'native_callback_id_order_equal':[s.split()[0] for s in x['callbacks_cumulative']]==native_ids,'native_render_id_order_equal':x['rendered_ids']==native_ids}
  checks.append(check)
  if not all(v for k,v in check.items() if k not in ['tx','phase']):differences.append(check)
  if x['retained']!=y['retained']:annotations.append({'tx':x['tx'],'phase':x['phase'],'reference':x['retained'],'rust':y['retained']})
  if native_ids!=[s.split()[0] for s in y['legacy']]:legacy.append({'tx':x['tx'],'phase':x['phase'],'native_ids':native_ids,'rust_legacy':y['legacy']})
 summary.append({'case':case,'records':len(a),'rust_records':len(b),'observable_assertions':checks,'observable_failures':differences,'annotation_differences':annotations,'legacy_channel_differences':legacy})
(root/f'{rust_dir}-comparison.json').write_text(json.dumps(summary,indent=2)+'\n')
print('cases',len(summary),'paired_records',sum(s['records'] for s in summary),'cases_with_observable_failure',sum(bool(s['observable_failures']) for s in summary),'cases_with_annotation_difference',sum(bool(s['annotation_differences']) for s in summary),'cases_with_legacy_channel_difference',sum(bool(s['legacy_channel_differences']) for s in summary))
for s in summary:
 if s['annotation_differences']:print(s['case'],s['annotation_differences'][0])
