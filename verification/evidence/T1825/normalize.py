import json
from pathlib import Path
p=Path(__file__).parent
out=p/'normalized';out.mkdir(exist_ok=True)
allresults={}
for f in sorted((p/'raw').glob('*.stdout')):
 data=[];snap=None;calls=[]
 for line in f.read_text().splitlines():
  r=line.split('\t')
  if r[0]=='CALL': calls.append(int(r[2]))
  elif r[0]=='LOAD': assert int(r[1])>0,r
  elif r[0]=='SNAP':
   snap=dict(repeat=int(r[1]),case=r[2],phase=int(r[3]),return_code=int(r[4]),messages=[],tx={})
   data.append(snap)
  elif r[0]=='MSG': snap['messages'].append(dict(id=int(r[1]),message=bytes.fromhex(r[2]).decode(),data=bytes.fromhex(r[3]).decode()))
  elif r[0]=='TX': snap['tx'][r[1]]=None if r[2]=='missing' else bytes.fromhex(r[3]).decode()
 assert len(data)==60 and all(x==1 for x in calls)
 assert all(d['return_code']==1 for d in data)
 assert [dict(x,repeat=0) for x in data[:30]]==[dict(x,repeat=0) for x in data[30:]],f
 (out/f'{f.stem}.json').write_text(json.dumps(data,indent=2)+'\n')
 allresults[f.stem]=data
for tag in ['published-names','published-values']:
 assert allresults[tag+'-exact']==allresults[tag+'-pattern'],tag
for kind in ['exact','pattern']:
 for tag in ['published-names','published-values']:
  for d in allresults[tag+'-'+kind]:
   attached=d['case'].startswith('pre-') or (d['case'].startswith('between-') and d['phase']>=2)
   first=1 if d['case'].startswith('pre-') else 2
   expected=[790000+i for i in range(first,d['phase']+1)] if attached else []
   assert [m['id'] for m in d['messages']]==expected,d
 for d in allresults['equivalent-'+kind]:
  c,phase=d['case'],d['phase']
  attached=c.startswith('pre-') or (c.startswith('between-') and phase>=2)
  for i in range(1,4):
   seen=i<=phase and (c.startswith('pre-') or (c.startswith('between-') and i>=2))
   assert (d['tx'][f'name_p{i}']=='X-Note')==seen,d
   assert (d['tx'][f'quince_p{i}']=='quince')==(seen and ('single' in c or 'duplicate' in c)),d
   assert (d['tx'][f'lychee_p{i}']=='lychee')==(seen and 'duplicate' in c),d
   assert (d['tx'][f'empty_p{i}']=='')==(seen and 'empty' in c),d
  for i in range(1,4):
   seen=i<=phase and (c.startswith('pre-') or (c.startswith('between-') and i>=2))
   expected=None
   if seen:
    expected='' if 'empty' in c else ('durian' if 'negative' in c else ('lychee' if 'duplicate' in c and kind=='pattern' else 'quince'))
   assert d['tx'][f'value_p{i}']==expected,d
  if not attached: assert not d['messages'] and all(v is None for v in d['tx'].values()),d
summary=['PASS: 6 configs x 20 fresh transactions x 3 phases = 360 snapshots.',
 'PASS: all setup/attachment/phase calls return 1; all configs load.',
 'PASS: both repetitions identical after omitting repeat index.',
 'PASS: exact and pattern normalized results equal in both published fixture pairs.',
 'OBSERVED: equivalent duplicates differ in value_pN TX/logdata: exact quince; pattern lychee.',
 'PASS: published positive/negative timing ID assertions; TX name/quince/lychee/empty/fresh assertions.']
(p/'assertions.txt').write_text('\n'.join(summary)+'\n')
print('\n'.join(summary))
for d in allresults['equivalent-pattern'][:30]:
 if d['phase']==3:
  print(d['case'],json.dumps(d['tx'],sort_keys=True))
