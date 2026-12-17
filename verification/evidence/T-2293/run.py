import subprocess,json,hashlib
from pathlib import Path
import sys
p=Path(__file__).resolve().parent
rust=Path(sys.argv[1] if len(sys.argv)>1 else str(p/'rust-before'))
label=sys.argv[2] if len(sys.argv)>2 else 'before'
out=p/label;out.mkdir(exist_ok=True)
records=[]
for f in sorted((p/'inputs').glob('*.conf')):
 row={'input':f.name,'sha256':hashlib.sha256(f.read_bytes()).hexdigest()}
 for impl,exe in [('native',p/'native'),('rust',rust)]:
  r=subprocess.run([str(exe),str(f)],capture_output=True,text=True)
  assert r.returncode==0,(f.name,impl,r.returncode,r.stderr[:200])
  (out/(f.stem+'.'+impl+'.txt')).write_text(r.stdout)
  assert not r.stderr,(f.name,impl,r.stderr[:200])
  lines=r.stdout.splitlines();txs=[]
  for line in lines:
   if line.startswith('tx|'): txs.append({'method':line.split('|')[1],'messages':[]})
   if line.startswith('message|'):
    _,i,rid,phase,sev,msg,data=line.split('|')
    txs[-1]['messages'].append({'index':int(i),'id':int(rid),'phase':int(phase),'severity':sev,'message':msg,'data':data})
  row[impl]={'load':lines[0].split('|')[1],'transactions':txs}
 # Message severity absence is preserved in actual records; additional comparison
 # maps absence to native zero solely for default omission and marks the projection.
 a=row['native'];b=row['rust']
 row['load_equal']=a['load']==b['load']
 row['messages_exact_equal']=a==b
 bn=json.loads(json.dumps(b))
 for tx in bn['transactions']:
  for m in tx['messages']:
   if m['severity']=='absent':m['severity']='0'
 row['messages_equal_absent_as_zero']=a==bn
 records.append(row)
(out/'records.json').write_text(json.dumps(records,indent=2)+'\n')
if label!='before':
 baseline=json.loads((p/'before/records.json').read_text())
 assert {r['input']:r['sha256'] for r in records}=={r['input']:r['sha256'] for r in baseline},'physical input content changed'
summary={'inputs':len(records),'load_mismatches':[r['input'] for r in records if not r['load_equal']], 'message_mismatches_with_absent_as_zero':[r['input'] for r in records if not r['messages_equal_absent_as_zero']], 'exact_message_mismatch_count':sum(not r['messages_exact_equal'] for r in records)}
(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
