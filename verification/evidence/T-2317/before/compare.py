from pathlib import Path
import json,sys
root=Path(__file__).resolve().parent
stage=sys.argv[1] if len(sys.argv)>1 else 'before'
raw=root/'raw'/stage
records={}; stats={'loads':0,'accepted':0,'rejected':0,'transactions_per_client':0,'message_pairs':0,'exact_message_pairs':0,'severity_only_differences':0,'other_differences':0}
def parse(p):
 result={'load':None,'transactions':[]}; tx=None
 for line in p.read_text().splitlines():
  if line.startswith('load|'):result['load']=line.split('|')[1]
  if line.startswith('tx|'):
   tx={'method':line.split('|')[1],'raw_returns':line.split('|')[2:],'messages':[]};result['transactions'].append(tx)
  if line.startswith('message|'):
   x=line.split('|'); tx['messages'].append({'index':int(x[1]),'rule_id':int(x[2]),'phase':int(x[3]),'severity':x[4],'message':x[5],'logdata':'|'.join(x[6:])})
 return result
for p in sorted((root/'inputs').glob('*.conf')):
 native_path=raw/(p.stem+'.native.txt')
 if not native_path.exists(): native_path=root/'raw/before'/(p.stem+'.native.txt')
 n=parse(native_path);r=parse(raw/(p.stem+'.rust.txt'));records[p.name]={'native':n,'rust':r};stats['loads']+=1
 assert n['load']==r['load'],p.name
 if p.name.startswith('26_'):assert n['load']=='error',p.name
 else:assert n['load']=='ok',p.name
 if n['load']=='error':stats['rejected']+=1;continue
 stats['accepted']+=1
 assert [t['method'] for t in n['transactions']]==[t['method'] for t in r['transactions']]==['PATCH','GET','PATCH']
 stats['transactions_per_client']+=3
 for nt,rt in zip(n['transactions'],r['transactions']):
  assert nt['raw_returns']==['uri=1','headers=1','body=1']
  assert rt['raw_returns']==['headers=Ok(Continue)','body=Ok(Continue)']
  assert len(nt['messages'])==len(rt['messages'])
  for nm,rm in zip(nt['messages'],rt['messages']):
   stats['message_pairs']+=1
   if nm==rm:stats['exact_message_pairs']+=1
   elif {k:v for k,v in nm.items() if k!='severity'}=={k:v for k,v in rm.items() if k!='severity'}:
    stats['severity_only_differences']+=1
    assert nm['severity']=='0' and rm['severity']=='absent',(p.name,nm,rm)
   else:stats['other_differences']+=1
 # known-answer method and fresh-state controls, not just equality
 if p.name.startswith('public-patch'):
  assert len(n['transactions'][1]['messages'])==0
  expect='pear=;plum='+('0' if 'zero' in p.name else '255')
  assert [t['messages'][0]['logdata'] for t in n['transactions'][::2]]==[expect]*2
  assert n['transactions'][0]['messages']==n['transactions'][2]['messages']
 if p.name=='rule-8.conf':
  assert n['transactions'][0]['messages'][0]['severity']=='8'
  assert n['transactions'][1]['messages'][0]['logdata']=='pear=;plum=255'
  assert n['transactions'][0]['messages'][1]['logdata']=='pear=;plum=8'
assert stats['other_differences']==0
(root/(stage+'-normalized.json')).write_text(json.dumps(records,indent=2)+'\n')
(root/(stage+'-summary.json')).write_text(json.dumps(stats,indent=2)+'\n')
print(json.dumps(stats))
