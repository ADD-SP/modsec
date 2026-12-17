from pathlib import Path
import subprocess, hashlib, json, difflib
p=Path('/tmp/t2201-pair'); c=Path('/tmp/t2201-after-6e00315'); o=p/'metadata-after';o.mkdir(exist_ok=True)
assert subprocess.check_output(['git','-C',str(c),'rev-parse','HEAD'],text=True).strip()=='6e00315210c26c17456fa6aae3f47fc9fd337369'
def ident(f):
 s=f.stat();return dict(path=str(f),device=s.st_dev,inode=s.st_ino,size=s.st_size,sha256=hashlib.sha256(f.read_bytes()).hexdigest())
records=[]
for name in ['pattern','renamed']:
 fs=[p/'fixtures'/(name+'.conf'),p/'fixtures/controls.tsv'];before=[ident(f) for f in fs]
 argv=['cargo','run','--locked','--manifest-path',str(c/'Cargo.toml'),'-p','modsec','--example','t2201_pair','--',*[str(f) for f in fs]]
 r=subprocess.run(argv,capture_output=True,text=True,cwd=c)
 (o/(name+'.rust.stdout')).write_text(r.stdout);(o/(name+'.rust.stderr')).write_text(r.stderr)
 after=[ident(f) for f in fs];assert before==after
 obs=[x for x in r.stdout.splitlines() if x.startswith('OBS ')];(o/(name+'.rust.obs')).write_text('\n'.join(obs)+'\n')
 native=(p/'after'/(name+'.native.obs')).read_text().splitlines()
 prev=json.loads((p/'after/summary.json').read_text());pr=next(x for x in prev if x['fixture']==name)
 continuity=all(a['sha256']==b['sha256'] for a,b in zip(before,pr['executions'][1]['filesBefore']))
 full=obs==native
 (o/(name+'.diff')).write_text('\n'.join(difflib.unified_diff(native,obs,fromfile='native-retained-07ae8c0-measurement',tofile='rust-6e00315',lineterm=''))+'\n')
 values=lambda rr:[int(x.rsplit('|',1)[-1] if ' headers ' in x else x.rsplit(':',1)[-1]) for x in rr]
 records.append(dict(fixture=name,argv=argv,cwd=str(c),exit=r.returncode,filesBefore=before,filesAfter=after,retained_native_input_byte_continuity=continuity,native_rows=len(native),rust_rows=len(obs),ordered_semantic_stream_equal=full,count_values_and_readback_equal=values(obs)==values(native),load_accepted=r.stdout.startswith('LOAD accepted')))
 assert r.returncode==0 and continuity and len(obs)==26
(o/'summary.json').write_text(json.dumps(records,indent=2)+'\n')
for x in records:print(x['fixture'],x['rust_rows'],'full=',x['ordered_semantic_stream_equal'],'values=',x['count_values_and_readback_equal'])
assert all(x['ordered_semantic_stream_equal'] for x in records)
