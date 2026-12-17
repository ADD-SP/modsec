"""Independent literal known-answer checks; actual values remain in records.json."""
import json
from pathlib import Path
p=Path(__file__).resolve().parent
rows=json.loads((p/'before/records.json').read_text())
labels=['EMERGENCY','ALERT','CRITICAL','ERROR','WARNING','NOTICE','INFO','DEBUG']
values=labels+[x.lower() for x in labels]+['wArNiNg']+[str(i) for i in range(8)]+['8','-1','BANANA']
results=[]
for row in rows:
 name=row['input'];omit=name.startswith('control')
 v=None if omit else values[int(name[:2])]
 action=name.endswith('action.conf')
 default='default' in name or 'override' in name
 phase=2 if 'phase2' in name else 1
 expected_load='error' if v in ['-1','BANANA'] else 'ok'
 for impl in ['native','rust']:
  a=row[impl];passed=a['load']==expected_load;checks=['load']
  if expected_load=='ok' and a['load']=='ok':
   expected_value=None if omit else (5 if 'override' in name else (labels.index(v.upper()) if v.upper() in labels else int(v)))
   def msg(i,rid,value,text,data):
    sev='0' if value is None and impl=='native' else ('absent' if value is None else str(value))
    return {'index':i,'id':rid,'phase':phase,'severity':sev,'message':text,'data':data}
   expected=[]
   for method in ['GET','POST','GET']:
    messages=[]
    if method=='GET' or action:messages.append(msg(0,229301,expected_value,'apple','pear'))
    if method=='GET' and not omit:
     macrovalue=(labels.index(v.upper()) if v.upper() in labels else int(v)) if default else None
     messages.append(msg(len(messages),229302,macrovalue,'plum',''))
    expected.append({'method':method,'messages':messages})
   passed=passed and a['transactions']==expected
   raw=(p/'before'/(name[:-5]+'.'+impl+'.txt')).read_text().splitlines()
   txlines=[x for x in raw if x.startswith('tx|')]
   expected_suffix='|uri=1|headers=1|body=1' if impl=='native' else '|headers=Ok(Continue)|body=Ok(Continue)'
   passed=passed and txlines==['tx|'+m+expected_suffix for m in ['GET','POST','GET']]
   checks+=['public phase returns','ordered public messages','phase','severity','message/data association','GET POST GET fresh isolation','macro expansion' if not omit else 'omitted severity']
  results.append({'input':name,'implementation':impl,'expected_load':expected_load,'passed':passed,'checks':checks})
(p/'before/assertions.json').write_text(json.dumps(results,indent=2)+'\n')
failed=[r for r in results if not r['passed']]
print(json.dumps({'checks':len(results),'passed':len(results)-len(failed),'failed':failed},indent=2))
# Comparator controls: identical records compare equal, each changed observable differs.
import copy
sample=next(r['native'] for r in rows if r['input']=='04_rule.conf')
assert sample==copy.deepcopy(sample)
for key,value in [('severity','5'),('phase',2),('message','banana')]:
 changed=copy.deepcopy(sample);changed['transactions'][0]['messages'][0][key]=value
 assert changed!=sample
changed=copy.deepcopy(sample);changed['load']='error';assert changed!=sample
print('Comparator known-answer controls: identity accepted; changed severity, phase, message, load all detected.')
