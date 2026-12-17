from pathlib import Path
import json,hashlib
p=Path(__file__).resolve().parent
read=lambda f:json.loads((p/f).read_text())
b=read('endpoint-before/comparison.json');a=read('endpoint-after/comparison.json');old=read('restored-before/comparison.json');prev=read('after/comparison.json')
assert len(b)==len(a)==28
assert read('endpoint-before/physical-files.json')==read('endpoint-after/physical-files.json')
for item in read('endpoint-input-start.json'):
 f=Path(item['path']);s=f.stat();assert item==dict(path=str(f),inode=s.st_ino,device=s.st_dev,sha256=hashlib.sha256(f.read_bytes()).hexdigest())
assert all(x['observations']==y['observations'] and x['statuses']==y['statuses'] for x,y in zip(b,old))
assert all(x['observations']['native']==y['observations']['native'] for x,y in zip(b,a))
assert all(all(v==0 for v in r['statuses'].values()) for rows in (b,a) for r in rows)
for label,rows in [('BEFORE',b),('AFTER',a)]:
 print(label,'configs',len(rows),'compatible',sum(r['equal'] for r in rows),'rust_rows',sum(len(r['observations']['rust']) for r in rows),'native_rows',sum(len(r['observations']['native']) for r in rows))
print('remaining:',','.join(r['name'] for r in a if not r['equal']))
print('changed versus measured b2d7:',','.join(x['name'] for x,y in zip(a,prev) if x['observations']!=y['observations']))
print('Replay, status, native stability, fixture and input identity assertions: PASS')

prior=read("head-after/comparison.json")
assert all(x["observations"]==y["observations"] for x,y in zip(a,prior))
print("Every AFTER ordered OBS stream equals measured 4da198972ff1c76e8a205d8a8585fb9678dc3826: PASS")

for label in ('before','after'):
 rows=read(f'endpoint-{label}/comparison.json')
 for row in rows:
  r=(p/f'endpoint-{label}'/(row['name']+'.rust.stdout')).read_text()
  n=(p/f'endpoint-{label}'/(row['name']+'.native.stdout')).read_text()
  assert r.startswith('LOAD accepted ')
  assert n.startswith('VERSION ModSecurity v3.0.17 (Linux)\nLOAD ')
  assert ' error=\n' in n and 'LOAD -' not in n
  assert (p/f'endpoint-{label}'/(row['name']+'.rust.stderr')).stat().st_size==0
  stderr=(p/f'endpoint-{label}'/(row['name']+'.native.stderr')).read_text()
  assert all(line.startswith('Server log callback is not set -- [client 127.0.0.1] ModSecurity: Warning.') for line in stderr.splitlines())
print('All loads accepted, all native runtime versions3.0.17, Rust stderr empty, native stderr only ordinary server rule logs: PASS')
