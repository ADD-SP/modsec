from pathlib import Path
import json,hashlib,subprocess,sys
p=Path(__file__).resolve().parent
root=p.parent; stage=sys.argv[1]
source=Path(sys.argv[2]).resolve() if len(sys.argv)>2 else root/'source'
sha=subprocess.check_output(['git','rev-parse','HEAD'],cwd=source,text=True).strip()
out=p/stage;out.mkdir(exist_ok=True)
(out/'endpoint.txt').write_text(sha+'\n')
records=[]
def ident(path):
 s=path.stat();return {'path':str(path),'device':s.st_dev,'inode':s.st_ino,'bytes':s.st_size,'sha256':hashlib.sha256(path.read_bytes()).hexdigest()}
for case,cfg,inputs in json.loads((p/'cases.json').read_text()):
 paths=[p/cfg,p/inputs]; initial=[ident(x) for x in paths]
 for side,bin in [('native',root/'native'),('rust',source/'target/debug/examples/t2268_pair')]:
  args=[str(bin)]+[str(x) for x in paths]
  r=subprocess.run(args,capture_output=True)
  (out/(case+'.'+side+'.stdout')).write_bytes(r.stdout)
  (out/(case+'.'+side+'.stderr')).write_bytes(r.stderr)
  current=[ident(x) for x in paths]
  assert current==initial
  records.append({'case':case,'side':side,'argv':args,'exit':r.returncode,'files':current})
  assert r.returncode==0,(case,side,r.stderr[:300])
(out/'runs.json').write_text(json.dumps(records,indent=2)+'\n')
print(stage,sha,len(records),'consumer runs')
