from pathlib import Path
import json
p=Path(__file__).resolve().parent
records=[]
for name in ['count','pattern','literal','whole','renamed']:
 def rows(endpoint,engine):return (p/endpoint/(name+'.'+engine+'.obs')).read_text().splitlines()
 native=rows('after','native'); rust=rows('after','rust')
 # Separate numeric-only assertion; never replace names in full comparison.
 values=lambda r:[int(x.rsplit('|',1)[-1] if ' headers ' in x else x.rsplit(':',1)[-1]) for x in r]
 numeric=(values(native)==values(rust)) if name in ['pattern','renamed'] else None
 summary=json.loads((p/'after/summary.json').read_text())
 row=next(r for r in summary if r['fixture']==name)
 physical=row['executions'][0]['filesBefore']==row['executions'][1]['filesBefore']
 assert physical
 records.append(dict(fixture=name,native_before_after_equal=rows('before','native')==native,after_ordered_semantic_stream_equal=native==rust,after_count_values_only_equal=numeric,after_same_physical_inputs=physical))
(p/'comparison.json').write_text(json.dumps(records,indent=2)+'\n')
print(json.dumps(records,indent=2))
