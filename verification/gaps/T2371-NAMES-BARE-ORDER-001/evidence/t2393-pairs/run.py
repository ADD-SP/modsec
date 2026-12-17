from pathlib import Path
import sys,json,subprocess,hashlib
p=Path(__file__).parent
label,rust,native=sys.argv[1:]
identity={}
for name in json.loads((p/'fixtures.json').read_text()):
 for ext in ['.conf','.tsv']:
  f=p/(name+ext);s=f.stat();identity[f.name]={'device':s.st_dev,'inode':s.st_ino,'size':s.st_size,'sha256':hashlib.sha256(f.read_bytes()).hexdigest()}
 for engine,client in [('rust',rust),('native',native)]:
  r=subprocess.run([client,str(p/(name+'.conf')),str(p/(name+'.tsv'))],capture_output=True)
  (p/label/(name+'.'+engine+'.raw')).write_bytes(r.stdout)
  (p/label/(name+'.'+engine+'.stderr')).write_bytes(r.stderr)
  if r.returncode: raise RuntimeError((name,engine,r.returncode))
(p/label/'identity.json').write_text(json.dumps(identity,indent=2)+'\n')
print(label,'completed',len(json.loads((p/'fixtures.json').read_text())),'configurations')
