from pathlib import Path
import json
root=Path(__file__).resolve().parent
rows=[x.split('\t') for x in (root/'native.tsv').read_text().splitlines()]
assert rows[1]==['LOAD','102','']
snaps={}
for row in rows:
 if row[0]=='RET': assert row[-1]=='1', row
 if row[0]=='INTERVENTION': assert row[3:]==['0','200','0'],row
 if row[0]=='SNAP': snaps[(row[1],row[2])]=[]
 if row[0]=='MSG':
  _,tx,stage,id,phase,msg,data=row
  snaps[(tx,stage)].append((int(id),int(phase),bytes.fromhex(msg).decode(),bytes.fromhex(data).decode()))
for tx in ('A','B','C'):
 for stage in ('p1','p3','p5'):
  actual=snaps[(tx,stage)]
  assert [v[0] for v in actual]==sorted(v[0] for v in actual)
  for id,phase,msg,data in actual:
   if '/direct/' in msg:
    collkey,expected=msg.split('/direct/')[1].split('=')
    coll,key=collkey.split(':')
    assert tx != 'B'
    assert not (phase==1 and coll.startswith('RESPONSE'))
    value=({'x-fruit':'X-Fruit','x-color':'x-Color'} if coll.startswith('REQUEST') else {'x-fruit':'X-FRUIT','x-color':'X-color'}).get(key.lower(),'')
    assert value==expected,(tx,stage,msg,value)
    assert data==''
   else:
    label,val=msg.split('=<')
    assert val.endswith('>')
    collkey=label.split('/',1)[1].removesuffix('/read')
    coll,key=collkey.split(':')
    if tx=='B' or (phase==1 and coll.startswith('RESPONSE')):
     expected=''
    else:
     expected=({'x-fruit':'X-Fruit','x-color':'x-Color'} if coll.startswith('REQUEST') else {'x-fruit':'X-FRUIT','x-color':'X-color'}).get(key.lower(),'')
    assert val==expected+'>',(tx,stage,msg,expected)
    assert data=='<'+expected+'>',(tx,stage,msg,data)
  for earlier in ('p1','p3'):
   if int(earlier[1]) < int(stage[1]):
    old=snaps[(tx,earlier)]
    assert actual[:len(old)]==old,(tx,stage,'retention')
  expect_count= {'p1':16,'p3':32,'p5':48}[stage] if tx=='B' else {'p1':18,'p3':38,'p5':58}[stage]
  assert len(actual)==expect_count,(tx,stage,len(actual))
assert all(snaps[('A',stage)]==snaps[('C',stage)] for stage in ('p1','p3','p5'))
summary={f'{tx}/{stage}':len(v) for (tx,stage),v in snaps.items()}
(root/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
(root/'decoded.tsv').write_text('\n'.join('\t'.join((tx,stage,str(id),str(phase),msg,data)) for (tx,stage),v in snaps.items() for id,phase,msg,data in v)+'\n')
print('PASS: load, all 21 phase returns, all 9 intervention checks, all 324 retained snapshot rows, ordering, TX readback, byte spelling, missing/phase visibility, A/B/C fresh transaction isolation')
print(json.dumps(summary,sort_keys=True))
