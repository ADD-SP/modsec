from pathlib import Path
import json,tarfile,hashlib
p=Path(__file__).resolve().parent
changes=[]
for item in json.loads((p/'before-results/summary.json').read_text()):
 k=item['key']; b=json.loads((p/'before-results'/(k+'.normalized.json')).read_text()); a=json.loads((p/'after3-results'/(k+'.normalized.json')).read_text()); assert a['native']==b['native']
 for i in range(item['transactions']):
  rows=lambda d,s:[r for r in d[s] if r[0]==str(i)]
  br,ar,n=rows(b,'rust'),rows(a,'rust'),rows(a,'native')
  if br!=ar: changes.append(dict(key=k,index=i,before_equal=br==n,after_equal=ar==n,native=n,rust_before=br,rust_after3=ar))
(p/'endpoint3-changes.json').write_text(json.dumps(changes,indent=2))
print(dict(changed=len(changes),regressed=sum(r['before_equal'] and not r['after_equal'] for r in changes),fixed=sum(not r['before_equal'] and r['after_equal'] for r in changes)))
