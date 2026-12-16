from pathlib import Path
p=Path('.')
def text(f): return (p/f).read_text()
assert len((p/'original-common.conf').read_bytes())==5779
assert 'LOAD 36\n' in text('original-load.txt')
assert 'LOAD 1\n' in text('minimal-load.raw.txt')
err='JSON parsing error: parse error: premature EOF\n'
policy='Request body excluding files is bigger than the maximum expected.'
for c in ('selected','unselected'):
 for b in ('valid','incomplete','above-cap','empty'):
  raw=text(f'{c}-{b}.raw.txt')
  assert 'LOAD 10\n' in raw if c=='selected' else 'LOAD 9\n' in raw
  retained=raw[raw.index('MESSAGE id='):]
  assert 'PMSG=[];BMSG=[];PE=[];BE=[]' in retained
  if c=='selected' and b=='incomplete':
   expected=f'PMSG=[{err}];BMSG=[{err}];PE=[1];BE=[1]'
   assert retained.count(expected)==2
   assert retained.count('msg="processor-msg-direct"')==2
  elif c=='selected' and b=='above-cap':
   expected=f'PMSG=[];BMSG=[{policy}];PE=[];BE=[1]'
   assert retained.count(expected)==2
   assert 'msg="processor-msg-direct"' not in retained
  else:
   assert retained.count('PMSG=[];BMSG=[];PE=[0];BE=[0]')==2
   assert 'msg="processor-msg-direct"' not in retained
  assert retained.count('COUNT=[1]')==3
  assert 'STATE fresh processor_msg.count=1 processor_msg.value=""' in raw
print('PASS: native retained messages/state for all 8 synthetic controls and both loads')
