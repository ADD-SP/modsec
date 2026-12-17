from pathlib import Path
import json
p=Path(__file__).resolve().parent
result=[]
for before in json.loads((p/'before-results/summary.json').read_text()):
 key=before['key']; b=json.loads((p/'before-results'/(key+'.normalized.json')).read_text()); a=json.loads((p/'after-results'/(key+'.normalized.json')).read_text())
 assert a['native']==b['native']
 for i in range(before['transactions']):
  rows=lambda d,side:[r for r in d[side] if r[0]==str(i)]
  br,ar,n=rows(b,'rust'),rows(a,'rust'),rows(a,'native')
  if br!=ar:result.append(dict(key=key,index=i,before_equal=br==n,after_equal=ar==n,native=n,rust_before=br,rust_after=ar))
(p/'endpoint-changes.json').write_text(json.dumps(result,indent=2))
print(json.dumps(dict(changed_transactions=len(result),regressed_equal=sum(r['before_equal'] and not r['after_equal'] for r in result),fixed_equal=sum(not r['before_equal'] and r['after_equal'] for r in result))))
