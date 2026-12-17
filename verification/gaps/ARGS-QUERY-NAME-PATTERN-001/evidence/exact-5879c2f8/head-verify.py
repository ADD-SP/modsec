from pathlib import Path
import json,hashlib
p=Path(__file__).resolve().parent
read=lambda f:json.loads((p/f).read_text())
b=read('head-before/comparison.json');a=read('head-after/comparison.json');old=read('restored-before/comparison.json');prev=read('after/comparison.json')
assert len(b)==len(a)==28
assert read('head-before/physical-files.json')==read('head-after/physical-files.json')
for item in read('head-input-start.json'):
 f=Path(item['path']);s=f.stat();assert item==dict(path=str(f),inode=s.st_ino,device=s.st_dev,sha256=hashlib.sha256(f.read_bytes()).hexdigest())
assert all(x['observations']==y['observations'] and x['statuses']==y['statuses'] for x,y in zip(b,old))
assert all(x['observations']['native']==y['observations']['native'] for x,y in zip(b,a))
assert all(all(v==0 for v in r['statuses'].values()) for rows in (b,a) for r in rows)
for label,rows in [('BEFORE',b),('AFTER',a)]:
 print(label,'configs',len(rows),'compatible',sum(r['equal'] for r in rows),'rust_rows',sum(len(r['observations']['rust']) for r in rows),'native_rows',sum(len(r['observations']['native']) for r in rows))
print('remaining:',','.join(r['name'] for r in a if not r['equal']))
print('changed versus measured b2d7:',','.join(x['name'] for x,y in zip(a,prev) if x['observations']!=y['observations']))
print('Replay, status, native stability, fixture and input identity assertions: PASS')
