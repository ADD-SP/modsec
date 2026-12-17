"""Check preserved public projections and physical identities; no engine internals."""
import json
from pathlib import Path
p=Path(__file__).resolve().parent
read=lambda name:json.loads((p/name).read_text())
old=read('before/comparison.json'); before=read('restored-before/comparison.json'); after=read('after/comparison.json')
assert len(old)==len(before)==len(after)==28
assert all(x['observations']==y['observations'] and x['statuses']==y['statuses'] for x,y in zip(old,before))
assert read('restored-before/physical-files.json')==read('after/physical-files.json')
assert all(all(v==0 for v in r['statuses'].values()) for rows in (before,after) for r in rows)
assert all(x['observations']['native']==y['observations']['native'] for x,y in zip(before,after))
for label,rows in [('restored-before',before),('after',after)]:
 print(label,'configs',len(rows),'equal',sum(r['equal'] for r in rows),'rust_records',sum(len(r['observations']['rust']) for r in rows),'native_records',sum(len(r['observations']['native']) for r in rows))
print('historical BEFORE semantic replay, native stability, exit statuses, restored physical identity: PASS')
print('remaining differences: '+', '.join(r['name'] for r in after if not r['equal']))
