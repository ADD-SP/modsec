from pathlib import Path
import json,hashlib,subprocess,shutil
p=Path(__file__).resolve().parent
source=p.parent/'source';out=p/'after-production';out.mkdir(exist_ok=True)
sha=subprocess.check_output(['git','rev-parse','HEAD'],cwd=source,text=True).strip()
assert sha=='ca2aadfda950608f7220fee9dd4c6fdcb2311811'
(out/'endpoint.txt').write_text(sha+'\n')
before=json.loads((p/'before/runs.json').read_text()); records=[];restored=[]
def ident(path):
 s=path.stat();return {'path':str(path),'device':s.st_dev,'inode':s.st_ino,'bytes':s.st_size,'sha256':hashlib.sha256(path.read_bytes()).hexdigest()}
for case,cfg,inputs in json.loads((p/'cases.json').read_text()):
 paths=[p/cfg,p/inputs];initial=[ident(x) for x in paths]
 old=next(r for r in before if r['case']==case and r['side']=='rust')
 for prev,now in zip(old['files'],initial):
  assert prev['sha256']==now['sha256'] and prev['bytes']==now['bytes']
  restored.append({'case':case,'before':prev,'restored':now,'byte_identity':True,'historical_physical_continuity':'NOT AVAILABLE: turn workspace reset; archive restoration'})
 args=[str(source/'target/debug/examples/t2268_pair')]+[str(x) for x in paths]
 r=subprocess.run(args,capture_output=True)
 (out/(case+'.rust.stdout')).write_bytes(r.stdout);(out/(case+'.rust.stderr')).write_bytes(r.stderr)
 assert initial==[ident(x) for x in paths]
 records.append({'case':case,'side':'rust','argv':args,'exit':r.returncode,'files':initial})
 assert r.returncode==0,(case,r.stderr[:300])
 # Reuse original actual native measurement. No native binary executed for AFTER.
 for ext in ['stdout','stderr']:
  shutil.copyfile(p/'before'/(case+'.native.'+ext),out/(case+'.native.'+ext))
 records.append({'case':case,'side':'native','measurement':'REUSED BEFORE; NOT RERUN','original':next(r for r in before if r['case']==case and r['side']=='native')})
(out/'runs.json').write_text(json.dumps(records,indent=2)+'\n')
(out/'restoration.json').write_text(json.dumps(restored,indent=2)+'\n')
print('AFTER',sha,len(records)//2,'Rust consumers; native original records reused explicitly; byte identity verified; historical inode continuity unavailable')
