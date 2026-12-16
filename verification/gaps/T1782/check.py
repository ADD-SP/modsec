from pathlib import Path
import re
root=Path(__file__).parent
checks=0
for f in sorted((root/'raw').glob('*.txt')):
 parts=f.stem.split('-');idx=int(parts[0]);form=parts[1];data=parts[2]
 text=f.read_text()
 if idx==11:
  assert 'load=-1' in text;checks+=1;continue
 assert not 'load=-1' in text,f.name
 chunks=re.split(r'^transaction=\d+\n',text,flags=re.M)[1:]
 assert len(chunks)==2
 for n,chunk in enumerate(chunks):
  assert not re.search(r'^stage=.* rc=(?!1 )',chunk,re.M)
  cbs=[l.removeprefix('callback ') for l in chunk.splitlines() if l.startswith('callback ')]
  final=chunk.split('stage=logging rc=1 retained=')[1].splitlines()[1:]
  assert cbs==[l.removeprefix('retained ') for l in final],f.name
  executed=form=='action' or (form=='match' and n==0)
  if not executed:
   assert any('id=9103 ' in x for x in cbs),f.name
   assert not any('id=9102 ' in x for x in cbs),f.name
  else:
   label={'literal':'plum','present':'apple','empty':'','missing':'','omitted':''}[data]
   if idx in [0,1,2,5,6,7]:copy=label if form!='action' else ''
   elif idx==12:copy='apple' if data=='present' else ''
   elif idx in [13,15]:copy='peach' if form!='action' else ''
   else:copy=''
   assert f'id=9102 phase=2 msg="copy-present" data="copy=<{copy}>"' in cbs,f.name
   assert f'id=9105 phase=3 msg="later-copy-present" data="copy=<{copy}>"' in cbs,f.name
   assert any('id=9104 ' in x for x in cbs)==(copy==''),f.name
  fruit='apple' if data=='present' else ''
  if data in ['present','empty']:
   assert f'id=9106 phase=2 msg="fruit-present" data="fruit=<{fruit}>"' in cbs,f.name
  else:assert any('id=9107 ' in x for x in cbs),f.name
  checks+=1
print(f'PASS: {len(list((root/"raw").glob("*.txt")))} fixtures; {checks} load/transaction checks, callback = final retained records, stage rc=1, copy and fruit presence/readback.')
