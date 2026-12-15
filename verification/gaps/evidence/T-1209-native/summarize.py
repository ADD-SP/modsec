from pathlib import Path
import re
for f in ['native-run2.txt','native-fresh-first.txt']:
 blocks={}
 current=None
 for line in Path(f).read_text().splitlines():
  if line.startswith('MESSAGES '):
   current=line.split()[1];blocks[current]=[]
  elif re.match(r'^1209\d+ \| ',line):
   _,msg,data=line.split(' | ')
   _,phase,member=msg.split()
   blocks[current].append((phase,member,data))
 n=0
 for label,rows in blocks.items():
  for phase,full,data in rows:
   member=full.split('.')[1]
   if label in ['other-seed','fresh-distinct-key']:
    expected='count=1 value=pear'
   elif phase=='p1' and label in ['seed-immediate','seed-after-wait-cumulative']:
    expected={'positive':'count=1 value=apple','baseline':'count=1 value=apple',
              'earlier':'count=1 value=plum','later':'count=1 value=plum',
              'before':'count=1 value=peach'}.get(member,'count=0 value=')
   else:
    expected='count=1 value=apple' if member=='baseline' else 'count=0 value='
   assert data==expected,(f,label,phase,full,data,expected)
   n+=1
  assert len(rows)==(28 if label=='seed-after-wait-cumulative' else 14),(f,label,len(rows))
 assert len(blocks)==(6 if 'fresh-first' in f else 5)
 print(f, 'PASS', n,'retained message entries including cumulative p1 duplicates')
