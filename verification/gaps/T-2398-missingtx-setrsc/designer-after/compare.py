import sys,json
from pathlib import Path
out=Path(sys.argv[1]);
def parse(name):
 records=[]
 for line in (out/(name+'.raw')).read_text().splitlines():
  c=line.split('\t'); typ=c[0]
  if typ=='LOAD': records.append(c[:3])
  if typ=='MSG': records.append(c)
  if typ=='PHASE': records.append(c[:4]+['complete' if c[4] in ('1','Ok(Continue)') else c[4]])
 return records
native=parse('native');rust=parse('rust')
(out/'native.normalized.json').write_text(json.dumps(native,indent=2)+'\n')
(out/'rust.normalized.json').write_text(json.dumps(rust,indent=2)+'\n')
configs=[r[1] for r in native if r[0]=='LOAD']
report={}
for name in configs:
 a=[r for r in native if r[1]==name];b=[r for r in rust if r[1]==name]
 report[name]={'equal':a==b,'native_load':a[0][2],'rust_load':b[0][2], 'native_messages':sum(r[0]=='MSG' for r in a),'rust_messages':sum(r[0]=='MSG' for r in b),'native_phases':sum(r[0]=='PHASE' for r in a),'rust_phases':sum(r[0]=='PHASE' for r in b),'rust_errors':[r for r in b if r[0]=='PHASE' and r[-1]!='complete']}
(out/'comparison.json').write_text(json.dumps(report,indent=2)+'\n')
for name,d in report.items(): print(name,d['equal'],d['native_load'],d['rust_load'],d['native_messages'],d['rust_messages'],len(d['rust_errors']))
