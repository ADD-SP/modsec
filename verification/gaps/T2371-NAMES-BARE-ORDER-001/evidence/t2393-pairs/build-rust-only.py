from pathlib import Path
import json,subprocess,sys
p=Path(__file__).parent;product=Path(sys.argv[1]).resolve();label=sys.argv[2];out=p/label;out.mkdir(exist_ok=True)
sha=subprocess.check_output(['git','-C',str(product),'rev-parse','HEAD'],text=True).strip()
assert sha=='f38bfed067c618980611e9c047695ea06f64f7f3',sha
(out/'endpoint.txt').write_text(sha+'\n')
with (out/'rust-build.jsonl').open('wb') as stdout,(out/'rust-build.stderr').open('wb') as stderr:
 subprocess.run(['cargo','build','--locked','-p','modsec','--message-format=json'],cwd=product,stdout=stdout,stderr=stderr,check=True)
rs=[json.loads(l) for l in (out/'rust-build.jsonl').read_text().splitlines()];dirs=set();native=set();lib=None
for r in rs:
 for f in r.get('filenames',[]):
  dirs.add(str(Path(f).parent))
  if r.get('target',{}).get('name')=='modsec' and f.endswith('.rlib'):lib=f
 native.update(r.get('linked_paths',[]))
assert lib
client=out/'rust-client'
a=['rustc','--edition=2024','-D','warnings',str(p/'client.rs'),'--crate-name','t2393_after_f38bfed','--extern','modsec='+lib,'-o',str(client)]
for d in sorted(dirs):a+=['-L','dependency='+d]
for d in sorted(native):a+=['-L',d]
(out/'client-build-command.json').write_text(json.dumps(a,indent=2)+'\n')
with (out/'client-build.stdout').open('wb') as stdout,(out/'client-build.stderr').open('wb') as stderr:
 subprocess.run(a,stdout=stdout,stderr=stderr,check=True)
subprocess.run(['python3',str(p/'run-rust-only.py'),label,str(client)],check=True)
