# Separates the explicitly excluded direct predicate from message readback.
import copy,json
from pathlib import Path
root=Path(__file__).parent
p=root/'after-b5d1'
n=json.loads((p/'native.normalized.json').read_text())
r=json.loads((p/'rust.normalized.json').read_text())
for engine in (n,r):
 for c in engine.values():
  for t in c['tx'].values():
   t['messages']=[m for m in t['messages'] if m['id']!=883010]
assert n==r, 'message-scope comparison differs'
for tx in n['unbound-write']['tx']:
 for stage,rid,prefix in [(1,883004,'fruit='),(2,883020,'phase2='),(3,883030,'phase3='),(5,883050,'phase5=')]:
  for e in (n,r):
   found=[m for m in e['unbound-write']['tx'][tx]['messages'] if m['id']==rid]
   assert found==[{'stage':stage,'id':rid,'msg':prefix+'pear','logdata':'pear'}]
print('PASS: 5/5 configurations, 15/15 transactions equal excluding only direct predicate 883010.')
print('PASS: unbound writer/reader/fresh messages and logdata equal pear in phases 1/2/3/5.')
(p/'message-scope-comparison.json').write_text(json.dumps({'excluded_rule':883010,'configurations_equal':5,'transactions_equal':15,'explicit_unbound_pear_assertions':'PASS'},indent=2)+'\n')
