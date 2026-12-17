from pathlib import Path
import subprocess,json,hashlib,sys,shutil
p=Path('/tmp/t2373-pair'); checkout=Path(sys.argv[1]); label=sys.argv[2]; out=p/label; out.mkdir(exist_ok=True)
pairs=[('original','original'),('lower','new'),('literal','new')]+[(n,'extra') for n in ['lower','upper','reset-lower','reset-upper','restricted','labels','literal']]
def identity(path):
 s=path.stat(); return dict(path=str(path),dev=s.st_dev,inode=s.st_ino,size=s.st_size,sha256=hashlib.sha256(path.read_bytes()).hexdigest())
ident=[]; summary=[]
for cfg,inputs in pairs:
 key=cfg+'-'+inputs; files=[p/(cfg+'.conf'),p/(inputs+'.uris')]; before=list(map(identity,files)); obs={}
 for side,cmd in [('native',[str(p/'native')]),('rust',['cargo','run','--locked','-q','-p','modsec','--example','t2373_pair','--'])]:
  cmd+=list(map(str,files))
  if side == 'native':
   # Reuse the original BEFORE measurement; never claim this is a new native run.
   for stream in ['stdout','stderr']:
    shutil.copyfile(p/'before-results'/(key+'.native.'+stream),out/(key+'.native.'+stream))
  else:
   with (out/(key+'.'+side+'.stdout')).open('w') as stdout,(out/(key+'.'+side+'.stderr')).open('w') as stderr:
    result=subprocess.run(cmd,cwd=checkout,stdout=stdout,stderr=stderr)
   assert result.returncode==0,(key,side,result.returncode)
  text=(out/(key+'.'+side+'.stdout')).read_text(); rows=[line.split('\t')[1:] for line in text.splitlines() if line.startswith('OBS\t')];obs[side]=rows
  assert len([r for r in rows if r[2] in ['236100','225500']])==len(files[1].read_text().splitlines())
  assert len([r for r in rows if r[2] in ['236101','225501']])==len(files[1].read_text().splitlines())
 after=list(map(identity,files));assert before==after;ident.append(dict(key=key,before=before,after=after))
 count=len(files[1].read_text().splitlines()); diff=[]
 for i in range(count):
  a=[r for r in obs['native'] if r[0]==str(i)];b=[r for r in obs['rust'] if r[0]==str(i)]
  if a!=b:diff.append(dict(index=i,uri=files[1].read_text().splitlines()[i],native=a,rust=b))
 (out/(key+'.normalized.json')).write_text(json.dumps(obs,indent=2));(out/(key+'.differences.json')).write_text(json.dumps(diff,indent=2));summary.append(dict(key=key,transactions=count,equal=count-len(diff),differences=len(diff)))
(out/'identity.json').write_text(json.dumps(ident,indent=2));(out/'summary.json').write_text(json.dumps(summary,indent=2)); print(json.dumps(summary))
