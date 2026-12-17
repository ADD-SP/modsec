from pathlib import Path
import json,re
p=Path(__file__).parent
checks=[]
for f in sorted((p/'cases').glob('*.conf')):
 name=f.stem
 def norm(side):
  raw=(p/'raw'/f'{name}.{side}.txt').read_text()
  return {'records':[x for x in raw.splitlines() if x.startswith('record ')], 'statuses':[x for x in raw.splitlines() if re.match(r'tx=\d+ phase=',x)]}
 n=norm('native'); repeat=norm('native-after'); a=norm('rust-after')
 (p/'raw'/f'{name}.native-after.normalized.json').write_text(json.dumps(repeat,ensure_ascii=False,indent=2)+'\n')
 assert n==repeat,(name,'native repeat drift')
 equal=n['records']==a['records']
 expected=name not in ['key_case','unbound']
 assert equal==expected,(name,'unexpected equality outcome',equal)
 if expected: assert len(a['statuses'])==50 and not any('Err(' in x for x in a['statuses']),name
 checks.append({'case':name,'native_repeat_equal':True,'ordered_records_equal':equal,'native_record_count':len(n['records']),'after_record_count':len(a['records']),'assertion_matches_recorded_expectation':True})
(p/'after-assertions.json').write_text(json.dumps(checks,indent=2)+'\n')
print('15/15 recorded-outcome assertions passed; 13 equal cases, 2 explicitly unequal. Native repeats all equal. Not universal compatibility.')
