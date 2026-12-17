from pathlib import Path
import json
p=Path(__file__).parent
def records(f):
 out=[]
 for l in f.read_text().splitlines():
  if not l.startswith('MSG\t'):continue
  a=l.split('\t');out.append(a[1:4]+[bytes.fromhex(x).decode() for x in a[4:]])
 return out
summary={}
for config in ('original1061','reduced1063','matrix'):
 n=records(p/f'{config}.native.raw');(p/f'{config}.native.normalized.json').write_text(json.dumps(n,indent=2)+'\n')
 for endpoint in ('before','after'):
  path=p/f'{config}.{endpoint}.raw'
  if not path.exists():continue
  r=records(path)
  diff=[dict(index=i,rust=a,native=b) for i,(a,b) in enumerate(zip(r,n)) if a!=b]
  result=dict(rust_records=len(r),native_records=len(n),ordered_ids_equal=[a[:3] for a in r]==[a[:3] for a in n],differences=diff)
  summary[f'{config}.{endpoint}']=result
  (p/f'{config}.{endpoint}.normalized.json').write_text(json.dumps(r,indent=2)+'\n')
(p/'comparison.json').write_text(json.dumps(summary,indent=2)+'\n')
for name,s in summary.items(): print(name,'records',s['rust_records'],s['native_records'],'ID/order equality',s['ordered_ids_equal'],'different records',len(s['differences']))
