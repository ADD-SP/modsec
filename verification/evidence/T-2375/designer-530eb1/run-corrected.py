from pathlib import Path
import subprocess,sys,json,hashlib
p=Path(__file__).resolve().parent
endpoint,binary=sys.argv[1:]
out=p/endpoint;out.mkdir(exist_ok=True)
before=json.loads((p/('physical-inputs.json' if endpoint=='before' else 'corrected-restored-physical-inputs.json')).read_text())
for name,meta in before.items():
 x=Path(name);assert x.stat().st_ino==meta['inode'] and x.stat().st_dev==meta['device'] and hashlib.sha256(x.read_bytes()).hexdigest()==meta['sha256']
for f in sorted((p/'fixtures').glob('*.conf')):
 if f.name=='included-invalid.conf':continue
 clients=[('rust',binary)] if endpoint!='before' else [('rust',binary),('native',str(p/'native'))]
 for side,exe in clients:
  if (out/(f.stem+'.'+side+'.stdout')).exists():continue
  r=subprocess.run([exe,str(f),str(p/'inputs.tsv')],capture_output=True)
  (out/(f.stem+'.'+side+'.stdout')).write_bytes(r.stdout)
  (out/(f.stem+'.'+side+'.stderr')).write_bytes(r.stderr)
  if r.returncode:raise RuntimeError((f.name,side,r.returncode))
print(endpoint, 'completed')
