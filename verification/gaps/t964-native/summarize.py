from pathlib import Path
import re
blocks=Path('raw.txt').read_text().split('=== ')[1:]
accepted=transactions=matched=0
for b in blocks:
 name,body=b.split(' ===\n',1)
 load=int(re.search(r'^LOAD (-?\d+)',body,re.M)[1])
 if load < 0:
  print(name, next(x for x in body.splitlines() if x.startswith('LOAD')))
  continue
 accepted+=1
 rows=re.split(r'^INPUT ', body, flags=re.M)[1:]
 result=[]
 for row in rows:
  first,*messages=row.splitlines()
  fruit=first.split()[0]
  assert 'RETURNS 1,1,1' in first, (name,first)
  ids=[int(re.search(r'^RULE (\d+)',m)[1]) for m in messages]
  assert ids in ([],[96401,96402]), (name,fruit,ids)
  assert ('MESSAGES 0' in first and not ids) or ('MESSAGES 2' in first and len(ids)==2)
  if ids:
   matched+=1
   assert messages[1]=='RULE 96402 MSG "downstream=ripe" DATA "label=ripe"'
   result.append(fruit)
  transactions+=1
 print(name, 'matched inputs='+','.join(result))
print(f'TOTAL configs={len(blocks)} accepted={accepted} rejected={len(blocks)-accepted} transactions={transactions} matched={matched}')
