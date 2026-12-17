from pathlib import Path
import json
p=Path('/tmp/t2373-pair'); label=__import__('sys').argv[1]; out=p/label
rows=json.loads((out/'summary.json').read_text()); total=sum(r['transactions'] for r in rows); equal=sum(r['equal'] for r in rows)
counts=hits=0
for record in rows:
 d=json.loads((out/(record['key']+'.normalized.json')).read_text())
 for i in range(record['transactions']):
  a=[r for r in d['native'] if r[0]==str(i)];b=[r for r in d['rust'] if r[0]==str(i)]
  ca=[r[-1].split('|')[0] for r in a if r[2] in ['236103','225503']];cb=[r[-1].split('|')[0] for r in b if r[2] in ['236103','225503']]
  ha=[r[-1].split('|')[1] for r in a if r[2] in ['236106','225506']];hb=[r[-1].split('|')[1] for r in b if r[2] in ['236106','225506']]
  assert len(ca)==len(cb)==len(ha)==len(hb)==1
  counts+=ca==cb; hits+=ha==hb
r=dict(transactions=total,ordered_equal=equal,numeric_counts_equal=counts,later_hit_counts_equal=hits)
(out/'analysis.json').write_text(json.dumps(r,indent=2));print(r)
