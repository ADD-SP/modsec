from pathlib import Path
import re,json,sys
p=Path('/tmp/t2157-paired'); stage=sys.argv[1] if len(sys.argv)>1 else 'before'
rows=[x.split('\t') for x in (p/'inputs/transactions.tsv').read_text().splitlines()]
summary=[]
for parts in ['ABZ','AFZ','ABFZ','AZ']:
 raw=(p/f'raw/native-{parts}.audit').read_text(); records=re.split(r'(?=---[^\n]+---A--\n)',raw); records=[r for r in records if r]
 for f,record in zip(rows,records):
  def norm(s):
   s=re.sub(r'---[^\n]+---([ABFZ])--',r'---BOUNDARY---\1--',s)
   return re.sub(r'\[[^\]\n]+\]', '[HOST-TIMESTAMP]',s)
  native=norm(record); target=p/f'raw/{stage}-{parts}/{f[0]}-serial.audit'
  item={'parts':parts,'id':f[0],'native':native}
  if target.exists():
   rust=norm(target.read_text());item.update(rust=rust,equal=native==rust)
   # section payloads retain exact ordering and newline count
   def sections(s):return {m.group(1):m.group(2) for m in re.finditer(r'---BOUNDARY---([BF])--\n(.*?)(?=---BOUNDARY---|\Z)',s,re.S)}
   item['selected_payloads_equal']=sections(native)==sections(rust)
  else:item.update(rust='No bytes: see raw typed serializer error',equal=False)
  summary.append(item)
(p/f'{stage}-comparison.json').write_text(json.dumps(summary,indent=2)+'\n')
print('records',len(summary),'whole serial byte equal',sum(x['equal'] for x in summary),'selected payload equal',sum(x.get('selected_payloads_equal',False) for x in summary))
