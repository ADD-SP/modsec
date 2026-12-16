from pathlib import Path
import subprocess,json
root=Path(__file__).resolve().parent
manifest=json.loads((root/'manifest.json').read_text())
out=root/'raw';out.mkdir(exist_ok=True)
norm={}
for name,c in manifest.items():
 cmd=['/tmp/native-fruit-client',*c['paths'],'--',*c['methods']]
 p=subprocess.run(cmd,cwd=root,text=True,capture_output=True)
 (out/(name+'.stdout.jsonl')).write_text(p.stdout)
 (out/(name+'.stderr')).write_text(p.stderr)
 records=[json.loads(line) for line in p.stdout.splitlines()]
 norm[name]={'command':cmd,'exit':p.returncode,'records':records}
(root/'normalized.json').write_text(json.dumps(norm,indent=2)+'\n')
for name,c in norm.items():
 loads=[(r['rc'],r['error']) for r in c['records'] if r['kind']=='load']
 tx=[];active=None
 for r in c['records']:
  if r['kind']=='begin': active={'method':r['method'],'host':[],'retained':[]};tx.append(active)
  elif r['kind'] in ('host','retained'):active[r['kind']].append((r['id'],r['message'],r['data']))
 print(name,'loads=',loads,'tx=',tx)
