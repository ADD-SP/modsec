from pathlib import Path
import subprocess,json,hashlib
root=Path(__file__).resolve().parent
base=root.parent
native=base/'t1745-native'
commands=json.loads((native/'commands.json').read_text())
index=[]
for version in ['before','after']:
 for route in ['composed','legacy','stream']:
  for c in commands:
   argv=[str(base/f'target-{version}'/'debug/examples/t1745_measure'),c['mode'],route]+c['argv'][2:]
   r=subprocess.run(argv,cwd=native,capture_output=True)
   key=f"{version}-{route}-{c['case']}-{c['mode']}"
   (root/'raw'/f'{key}.stdout').write_bytes(r.stdout)
   (root/'raw'/f'{key}.stderr').write_bytes(r.stderr)
   index.append(dict(key=key,version=version,route=route,case=c['case'],mode=c['mode'],argv=argv,cwd=str(native),exit=r.returncode))
(root/'rust-commands.json').write_text(json.dumps(index,indent=2)+'\n')
(root/'fixture-hashes.json').write_text(json.dumps({p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted((native/'fixtures').glob('*'))},indent=2)+'\n')
print('runs',len(index),'nonzero',sum(c['exit']!=0 for c in index))
