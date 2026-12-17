from pathlib import Path
import subprocess,json,sys,hashlib
p=Path(__file__).resolve().parent
label=sys.argv[1]; rust=Path(sys.argv[2]).resolve(); out=p/label;out.mkdir(exist_ok=True)
records={}; statuses=[]
for fixture in sorted((p/'fixtures').glob('*.conf')):
 for engine,binary in [('rust',rust),('native',p/'native')]:
  if label!='before' and engine=='native':continue
  cmd=[str(binary),str(fixture),'APRICOT','GUAVA','APRICOT']
  r=subprocess.run(cmd,capture_output=True,text=True)
  stem=fixture.stem+'.'+engine
  out.joinpath(stem+'.stdout').write_text(r.stdout);out.joinpath(stem+'.stderr').write_text(r.stderr)
  obs=[s for s in r.stdout.splitlines() if s.startswith('OBS ')]
  out.joinpath(stem+'.obs').write_text('\n'.join(obs)+'\n')
  statuses.append({'fixture':fixture.name,'sha256':hashlib.sha256(fixture.read_bytes()).hexdigest(),'engine':engine,'command':cmd,'exit':r.returncode,'observations':len(obs)})
  records[(fixture.stem,engine)]=obs
out.joinpath('statuses.json').write_text(json.dumps(statuses,indent=2)+'\n')
summary=[]
for f in sorted((p/'fixtures').glob('*.conf')):
 a=out.joinpath(f.stem+'.rust.obs').read_text().splitlines()
 b=p.joinpath('before',f.stem+'.native.obs').read_text().splitlines()
 summary.append({'fixture':f.name,'rust_rows':len(a),'native_rows':len(b),'ordered_equal':a==b,'unequal_positions':sum(x!=y for x,y in zip(a,b))+abs(len(a)-len(b))})
out.joinpath('comparison.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
assert all(s['exit']==0 for s in statuses)
