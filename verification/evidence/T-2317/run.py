import subprocess, pathlib, json, hashlib, sys
root=pathlib.Path(__file__).resolve().parent
out=root/'raw'/sys.argv[1]; out.mkdir(exist_ok=True)
clients={'native':'/tmp/t2317-pairs/native','rust':'/tmp/t2317-pairs/target/debug/examples/t2317_pair'}
manifest=[]
for p in sorted((root/'inputs').glob('*.conf')):
 h=hashlib.sha256(p.read_bytes()).hexdigest(); stat=p.stat()
 for name,exe in clients.items():
  if len(sys.argv)>2 and name!='rust': continue
  before=hashlib.sha256(p.read_bytes()).hexdigest()
  run=subprocess.run([exe,str(p)],capture_output=True,text=True)
  (out/(p.stem+'.'+name+'.txt')).write_text(run.stdout)
  (out/(p.stem+'.'+name+'.stderr')).write_text(run.stderr)
  assert run.returncode==0,(p,name,run.returncode)
  assert before==h==hashlib.sha256(p.read_bytes()).hexdigest()
  manifest.append({'file':p.name,'path':str(p),'device':stat.st_dev,'inode':stat.st_ino,'sha256':h,'client':name,'returncode':run.returncode})
(out/'physical-inputs.json').write_text(json.dumps(manifest,indent=2)+'\n')
print('completed',len(manifest),'client/fixture measurements')
