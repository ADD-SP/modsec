from pathlib import Path
import hashlib,json,subprocess
base=Path(__file__).resolve().parent
manifest=[]
for p in sorted((base/'fixtures').glob('*.conf')):
    r=subprocess.run([str(base/'native'),str(p)],capture_output=True)
    (base/'raw'/f'{p.name}.stdout').write_bytes(r.stdout)
    (base/'raw'/f'{p.name}.stderr').write_bytes(r.stderr)
    manifest.append(dict(file=p.name,sha256=hashlib.sha256(p.read_bytes()).hexdigest(),exit=r.returncode))
(base/'runs.json').write_text(json.dumps(manifest,indent=2)+'\n')
print('runs',len(manifest),'nonzero',sum(x['exit']!=0 for x in manifest))
