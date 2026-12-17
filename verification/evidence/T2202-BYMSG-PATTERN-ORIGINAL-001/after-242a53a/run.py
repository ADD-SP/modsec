from pathlib import Path
import subprocess,json,hashlib,sys
p=Path(__file__).parent; endpoint,checkout=sys.argv[1:];out=p/endpoint;out.mkdir(exist_ok=True)
commands=[];summary=[]
for rule in sorted((p/'fixtures').glob('*.conf')):
 inputs=rule.parent/('altered.tsv' if rule.name.startswith('altered') else 'target.tsv')
 identities=[{'path':str(f),'dev':f.stat().st_dev,'ino':f.stat().st_ino,'sha256':hashlib.sha256(f.read_bytes()).hexdigest()} for f in [rule,inputs]]
 obs={}
 # Reference first, then Rust. Both read same immutable physical files.
 for engine in ['native','rust']:
  cmd=[str(p/'native')] if engine=='native' else ['cargo','run','--quiet','--locked','-p','modsec','--example','t2202_pair','--']
  cmd += [str(rule),str(inputs)]
  r=subprocess.run(cmd,cwd=checkout,text=True,capture_output=True)
  (out/(rule.stem+'.'+engine+'.stdout')).write_text(r.stdout)
  (out/(rule.stem+'.'+engine+'.stderr')).write_text(r.stderr)
  obs[engine]=[x for x in r.stdout.splitlines() if x.startswith('OBS ')]
  (out/(rule.stem+'.'+engine+'.obs')).write_text('\n'.join(obs[engine])+'\n')
  commands.append({'argv':cmd,'cwd':checkout,'exit':r.returncode,'engine':engine,'fixture':rule.name})
  assert r.returncode==0,(engine,rule,r.stderr)
 assert identities==[{'path':str(f),'dev':f.stat().st_dev,'ino':f.stat().st_ino,'sha256':hashlib.sha256(f.read_bytes()).hexdigest()} for f in [rule,inputs]]
 summary.append({'fixture':rule.name,'identities':identities,'native_rows':len(obs['native']),'rust_rows':len(obs['rust']),'equal':obs['native']==obs['rust']})
(out/'commands.json').write_text(json.dumps(commands,indent=2)+'\n');(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps([{k:v for k,v in s.items() if k!='identities'} for s in summary],indent=2))
