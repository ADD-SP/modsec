from pathlib import Path
import sys,json,subprocess,hashlib
p=Path(__file__).resolve().parent
label=sys.argv[1]; rust=sys.argv[2]; native=sys.argv[3]
out=p/label;out.mkdir(exist_ok=True)
records=[];identities=[]
for c in json.loads((p/'inputs.json').read_text()):
 f=p/'fixtures'/(c['name']+'.conf'); st=f.stat(); identities.append(dict(name=c['name'],path=str(f),inode=st.st_ino,device=st.st_dev,sha256=hashlib.sha256(f.read_bytes()).hexdigest()))
 r={**c,'observations':{},'statuses':{},'argv':{}}
 for engine,exe in [('rust',rust),('native',native)]:
  args=[exe,str(f),c['uri'],*c['methods']]; x=subprocess.run(args,capture_output=True)
  (out/(c['name']+'.'+engine+'.stdout')).write_bytes(x.stdout);(out/(c['name']+'.'+engine+'.stderr')).write_bytes(x.stderr)
  lines=x.stdout.decode().splitlines();obs=[s for s in lines if s.startswith('OBS ')]
  (out/(c['name']+'.'+engine+'.obs')).write_text('\n'.join(obs)+'\n')
  r['observations'][engine]=obs;r['statuses'][engine]=x.returncode;r['argv'][engine]=args
 r['equal']=r['observations']['rust']==r['observations']['native'];records.append(r)
(out/'physical-files.json').write_text(json.dumps(identities,indent=2)+'\n');(out/'comparison.json').write_text(json.dumps(records,indent=2)+'\n')
for r in records: print(r['name'],r['statuses'],'rows',len(r['observations']['rust']),len(r['observations']['native']),'equal',r['equal'])
