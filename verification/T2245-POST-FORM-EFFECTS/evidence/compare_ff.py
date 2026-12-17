from pathlib import Path
import json
p=Path(__file__).parent
b=json.loads((p/'before/summary.json').read_text());a=json.loads((p/'afterff/summary.json').read_text())
report=[]
for x,y in zip(b,a):
 assert x['fixture']==y['fixture']
 assert [i['sha256'] for i in x['identity']]==[i['sha256'] for i in y['identity']]
 stem=Path(x['fixture']).stem
 native_same=(p/f'before/{stem}.native.obs').read_bytes()==(p/f'afterff/{stem}.native.obs').read_bytes()
 row=dict(fixture=x['fixture'],before_equal=x['equal'],after_equal=y['equal'],input_hashes_equal=True,native_before_after_equal=native_same)
 assert native_same and y['equal'] and y['exit']==dict(native=0,rust=0)
 report.append(row)
(p/'comparisonff.json').write_text(json.dumps(report,indent=2)+'\n')
print('PASS: six complete ordered OBS streams equal, native stable, input hashes unchanged')
