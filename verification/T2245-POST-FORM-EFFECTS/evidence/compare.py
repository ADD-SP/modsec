from pathlib import Path
import json
p=Path(__file__).parent
b=json.loads((p/'before/summary.json').read_text());a=json.loads((p/'after/summary.json').read_text())
report=[]
for x,y in zip(b,a):
 assert x['fixture']==y['fixture']
 assert [i['sha256'] for i in x['identity']]==[i['sha256'] for i in y['identity']]
 stem=Path(x['fixture']).stem
 native_same=(p/f'before/{stem}.native.obs').read_bytes()==(p/f'after/{stem}.native.obs').read_bytes()
 records={}
 for eng in ['native','rust']:
  lines=(p/f'after/{stem}.{eng}.obs').read_text().splitlines()
  records[eng]=[[s for s in lines if s.startswith(f'OBS {i} ')] for i in range(11)]
 row=dict(fixture=x['fixture'],before_equal=x['equal'],after_equal=y['equal'],input_hashes_equal=True,native_before_after_equal=native_same,after_differing_transactions=[i for i in range(11) if records['native'][i]!=records['rust'][i]])
 report.append(row)
print(json.dumps(report,indent=2))
(p/'comparison.json').write_text(json.dumps(report,indent=2)+'\n')
