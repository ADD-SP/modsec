import sys,json,hashlib,subprocess
from pathlib import Path
root=Path(__file__).resolve().parent
label=sys.argv[1]; rust=Path(sys.argv[2]).resolve(); out=root/('raw-'+label); out.mkdir(exist_ok=True)
def identity(p):
 s=p.stat(); return dict(path=str(p),device=s.st_dev,inode=s.st_ino,sha256=hashlib.sha256(p.read_bytes()).hexdigest())
summary=[]
for config in sorted((root/'fixtures').glob('*.conf')):
 name=config.stem
 inputs=root/'fixtures'/('public.tsv' if name.startswith('public_') else 'altered.tsv' if name.startswith('altered_') else 'new.tsv')
 before=[identity(config),identity(inputs)]
 obs={};rc={}
 for engine,exe in [('native',root/'native'),('rust',rust)]:
  r=subprocess.run([str(exe),str(config),str(inputs)],capture_output=True)
  (out/(name+'.'+engine+'.stdout')).write_bytes(r.stdout);(out/(name+'.'+engine+'.stderr')).write_bytes(r.stderr)
  rc[engine]=r.returncode
  obs[engine]=[x.split('\t')[1:] for x in r.stdout.decode().splitlines() if x.startswith('OBS\t')]
  (out/(name+'.'+engine+'.normalized.json')).write_text(json.dumps(obs[engine],indent=2)+'\n')
 after=[identity(config),identity(inputs)]; assert before==after
 n=len(inputs.read_text().splitlines());equal=[]
 for i in range(n):
  equal.append([x for x in obs['native'] if x[0]==str(i)]==[x for x in obs['rust'] if x[0]==str(i)])
 summary.append(dict(config=name,inputs=inputs.name,physical_before=before,physical_after=after,exit=rc,transactions=n,equal_transactions=sum(equal),equal_by_transaction=equal,events={k:len(v) for k,v in obs.items()}))
(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
for x in summary:print(x['config'],x['exit'],str(x['equal_transactions'])+'/'+str(x['transactions']),x['events'])
