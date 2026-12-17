"""Compare parsed records without weakening native structural expectations."""
import json
from pathlib import Path
p=Path(__file__).resolve().parent
def unique(items):
 d={}
 for k,v in items:
  assert k not in d
  d[k]=v
 return d
cases=[x.split('\t') for x in (p/'fixtures/cases.tsv').read_text().splitlines() if x.split('\t')[1]=='AZ']
native=[r for r in json.loads((p/'native.normalized.json').read_text()) if r['transaction']['unique_id'] in {c[0] for c in cases}]
rust=[json.loads(x,object_pairs_hook=unique) for x in (p/'raw/rust-after.stdout').read_text().splitlines() if x.strip()]
statuses=(p/'raw/rust-after.stderr').read_text()
# Bind by observed identity, never by output position or fabricated wrappers.
byid={r.get('transaction',{}).get('unique_id',r.get('transaction_id')):r for r in rust}
assert len(byid)==len(rust)
sids={};times={};rn=[];differences=[]
for n,(ident,parts,*_) in zip(native,cases):
 r=byid.get(ident)
 if r is not None:
  t=r.get('transaction',{})
  if 'server_id' in t:
   sids.setdefault(t['server_id'],f'<server-{len(sids)}>');t['server_id']=sids[t['server_id']]
  if 'time_stamp' in t:
   times.setdefault(t['time_stamp'],f'<time-{len(times)}>');t['time_stamp']=times[t['time_stamp']]
  # Flat timestamp is not silently renamed into native time_stamp or moved into transaction.
  rn.append(r)
 def same(a,b):
  if type(a) is not type(b): return False
  if isinstance(a,dict): return a.keys()==b.keys() and all(same(v,b[k]) for k,v in a.items())
  if isinstance(a,list): return len(a)==len(b) and all(same(x,y) for x,y in zip(a,b))
  return a==b
 if not same(n,r):
  differences.append({'id':ident,'parts':parts,'native':n,'rust':r,'status':[s for s in statuses.splitlines() if s.startswith(f'tx={ident} serialize=')]})
(p/'rust-after.normalized.json').write_text(json.dumps(rn,indent=2)+'\n')
summary={'stage':'after','sha':'10dce0ad7455d13a64d7257d7d9e52291377a302','fixture_cases':len(cases),'native_records':len(native),'rust_records':len(rust),'differences':differences,'compatible_after_normalization':not differences,'normalization':'Native existing equality-preserving time_stamp/server_id tokens retained. Rust matching native keys only receive equality-preserving tokens. No field renames, scalar coercions, invented fields or dropped differences.'}
(p/'after-comparison.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps({k:v for k,v in summary.items() if k!='differences'}))
