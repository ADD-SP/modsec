from pathlib import Path
import subprocess,hashlib,json,sys,difflib,os
p=Path('/tmp/t2201-pair');mode=sys.argv[1]; checkout=Path(sys.argv[2]);out=p/mode;out.mkdir(exist_ok=True)
def ident(f):
 s=f.stat();return dict(path=str(f),device=s.st_dev,inode=s.st_ino,size=s.st_size,sha256=hashlib.sha256(f.read_bytes()).hexdigest())
rows=[]
for name in ['count','pattern','literal','whole','renamed']:
 conf=p/'fixtures'/(name+'.conf');tsv=p/'fixtures'/('original.tsv' if name=='count' else 'controls.tsv');streams={};detail=[]
 for engine in ['rust','native']:
  argv=['cargo','run','--locked','--manifest-path',str(checkout/'Cargo.toml'),'-p','modsec','--example','t2201_pair','--'] if engine=='rust' else [str(p/'native')]
  argv += [str(conf),str(tsv)];before=[ident(f) for f in [conf,tsv]]
  r=subprocess.run(argv,capture_output=True,text=True,cwd=checkout)
  after=[ident(f) for f in [conf,tsv]];assert before==after
  (out/(name+'.'+engine+'.stdout')).write_text(r.stdout);(out/(name+'.'+engine+'.stderr')).write_text(r.stderr)
  streams[engine]=[x for x in r.stdout.splitlines() if x.startswith('OBS ')];(out/(name+'.'+engine+'.obs')).write_text('\n'.join(streams[engine])+'\n')
  detail.append(dict(engine=engine,argv=argv,cwd=str(checkout),exit=r.returncode,filesBefore=before,filesAfter=after))
  assert r.returncode==0,(name,engine,r.stderr)
 diff=list(difflib.unified_diff(streams['native'],streams['rust'],fromfile='native',tofile='rust',lineterm=''))
 (out/(name+'.diff')).write_text('\n'.join(diff)+'\n')
 rows.append(dict(fixture=name,native_rows=len(streams['native']),rust_rows=len(streams['rust']),equal=streams['native']==streams['rust'],executions=detail))
(out/'summary.json').write_text(json.dumps(rows,indent=2)+'\n')
for r in rows:print(r['fixture'],r['native_rows'],r['rust_rows'],r['equal'])
