from pathlib import Path
import subprocess,json,hashlib
p=Path('/tmp/t2283-evidence')
import sys
label,binary=sys.argv[1:]
results=[]
for conf in sorted((p/'rules').glob('*.conf')):
 name=conf.stem;tsv=p/((name if name.startswith('public-') or name=='controls' else 'expanded')+'.tsv')
 with (p/'raw'/f'{label}-{name}.out').open('w') as out,(p/'raw'/f'{label}-{name}.err').open('w') as err:
  r=subprocess.run([binary,str(conf),str(tsv)],stdout=out,stderr=err)
 results.append({'name':name,'exit':r.returncode})
(p/f'{label}-runs.json').write_text(json.dumps(results,indent=2))
assert all(r['exit']==0 for r in results),results
manifest=[{'path':str(f),'device':f.stat().st_dev,'inode':f.stat().st_ino,'sha256':hashlib.sha256(f.read_bytes()).hexdigest()} for f in sorted(p.glob('*.tsv'))+sorted((p/'rules').glob('*.conf'))]
(p/f'{label}-physical.json').write_text(json.dumps(manifest,indent=2))
print(label,len(results),'invocations exit 0')
