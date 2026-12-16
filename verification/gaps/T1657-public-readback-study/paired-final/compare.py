from pathlib import Path
from collections import defaultdict
import json
p=Path(__file__).parent
def read(name):
 d=defaultdict(lambda: {'messages':[],'retained':{}})
 for line in p.joinpath(name+'.out').read_text().splitlines():
  f=line.split('\t')
  if f[0]=='MSG':d[f[1]]['messages'].append([int(f[2]),bytes.fromhex(f[3]).decode(),bytes.fromhex(f[4]).decode()])
  if f[0]=='RETAIN':d[f[1]]['retained'][f[2]]=bytes.fromhex(f[3]).decode()
 return d
native=read('native');reports={}
for name in ['before','exact','fixed']:
 actual=read(name);diff=[]
 for label,n in native.items():
  r=actual[label]
  if n!=r:diff.append({'case':label,'native':n,'rust':r})
 reports[name]={'cases':len(native),'equal':len(native)-len(diff),'differences':diff}
 p.joinpath(name+'-normalized.json').write_text(json.dumps(actual,indent=2))
 print(name,'cases',len(native),'equal',len(native)-len(diff))
 for x in diff:
  if x['case'].endswith('marigold'):
   print(x['case'],'native-retained',x['native']['retained'],'rust-retained',x['rust']['retained'],'native-ids',[m[0] for m in x['native']['messages']],'rust-ids',[m[0] for m in x['rust']['messages']])
p.joinpath('native-normalized.json').write_text(json.dumps(native,indent=2))
p.joinpath('comparison.json').write_text(json.dumps(reports,indent=2))
