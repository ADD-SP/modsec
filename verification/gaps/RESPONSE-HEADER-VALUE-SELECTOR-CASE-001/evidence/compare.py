from pathlib import Path
import json
p=Path(__file__).parent
def parse(path):
 out={};case=None;snap=None
 for line in path.read_text().splitlines():
  x=line.split('\t')
  if x[0]=='LOAD':assert x==['LOAD','OK'],x
  elif x[0]=='CASE':case=x[1]
  elif x[0]=='SNAP':snap=x[1];out[case,snap]=[]
  elif x[0]=='MSG':out[case,snap].append(x[1:])
 return out
a=parse(p/'cpp.raw');b=parse(p/'rust.raw');assert a.keys()==b.keys()
index={int(r.split('\t')[0]):r for r in (p/'rule-index.tsv').read_text().splitlines()[1:]}
lines=[]
for key in a:
 av,bv=a[key],b[key]
 assert av[:2]==bv[:2]==[['709998','method-GET','GET'],['709999','uri-fruit','/fruit']],key
 onlya=[x for x in av if x not in bv];onlyb=[x for x in bv if x not in av]
 lines.append({'case':key[0],'snapshot':key[1],'equal':av==bv,'cpp_only':onlya,'rust_only':onlyb,'cpp_ids':[x[0] for x in av],'rust_ids':[x[0] for x in bv]})
(p/'comparison.json').write_text(json.dumps(lines,indent=2)+'\n')
print('Snapshots:',len(lines),'equal:',sum(x['equal'] for x in lines))
for l in lines:
 if not l['equal']:
  print(l['case'],l['snapshot'],'cpp-only',[x[0] for x in l['cpp_only']],'rust-only',[x[0] for x in l['rust_only']])
print('\nUPPER RESPONSE DETAIL')
for k in [('upper-early','request'),('upper-early','response'),('lower-early','response'),('mixed-delayed','response')]:
 print(k)
 for x in a[k]:
  i=int(x[0]);
  if i>=710000:print('CPP',index[i])
 for x in b[k]:
  i=int(x[0]);
  if i>=710000:print('RUST',index[i])
