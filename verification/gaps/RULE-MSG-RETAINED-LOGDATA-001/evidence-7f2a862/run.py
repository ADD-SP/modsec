import subprocess, pathlib, hashlib,json
p=pathlib.Path('/tmp/t1645-measure'); manifest=[]
for fixture in sorted((p/'fixtures').glob('*.conf')):
 data=fixture.read_bytes();manifest.append({'path':str(fixture),'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()})
 for side,exe in [('native',p/'native'),('before',pathlib.Path('/tmp/t1645-target-before/debug/examples/t1645_measure')),('after',pathlib.Path('/tmp/t1645-target-after/debug/examples/t1645_measure'))]:
  r=subprocess.run([str(exe),str(fixture)],capture_output=True)
  stem=p/'raw'/f'{fixture.stem}.{side}'
  stem.with_suffix(stem.suffix+'.stdout').write_bytes(r.stdout)
  stem.with_suffix(stem.suffix+'.stderr').write_bytes(r.stderr)
  stem.with_suffix(stem.suffix+'.exit').write_text(str(r.returncode)+'\n')
(p/'fixtures-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
