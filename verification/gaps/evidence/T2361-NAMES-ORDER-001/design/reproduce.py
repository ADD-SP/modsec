from pathlib import Path
import subprocess, json, hashlib, sys
p=Path(__file__).resolve().parent; checkout=Path(sys.argv[1]); label=sys.argv[2] if len(sys.argv)>2 else 'reproduced'; out=p/label;out.mkdir(exist_ok=True)
# Checkout must be disposable. Product source is never edited; only client added.
(checkout/'crates/modsec/examples/t2373_pair.rs').write_bytes((p/'client.rs').read_bytes())
with (out/'build.log').open('w') as log:
 subprocess.run(['cargo','build','--locked','-p','modsec','--example','t2373_pair'],cwd=checkout,stdout=log,stderr=log,check=True)
flags=subprocess.check_output(['pkg-config','--cflags','--libs','modsecurity'],text=True).split()
subprocess.run(['g++','-std=c++17',str(p/'native.cpp'),*flags,'-o',str(out/'native')],check=True)
records={}
for cfg in ['trace','labels']:
 files=[p/(cfg+'.conf'),p/'trace.uris']
 def ident():
  return [dict(path=str(f),dev=f.stat().st_dev,inode=f.stat().st_ino,sha256=hashlib.sha256(f.read_bytes()).hexdigest()) for f in files]
 before=ident();obs={}
 for side,cmd,cwd in [('native',[str(out/'native')],None),('rust',['cargo','run','--locked','-q','-p','modsec','--example','t2373_pair','--'],checkout)]:
  with (out/(cfg+'.'+side+'.stdout')).open('w') as stdout,(out/(cfg+'.'+side+'.stderr')).open('w') as stderr:
   subprocess.run(cmd+list(map(str,files)),cwd=cwd,stdout=stdout,stderr=stderr,check=True)
  obs[side]=[l.split('\t')[1:] for l in (out/(cfg+'.'+side+'.stdout')).read_text().splitlines() if l.startswith('OBS\t')]
 assert before==ident()
 records[cfg]=dict(identity=before,observations=obs)
(out/'normalized.json').write_text(json.dumps(records,indent=2))
print(out/'normalized.json')
