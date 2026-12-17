from pathlib import Path
import json
p=Path(__file__).resolve().parent
changes=[]
for item in json.loads((p/'before-results/summary.json').read_text()):
 k=item['key']; b=json.loads((p/'before-results'/(k+'.normalized.json')).read_text()); a=json.loads((p/'after4-results'/(k+'.normalized.json')).read_text()); prev=json.loads((p/'after3-results'/(k+'.normalized.json')).read_text()); assert a['native']==b['native']==prev['native']
 for i in range(item['transactions']):
  rows=lambda d,s:[r for r in d[s] if r[0]==str(i)]
  br,ar,pr,n=rows(b,'rust'),rows(a,'rust'),rows(prev,'rust'),rows(a,'native')
  if br!=ar or pr!=ar: changes.append(dict(key=k,index=i,before_equal=br==n,after3_equal=pr==n,after4_equal=ar==n,native=n,rust_before=br,rust_after3=pr,rust_after4=ar))
(p/'endpoint4-changes.json').write_text(json.dumps(changes,indent=2))
print(dict(changed=len(changes),regressed_vs_before=sum(r['before_equal'] and not r['after4_equal'] for r in changes),fixed_vs_before=sum(not r['before_equal'] and r['after4_equal'] for r in changes),fixed_vs_after3=sum(not r['after3_equal'] and r['after4_equal'] for r in changes)))
