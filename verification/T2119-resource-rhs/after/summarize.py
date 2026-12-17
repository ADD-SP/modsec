from pathlib import Path
import json,re
p=Path(__file__).parent
report=[]
for f in sorted((p/'cases').glob('*.conf')):
 name=f.stem
 sides={}
 for side in ['native','rust-before','rust-after']:
  path=p/'raw'/f'{name}.{side}.txt'
  if not path.exists():continue
  raw=path.read_text()
  rows=[x for x in raw.splitlines() if x.startswith('record ')]
  statuses=[x for x in raw.splitlines() if re.match(r'tx=\d+ phase=',x)]
  witnesses=[x for x in rows if 'phase=3 id=948012 ' in x]
  normalized={'records':rows,'statuses':statuses,'phase3_readbacks':witnesses}
  (p/'raw'/f'{name}.{side}.normalized.json').write_text(json.dumps(normalized,ensure_ascii=False,indent=2)+'\n')
  sides[side]=normalized
 n=sides['native']; b=sides['rust-before']
 # Known answers assess tool observability separately from equivalence.
 assert len(n['statuses'])==50,(name,'native did not complete all requested phases')
 assert any('id=948001 msg=uri witness' in x for x in n['records']),name
 if name in ['literal','tx','arithmetic']:
  assert n['records']==b['records'],(name,'control differs')
  assert not any('Err(' in x for x in b['statuses']),name
 if name in ['colon','dot']:
  assert 'juice=11' in n['phase3_readbacks'][0],name
  assert any('InvalidMacro' in x for x in b['statuses']),name
 if name=='mixed': assert 'juice=ripe-11-11-11-end' in n['phase3_readbacks'][0]
 if name=='bytes': assert 'juice=ripe_guava/é:seed' in n['phase3_readbacks'][0]
 if name in ['absent','missing_dot','unbound']:
  assert 'juice=' in n['phase3_readbacks'][0]
 item={'case':name,'before_records_equal':n['records']==b['records'],'native_phase3_readbacks':n['phase3_readbacks'],'before_errors':[x for x in b['statuses'] if 'Err(' in x]}
 if 'rust-after' in sides:
  a=sides['rust-after'];item.update(after_records_equal=n['records']==a['records'],after_errors=[x for x in a['statuses'] if 'Err(' in x])
 report.append(item)
(p/'comparison.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
for x in report: print(x['case'],'BEFORE records_equal='+str(x['before_records_equal']),'native_first='+x['native_phase3_readbacks'][0], 'AFTER records_equal='+str(x.get('after_records_equal','not run')))
print('Known-answer assertions passed; equality booleans are observations, not assertions of universal compatibility.')
