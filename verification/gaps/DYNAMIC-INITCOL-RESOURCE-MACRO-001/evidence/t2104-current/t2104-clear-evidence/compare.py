import json
from pathlib import Path
p=Path(__file__).parent
def read(path,native):
 out={};case=None;tx=None
 for line in path.read_text().splitlines():
  f=line.split('\t')
  if f[0]=='CASE':case=f[1];out[case]={'transactions':{}}
  elif f[0]=='LOAD':out[case]['load']=f[1:]
  elif f[0]=='TX':tx=out[case]['transactions'][f[1]]={'messages':[],'returns':{},'raw':[]}
  elif f[0] in ('RETURN','KEY','HEADER_RETURN','MSG'):
   tx['raw'].append(f)
   if f[0]=='MSG':tx['messages'].append(f[1:])
   if f[0]=='RETURN':tx['returns'][f[1]]=f[2]
 return out
n=read(p/'native.raw.tsv',True);r=read(p/'rust-clear-before.raw.tsv',False)
summary={}
for c,a in n.items():
 diffs=[];same=0;phase=0
 for name,t in a['transactions'].items():
  u=r[c]['transactions'][name]
  m=t['messages']==u['messages'];v=all(t['returns'][k]=='1' and u['returns'][k]=='Ok(Continue)' for k in ('connection','headers','body'))
  same+=m;phase+=v
  if not(m and v):diffs.append(name)
 summary[c]={'transactions':len(a['transactions']),'messages_equal':same,'successful_phase_pairs':phase,'differing_transactions':diffs}
(p/'native.normalized.json').write_text(json.dumps(n,indent=2)+'\n');(p/'rust-before.normalized.json').write_text(json.dumps(r,indent=2)+'\n');(p/'comparison-before.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary))
assert summary['bare']['messages_equal']==8
assert summary['mixed']['messages_equal']==8
assert all(summary[c]['messages_equal']==14 for c in ('prefix','literal','tx'))
