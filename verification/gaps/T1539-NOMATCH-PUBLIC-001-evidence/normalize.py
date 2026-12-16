import json
from pathlib import Path
p=Path(__file__).parent
for fixture in ['four','adjacent']:
 outputs={}
 for engine in ['native','rust']:
  cases=[]
  for line in (p/f'{engine}-{fixture}.stdout').read_text().splitlines():
   fields=line.split('\t')
   if fields[0]=='CASE':
    case={'case':fields[1],'messages':[],'phases':[]}; cases.append(case)
   elif fields[0]=='MSG': case['messages'].append({'phase':int(fields[1]),'rule_id':int(fields[2]),'message':fields[3]})
   elif fields[0]=='PHASE': case['phases'].append({'phase':int(fields[1]),'raw_return':fields[2]})
   elif fields[0]=='INTERVENTION': case.setdefault('interventions',[]).append(fields[1:])
  outputs[engine]=cases
  (p/f'{engine}-{fixture}.normalized.json').write_text(json.dumps(cases,indent=2)+'\n')
 lines=[]
 assert len(outputs['native'])==len(outputs['rust'])==8
 for n,r in zip(outputs['native'], outputs['rust']):
  assert n['case']==r['case'] and n['messages']==r['messages'], (n,r)
  assert all(v['raw_return']=='1' for v in n['phases'])
  assert all(v['raw_return']=='Continue' for v in r['phases'])
  assert all(v[1:]==['0','0','0'] for v in n['interventions']),n['interventions']
  lines.append(n['case']+'\tMATCH\t'+','.join(str(m['rule_id']) for m in n['messages']))
 (p/f'{fixture}-comparison.tsv').write_text('\n'.join(lines)+'\n')
 print(fixture+': 8/8 ordered message matches, all 16 native phase rc=1/no intervention; Rust Continue')
