from pathlib import Path
import json,sys
root=Path(__file__).parent
label=sys.argv[1] if len(sys.argv)>1 else 'before'
def read(path):
 snaps={}; cur=None
 for l in path.read_text().splitlines():
  x=l.split('\t')
  if x[0]=='SNAP':cur=(int(x[1]),int(x[2]));snaps[cur]=[]
  else:snaps[cur].append(dict(id=int(x[1]),msg=bytes.fromhex(x[2]).decode(),data=bytes.fromhex(x[3]).decode()))
 return snaps
summary=[]; details=[]
for conf in sorted((root/'rules').glob('*.conf')):
 n=conf.stem
 rust=read(root/f'raw/{label}-{n}.out');native=read(root/f'raw/native-{n}.out')
 assert rust.keys()==native.keys()
 for key in rust:
  if rust[key]!=native[key]: details.append(dict(config=n,tx=key[0],phase=key[1],rust=rust[key],native=native[key]))
 summary.append(dict(config=n,transactions=len(rust)//5,snapshots=len(rust),equal=sum(rust[k]==native[k] for k in rust)))
(root/f'{label}-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
(root/f'{label}-differences.json').write_text(json.dumps(details,indent=2)+'\n')
# Normalize all observations by decoding lossless hex strings; no fields discarded from core ordered comparison.
for side in [label,'native']:
 normalized={}
 for conf in sorted((root/'rules').glob('*.conf')):
  normalized[conf.stem]=[dict(tx=k[0],phase=k[1],messages=v) for k,v in read(root/f'raw/{side}-{conf.stem}.out').items()]
 (root/f'{side}-normalized.json').write_text(json.dumps(normalized,indent=2)+'\n')
# Explicit known-answer assertions separate from pair agreement.
checks=[]
for n in ['public','public-capture']:
 for side in [label,'native']:
  r=read(root/f'raw/{side}-{n}.out')
  def find(key,id): return [m for m in r[key] if m['id']==id]
  checks.append(dict(config=n,side=side,assertion='positive-negative-positive message multiplicity, counter/later state',passed=all(len(find((t,1),225301))==1 for t in [0,2]) and not find((1,1),225301) and all(find((t,2),225302)[0]['data']==f'n={v}' for t,v in [(0,2),(1,0),(2,2)])))
for n in [c.stem for c in (root/'rules').glob('qm-c*-p*.conf') if not c.stem.endswith(('multi','second'))]:
 for side in [label,'native']:
  r=read(root/f'raw/{side}-{n}.out')
  for tx,expected in [(0,(True,True)),(1,(False,False)),(3,(False,False))]:
   ids=[m['id'] for m in r[(tx,3)]]
   checks.append(dict(config=n,side=side,tx=tx,assertion='method/URI/status known answers',passed=((225830 in ids),(225831 in ids))==expected and 225832 in ids))
(root/f'{label}-assertions.json').write_text(json.dumps(checks,indent=2)+'\n')
for s in summary: print(f"{s['config']}: {s['equal']}/{s['snapshots']} snapshots agree")
print('Assertions',sum(x['passed'] for x in checks),'/',len(checks))
