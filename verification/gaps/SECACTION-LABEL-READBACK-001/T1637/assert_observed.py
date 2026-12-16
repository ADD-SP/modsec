from pathlib import Path
import json
root=Path(__file__).resolve().parent
records=json.loads((root/'ordered-observations.json').read_text())
assert len(records)==134
assert len((root/'raw/status.tsv').read_text().splitlines())==268
assert all(line.endswith('\t0') for line in (root/'raw/status.tsv').read_text().splitlines())
core=0
for x in records:
 name=x['fixture']
 if not name.startswith('new-') or 'flip-' in name:continue
 _,kind,label,update,logging=name.split('-'); core+=1
 assert x['native']['accepted'] and x['rust_before']['accepted']
 native=x['native']['transactions']; rust=x['rust_before']['transactions']
 assert len(native)==len(rust)==4
 for i,(a,b) in enumerate(zip(native,rust)):
  matched=kind=='action' or i==2
  picked='' if kind=='action' else {'literal':'quince-solid','fruit':'quince','empty':'','absent':''}[label]
  decl={'literal':'quince-solid','fruit':'quince','empty':'','absent':None}[label]
  upd={'none':None,'before':'quince-before','after':'quince-first','repeat':'quince-last','split':'quince-last'}[update]
  primary=decl if decl is not None else upd
  native_primary=([f'91001|{primary or ""}|kept=[{picked}]'] if matched and logging=='log' and (kind=='rule' or bool(primary)) else [])
  witnesses=['91002|seed-present|','91003|seed-empty|']
  if matched:
   witnesses+=[f'91004|picked-present|picked=[{picked}]']
   if not picked:witnesses+=['91005|picked-empty|']
  assert a['events']==native_primary+witnesses,(name,i,a)
  if kind=='rule':assert a['events']==b['events'],(name,i)
  assert ('phase1=Ok(Continue)' in b['header'])
 for k in ['native','rust_before']:
  assert x[k]['transactions'][0]['events']==x[k]['transactions'][3]['events']
assert core==80
print('PASS: 134 configs, 268 process exits; 80 core native ordered projections and fresh transactions; 40 core SecRule configurations equal both sides.')
