import csv,json
from pathlib import Path
rows={}
for r in csv.reader(Path('raw.tsv').open(),delimiter='\t'):
 if r[0]=='LOAD': rows[r[1]]={'load':r[2], 'error':r[3], 'transactions':{}}
 if r[0]=='PHASE': rows[r[1]]['transactions'].setdefault(r[2],{'method':r[3],'phases':{}})['phases'][r[4]]={'return':int(r[5]),'tx':r[6:],'messages':[]}
 if r[0]=='MESSAGE': rows[r[1]]['transactions'][r[2]]['phases'][r[3]]['messages'].append({'id':int(r[5]),'rule_phase':int(r[6]),'message':r[7],'data':r[8]})
Path('normalized.json').write_text(json.dumps(rows,indent=2)+'\n')
with Path('summary.tsv').open('w') as f:
 f.write('fixture\tload\tPUT_headers_ids\tPUT_body_ids\tPATCH_final_ids\tPUT_final_TX\n')
 for name,x in rows.items():
  if int(x['load'])<0: f.write(name+'\tREJECT\n');continue
  p=x['transactions']['1']['phases'];patch=x['transactions']['2']['phases'];third=x['transactions']['3']['phases']
  assert p==third,(name,'fresh repeat differs')
  assert all('absent' in t for t in p['initial']['tx'])
  ids=lambda v:','.join(str(m['id']) for m in v['messages']) or '-'
  f.write('\t'.join([name,'OK',ids(p['request_headers']),ids(p['request_body']),ids(patch['logging']),';'.join(p['logging']['tx'])])+'\n')
print('fixtures',len(rows),'accepted',sum(int(x['load'])>=0 for x in rows.values()),'fresh PUT repeat confirmed')
