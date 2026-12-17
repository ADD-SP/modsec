from pathlib import Path
import subprocess,json,hashlib,tarfile,shutil
p=Path('/tmp/t2373-pair');p.mkdir()
with tarfile.open('/tmp/input.tar.gz') as a:a.extractall(p,filter='data')
sha=subprocess.check_output(['git','rev-parse','HEAD'],cwd='/workspace',text=True).strip()
assert sha=='c2bc0d0dbf20d4ee20ce3a8ff7954c78aaddf0c4',sha
(p/'after6-provenance.txt').write_text(sha+'\nClean disposable job source; warmed Cargo settings; native records reused; no cross-turn inode continuity.\n')
shutil.copyfile(p/'client.rs','/workspace/crates/modsec/examples/t2373_pair.rs')
with (p/'after6-build.log').open('w') as log:
 subprocess.run(['cargo','build','--locked','-p','modsec','--example','t2373_pair'],cwd='/workspace',stdout=log,stderr=log,check=True)
with (p/'after6-run-summary.json').open('w') as log:
 subprocess.run(['python3',str(p/'run_after.py'),'/workspace','after6-results'],stdout=log,check=True)
with (p/'after6-analysis.txt').open('w') as log:
 subprocess.run(['python3',str(p/'analyze.py'),'after6-results'],cwd=p,stdout=log,check=True)
out=p/'after6-design';out.mkdir()
records={}; summary=[]
for cfg in ['trace','labels']:
 files=[p/'design'/(cfg+'.conf'),p/'design/trace.uris']
 def ident():
  return [dict(path=str(f),dev=f.stat().st_dev,inode=f.stat().st_ino,sha256=hashlib.sha256(f.read_bytes()).hexdigest()) for f in files]
 before=ident();obs={}
 for stream in ['stdout','stderr']:
  with (out/(cfg+'.rust.'+stream)).open('w') as f:
   pass
 with (out/(cfg+'.rust.stdout')).open('w') as stdout,(out/(cfg+'.rust.stderr')).open('w') as stderr:
  subprocess.run(['cargo','run','--locked','-q','-p','modsec','--example','t2373_pair','--',*map(str,files)],cwd='/workspace',stdout=stdout,stderr=stderr,check=True)
 for side,path in [('native',p/'design'/(cfg+'.native.stdout')),('rust',out/(cfg+'.rust.stdout'))]:
  obs[side]=[l.split('\t')[1:] for l in path.read_text().splitlines() if l.startswith('OBS\t')]
 assert before==ident()
 diffs=[]
 for i,uri in enumerate(files[1].read_text().splitlines()):
  a=[r for r in obs['native'] if r[0]==str(i)];b=[r for r in obs['rust'] if r[0]==str(i)]
  assert a and b
  if a!=b:diffs.append(dict(index=i,uri=uri,native=a,rust=b))
 records[cfg]=dict(identity=before,observations=obs,differences=diffs)
 summary.append(dict(key=cfg,transactions=8,equal=8-len(diffs),differences=len(diffs)))
(out/'normalized.json').write_text(json.dumps(records,indent=2));(out/'summary.json').write_text(json.dumps(summary,indent=2))
diff=subprocess.check_output(['git','diff','--','crates/modsec/src'],cwd='/workspace',text=True);assert not diff
with tarfile.open('/tmp/after6-source.tar.gz','w:gz') as a:a.add(p,arcname='.')
print(sha);print((p/'after6-results/summary.json').read_text());print(json.dumps(summary))
