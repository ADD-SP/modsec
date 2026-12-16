from pathlib import Path
import subprocess,json,hashlib
b=Path(__file__).resolve().parent
for revision in ['before','after']:
 d=b/('rust-raw-'+revision);d.mkdir(exist_ok=True)
 runs=[]
 for p in sorted((b/'fixtures').glob('*.conf')):
  r=subprocess.run(['/tmp/t1718-target-'+revision+'/debug/examples/t1718_scratch',str(Path('/tmp/t1718/fixtures')/p.name)],capture_output=True)
  (d/(p.name+'.stdout')).write_bytes(r.stdout);(d/(p.name+'.stderr')).write_bytes(r.stderr)
  runs.append(dict(file=p.name,exit=r.returncode,sha256=hashlib.sha256(p.read_bytes()).hexdigest()))
 (b/('rust-runs-'+revision+'.json')).write_text(json.dumps(runs,indent=2)+'\n')
 print(revision,len(runs),'nonzero',sum(x['exit']!=0 for x in runs))
