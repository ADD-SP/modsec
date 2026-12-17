from pathlib import Path
import json,sys
root=Path(__file__).parent; stage=sys.argv[1]; checks=0
for cfg in sorted((root/'inputs').glob('*.conf')):
 cases={a[0]:a[3] for line in cfg.with_suffix('.tsv').read_text().splitlines() if (a:=line.split('\t'))}
 for engine in ['native','rust']:
  rows=json.loads((root/stage/f'{cfg.stem}.{engine}.normalized.json').read_text())
  for row in rows:
   messages=row['messages'];ids=[m['id']for m in messages]
   assert len(ids)==len(set(ids));checks+=1 # one retained message per matching rule, not per action replay
   assert all(m['severity']==0 for m in messages);checks+=1
   if cfg.stem!='header-order-minimal':
    assert 954006 in ids and 954007 in ids;checks+=2
    if row['phase']==2:
     witness=[m for m in messages if m['id']==954005];assert len(witness)==1;checks+=1
     n,path=witness[0]['data'].split('|')
     hs=cases[row['case']]
     hits=sum(h.split('=',1)[1]=='rambutan' for h in hs.split(';')) if hs!='-' else 0
     expected=1 if cfg.stem=='original-only' else 0 if cfg.stem=='nonmatch-label' else hits+(cfg.stem=='both')
     assert int(n)==expected,(cfg.stem,engine,row['case'],n,expected);checks+=1
     assert path.startswith('start') and path.count('/')==expected;checks+=1
     if cfg.stem in ['original-only','both']:assert path.startswith('start/TX:kernel');checks+=1
     if cfg.stem=='nonmatch-label':assert 954002 not in ids;checks+=1
   if row['phase']==2:
    first=next(x for x in rows if x['case']==row['case'] and x['phase']==1)
    assert all(m in messages for m in first['messages']);checks+=1
  assert next(x['messages'] for x in rows if x['case']=='upper-first' and x['phase']==2)==next(x['messages'] for x in rows if x['case']=='fresh-upper-first' and x['phase']==2);checks+=1
  assert next(x['messages'] for x in rows if x['case']=='missing' and x['phase']==2)==next(x['messages'] for x in rows if x['case']=='fresh-missing' and x['phase']==2);checks+=1
print(f'{checks} finite control assertions passed; behavior comparison is separate in summary.json')
