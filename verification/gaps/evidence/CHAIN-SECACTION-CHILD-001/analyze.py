"""Assert observations of this bounded native fixture matrix, not Rust parity."""
from pathlib import Path
import re,json
root=Path(__file__).resolve().parent

def parse(path):
 lines=path.read_text().splitlines(); load=int(next(x for x in lines if x.startswith('load=')).split()[0][5:])
 out={'accepted':load>=0,'load_return':load,'groups':[],'transactions':[]}
 tx=None; snap=None
 for line in lines:
  if line.startswith('group '):
   d=dict(re.findall(r'(\w+)=(-?\d+)',line)); out['groups'].append({k:int(v) for k,v in d.items()})
  elif line.startswith('transaction '):
   tx={'name':re.search(r'name=(\S+)',line)[1],'stages':{},'host':[]};out['transactions'].append(tx)
  elif line.startswith('host '): tx['host'].append(line)
  elif line.startswith('snapshot '):
   snap={'messages':[],'tx':{}};tx['stages'][line.split()[1]]=snap
  elif line.startswith('message '):
   m=re.fullmatch(r'message (\d+) id=(\d+) line=(\d+) msg=\[(.*)\] data=\[(.*)\]',line)
   assert m,line;snap['messages'].append({'id':int(m[2]),'line':int(m[3]),'msg':m[4],'data':m[5]})
  elif line.startswith('tx '):
   m=re.fullmatch(r'tx (\w+) present=(0|1) value=\[(.*)\]',line)
   assert m,line;snap['tx'][m[1]]=m[3] if m[2]=='1' else None
 return out

summary={}; n=0
for config in sorted((root/'fixtures').glob('*.conf')):
 name=config.stem
 modes=[parse(root/'raw'/f'{config.name}.{m}.stdout') for m in ('file','text')]
 assert modes[0]==modes[1],name+' file/text mismatch'
 d=modes[0];summary[name]=d
 if name.startswith('invalid-'):
  assert not d['accepted'] and not d['transactions'],name
  continue
 assert d['accepted'] and len(d['transactions'])==7,name
 assert d['transactions'][0]['stages']==d['transactions'][-1]['stages'],name+' fresh repeated hit differs'
 for i,t in enumerate(d['transactions']):
  n+=2
  assert all(x.endswith('=1') for x in t['host']),(name,i,'host return')
  p1=t['stages']['phase1'];p2=t['stages']['phase2'];p5=t['stages']['phase5']
  assert p2==p5,(name,i,'later phases unexpectedly mutate')
  ids=[m['id'] for m in p1['messages']]; x=p1['tx']; hit=i in (0,1,3,6);child_hit=i in (0,3,6)
  if name.startswith('named-') or name in ('child-id','child-phase'):
   extent=3 if name=='named-three-links' else 1 if name=='named-tail-only' else 2
   assert d['groups'][0]['members']==extent,(name,'extent')
   assert x['fruit']==('apple' if hit else None),(name,i,'starter prefix')
   matched=hit and child_hit and (i!=3 or name!='named-three-links') and name!='named-tail-only'
   assert x['child']==('melon' if matched else None),(name,i,'child binding')
   assert x['child_saw']==('' if matched else None),(name,i,'child before action')
   assert x['copy']==('melon' if matched else ''),(name,i,'action after child')
   assert x['action']=='guava',(name,i,'standalone action')
   if name=='named-three-links': assert x['middle']==('plum' if hit and i!=3 else None),(name,i,'middle prefix')
   if name in ('named-two-actions','named-three-links'): assert x['second']=='pear',(name,i,'second independent action')
   expected=([918701] if matched else [])+[918702]
   if name in ('named-two-actions','named-three-links'): expected += [918703]
   if matched and name not in ('child-id','child-phase'): expected += [918705]
   assert ids==expected,(name,i,ids,expected)
   assert p2['tx']['saved']==('melon' if matched else ''),(name,i,'phase2 saved')
   assert [m['id'] for m in p2['messages']]==expected+[918704],(name,i,'phase2 messages')
   if matched:
    assert p1['messages'][0]['msg']=='apple [melon]/[]'
    assert p1['messages'][0]['data']=='fruit=apple;child=melon;action='
  elif name=='public-original': assert ids==[976901] and p1['messages'][0]['msg']=='lemon'
  elif name in ('public-two-tail','public-reconstructed-child-after-action'):
   matched=hit and child_hit and name=='public-reconstructed-child-after-action'
   assert x['fruit']==('apricot' if hit else None)
   assert x['child']==('melon' if matched else None)
   assert x['action']=='guava'
   assert ids==([917421] if matched else [])+[917422]
   assert p2['tx']['saved']==('apricot' if hit else '')
  elif name=='ordinary-default-phase':
   assert d['groups'][0]['declared_phase']==1
   assert ids==([918706] if hit else [])
   assert x['fruit']==('apple' if hit else None)
  else: raise AssertionError(name)
(root/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(f'PASS: {len(summary)} configs; file/text equivalent; {n} native fresh transactions completed; repeated hits identical; exact prefix/child/action/TX/message assertions passed.')
