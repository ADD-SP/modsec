from pathlib import Path
import subprocess,hashlib,json
p=Path(__file__).resolve().parent
manifest={}
for f in sorted((p/'fixtures').glob('*.conf')):
 manifest[f.name]=hashlib.sha256(f.read_bytes()).hexdigest()
 for mode in ['native','pre','post']:
  exe=p/'native' if mode=='native' else p/('target-'+mode)/'debug/examples/t1668_pair'
  r=subprocess.run([str(exe),str(f),str(p/'transactions.txt')],capture_output=True)
  out=p/'raw'/mode;out.mkdir(exist_ok=True)
  (out/(f.stem+'.out')).write_bytes(r.stdout);(out/(f.stem+'.err')).write_bytes(r.stderr);(out/(f.stem+'.exit')).write_text(str(r.returncode))
  assert hashlib.sha256(f.read_bytes()).hexdigest()==manifest[f.name]
(p/'fixtures.sha256.json').write_text(json.dumps(manifest,indent=2))
