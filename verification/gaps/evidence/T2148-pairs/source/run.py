from pathlib import Path
import json,subprocess,sys,hashlib
root=Path(__file__).resolve().parents[1]
bin,label=sys.argv[1:]
hashes=json.loads((root/'hashes.json').read_text())
stats=[]
for p in sorted((root/'fixtures').iterdir()):
 h=hashlib.sha256(p.read_bytes()).hexdigest()
 assert hashes[p.name]==h
 st=p.stat();stats.append(dict(path=str(p),device=st.st_dev,inode=st.st_ino,bytes=st.st_size,sha256=h))
(root/'results'/f'{label}-physical-files.json').write_text(json.dumps(stats,indent=2)+'\n')
for m in json.loads((root/'manifest.json').read_text()):
 p=subprocess.run([bin,str(root/'fixtures'/m['rules']),str(root/'fixtures'/m['inputs'])],capture_output=True,text=True)
 (root/'results'/f'{label}-{m["name"]}.raw').write_text(p.stdout)
 (root/'results'/f'{label}-{m["name"]}.stderr').write_text(p.stderr)
 if p.returncode:raise SystemExit(f'{label} {m["name"]} failed {p.returncode}: {p.stderr[:400]} {p.stdout[:400]}')
print(label,'completed',len(json.loads((root/'manifest.json').read_text())),'configurations')
