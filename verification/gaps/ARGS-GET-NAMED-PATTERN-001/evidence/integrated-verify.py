from pathlib import Path
import hashlib,json
p=Path(__file__).resolve().parent
read=lambda f:json.loads((p/f).read_text())
a=read('integrated-after/comparison.json'); b=read('endpoint-before/comparison.json'); prior=read('endpoint-after/comparison.json')
assert len(a)==len(b)==28
for item in read('integrated-input-start.json'):
 f=Path(item['path']);s=f.stat()
 assert item==dict(path=str(f),inode=s.st_ino,device=s.st_dev,sha256=hashlib.sha256(f.read_bytes()).hexdigest())
old={r['name']:r['sha256'] for r in read('endpoint-before/physical-files.json')}
new={r['name']:r['sha256'] for r in read('integrated-after/physical-files.json')}
assert old==new
for x,y,z in zip(a,b,prior):
 assert x['name']==y['name']==z['name']
 assert x['observations']['native']==y['observations']['native']
 assert x['observations']==z['observations']
 assert all(v==0 for v in x['statuses'].values())
 r=(p/'integrated-after'/(x['name']+'.rust.stdout')).read_text()
 n=(p/'integrated-after'/(x['name']+'.native.stdout')).read_text()
 assert r.startswith('LOAD accepted ')
 assert n.startswith('VERSION ModSecurity v3.0.17 (Linux)\nLOAD ')
 assert ' error=\n' in n and 'LOAD -' not in n
 assert (p/'integrated-after'/(x['name']+'.rust.stderr')).stat().st_size==0
 stderr=(p/'integrated-after'/(x['name']+'.native.stderr')).read_text()
 assert all(line.startswith('Server log callback is not set -- [client 127.0.0.1] ModSecurity: Warning.') for line in stderr.splitlines())
for label,rows in [('preserved BEFORE',b),('exact integrated AFTER',a)]:
 print(label,'configs',len(rows),'compatible',sum(r['equal'] for r in rows),'rust_rows',sum(len(r['observations']['rust']) for r in rows),'native_rows',sum(len(r['observations']['native']) for r in rows))
print('remaining:',','.join(r['name'] for r in a if not r['equal']))
print('Actual AFTER execution, exit statuses, accepted loads, native3.0.17, native stability, exact prior OBS equality, restored fixture hashes and current physical identity: PASS')
