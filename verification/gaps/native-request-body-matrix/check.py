#!/usr/bin/env python3
import pathlib,re,json
out={}
for mode in ['reject','partial']:
 text=pathlib.Path(mode+'.raw.txt').read_text()
 rows={}
 for line in text.splitlines():
  c=re.search(r'case=(\S+)',line)
  if not c: continue
  d=rows.setdefault(c[1],{'append_returns':[],'append_lengths':[],'append_interventions':[],'phase2_body':None,'control':False,'phase_returns':{}})
  if line.startswith('CALL'):
   stage=re.search(r'stage=(\S+)',line)[1]; result=int(re.search(r'result=(\d+)',line)[1])
   if stage.startswith('append-'): d['append_returns'].append(result)
   elif stage in ['phase1','phase2','logging']: d['phase_returns'][stage]=result
  if line.startswith('STATE') and 'stage=append-' in line:
   d['append_lengths'].append(int(re.search(r'body_length=(\d+)',line)[1]))
   d['append_interventions'].append([int(re.search(r'intervention=(\d+)',line)[1]),int(re.search(r'status=(\d+)',line)[1])])
   assert 'logs=1 ' in line
  if line.startswith('LOG') and 'stage=phase2' in line:
   m=re.search(r'phase2 body=<([^>]*)> inbound=<(\d+)> processor_error=<(\d+)>',line)
   if m: d['phase2_body'],d['inbound'],d['processor_error']=m.groups()
   if 'fruit control matched banana' in line: d['control']=True
 assert len(rows)==11
 for name,d in rows.items():
  assert d['phase_returns']==dict(phase1=1,phase2=1,logging=1)
  assert d['processor_error']=='0'
  beyond=name.startswith('beyond')
  expected={'whole':'banana','split':'banana','split-empty':'banana','empty-only':'','absent':'',
            'boundary-whole':'bananaaa','boundary-split':'bananaaa','beyond-whole':'',
            'beyond-split':'bana','beyond-after-boundary':'bananaaa','fresh-whole':'banana'}[name]
  if beyond and mode=='partial': expected='bananaaa'
  assert d['phase2_body']==expected,(mode,name,d)
  assert d['control']==(expected=='banana')
  assert d['inbound']==('1' if beyond else '0')
  assert all(r==1 for r in d['append_returns'][:-1])
  if d['append_returns']:
   assert d['append_returns'][-1]==(0 if beyond and mode=='partial' else 1)
   assert d['append_interventions'][-1]==([1,403] if beyond and mode=='reject' else [0,200])
 out[mode]=rows
 def norm(x):
  x=re.sub(r' elapsed_ns=\d+','',x)
  x=re.sub(r'unique_id \\\"[^"]*?\\\"','unique_id \\\"TX\\\"',x)
  return x
 assert norm(text)==norm(pathlib.Path(mode+'.repeat.raw.txt').read_text()),'repeat semantic transcript mismatch'
pathlib.Path('summary.json').write_text(json.dumps(out,indent=2)+'\n')
print('PASS: 22 fixture/config executions checked; 22 repeat executions have identical normalized transcripts.')
