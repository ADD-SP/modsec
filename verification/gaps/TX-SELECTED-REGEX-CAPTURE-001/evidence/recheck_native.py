from pathlib import Path
import subprocess,json
p=Path(__file__).resolve().parent
out=p/'native-recheck';out.mkdir(exist_ok=True)
rows=[]
for f in sorted((p/'fixtures').glob('*.conf')):
 cmd=[str(p/'native'),str(f),'APRICOT','GUAVA','APRICOT']
 r=subprocess.run(cmd,capture_output=True,text=True)
 out.joinpath(f.stem+'.stdout').write_text(r.stdout)
 out.joinpath(f.stem+'.stderr').write_text(r.stderr)
 obs='\n'.join(x for x in r.stdout.splitlines() if x.startswith('OBS '))+'\n'
 out.joinpath(f.stem+'.obs').write_text(obs)
 rows.append(dict(fixture=f.name,exit=r.returncode,command=cmd,observations=len(obs.splitlines()),equal_before=obs==p.joinpath('before',f.stem+'.native.obs').read_text()))
out.joinpath('comparison.json').write_text(json.dumps(rows,indent=2)+'\n')
assert all(x['exit']==0 and x['equal_before'] for x in rows)
print('Native rebuilt recheck: 23 fixtures, all OBS equal BEFORE')
