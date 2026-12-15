from pathlib import Path
for name in ['lower','mixed','upper','id-only','phase-only','mixed-phase1']:
 for mode in ['text','labeled','file']:
  s=Path(f'raw/{name}-{mode}.stdout').read_text()
  assert 'load=2 error=""' in s
  post,get=s.split('fresh_method=POST\n')[1].split('fresh_method=GET\n')
  phase=1 if name=='mixed-phase1' else 2
  rule=f'id=93101 phase={phase} msg="Apple-ID-PHASE" data="Pear-iD-pHaSe"'
  action=f'id=93102 phase={phase} msg="Plum-ID-PHASE" data="Peach-iD-pHaSe"'
  for run in [post,get]:
   assert 'uri_result=1' in run
   assert 'stage=headers result=1' in run and 'stage=body result=1' in run
  assert rule in post and post.index(rule)<post.index(action)
  assert rule not in get and action in get
  assert ('stage=headers result=1 messages=0' in post)==(phase==2)
  assert ('stage=headers result=1 messages=0' in get)==(phase==2)
for form in ['rule','action']:
 for name in ['unknown-id','unknown-identity','unknown-phase']:
  for mode in ['text','labeled','file']:
   s=Path(f'raw/{form}-{name}-{mode}.stdout').read_text()
   assert 'load=-1 ' in s and 'fresh_method=' not in s
s=Path('raw/ordered.stdout').read_text()
assert 'first_load=1\nload=1 error=""' in s
post,get=s.split('fresh_method=POST\n')[1].split('fresh_method=GET\n')
assert post.index('id=93111')<post.index('id=93112')
assert 'id=93111' not in get and 'id=93112' in get
assert 'stage=headers result=1 messages=2' in post
assert 'stage=headers result=1 messages=1' in get
print('PASS: 18 accepted full-config loader runs, 18 rejected runs, 1 ordered labeled load pair; fresh POST/GET on 19 accepted rulesets.')
