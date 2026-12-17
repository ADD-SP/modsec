from pathlib import Path
import sys,json,subprocess,hashlib,shutil
p=Path(__file__).parent
label,client=sys.argv[1:];out=p/label;out.mkdir(exist_ok=True)
old=json.loads((p/'recovered-input-identity.json').read_text());identity={};provenance={}
for name in json.loads((p/'fixtures.json').read_text()):
 for ext in ['.conf','.tsv']:
  f=p/(name+ext);s=f.stat();h=hashlib.sha256(f.read_bytes()).hexdigest();assert h==old[f.name]['sha256']
  identity[f.name]={'device':s.st_dev,'inode':s.st_ino,'size':s.st_size,'sha256':h}
 r=subprocess.run([client,str(p/(name+'.conf')),str(p/(name+'.tsv'))],capture_output=True)
 (out/(name+'.rust.raw')).write_bytes(r.stdout);(out/(name+'.rust.stderr')).write_bytes(r.stderr)
 assert r.returncode==0,(name,r.returncode)
 for suffix in ['.native.raw','.native.stderr']:
  src=p/'after-latest'/(name+suffix);shutil.copyfile(src,out/src.name)
  provenance[src.name]={'source':'after-latest/'+src.name,'sha256':hashlib.sha256(src.read_bytes()).hexdigest(),'new_execution':False}
 for ext in ['.conf','.tsv']:
  f=p/(name+ext);assert hashlib.sha256(f.read_bytes()).hexdigest()==identity[f.name]['sha256']
(out/'identity.json').write_text(json.dumps(identity,indent=2)+'\n')
(out/'native-reuse-provenance.json').write_text(json.dumps(provenance,indent=2)+'\n')
print(label,'completed Rust only',len(json.loads((p/'fixtures.json').read_text())),'configurations; historical native raw copied explicitly')
