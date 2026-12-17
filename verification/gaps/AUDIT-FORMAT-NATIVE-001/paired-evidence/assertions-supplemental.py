from pathlib import Path
import json,sys
p=Path('/tmp/t2125-evidence');stage=sys.argv[1]
rows={r['case']:r for r in json.loads((p/stage/'comparison.json').read_text())}
rejected={'extra','missing','quoted','unclosed','unknown','native-unknown'}
for case,r in rows.items():assert r['native_accept']==(case not in rejected),case
for case in ['omitted','off-omitted','relevant-omitted','ruleoff-omitted']:
 r=rows[case];assert r['rust_accept'] and r['normalized_physical_equal'] and r['message_id_order_equal'],case
assert rows['native']['native_records']==2
assert rows['relevant-native']['native_records']==1
assert rows['off-native']['native_records']==rows['ruleoff-native']['native_records']==0
for case in ['json','json-lower','native-json']:assert rows[case]['native_format']=='JSON',case
for case in ['native','lower','upper','mixed','directive-lower','directive-upper','duplicate-native','json-native']:assert rows[case]['native_format']=='Native',case
if stage.startswith('before'):
 for case,r in rows.items():assert r['rust_accept']==case.endswith('omitted'),case
else:
 for case in ['native','lower','upper','mixed','directive-lower','directive-upper','duplicate-native','off-native','relevant-native','ruleoff-native']:
  r=rows[case];assert r['rust_accept'] and r['normalized_physical_equal'] and r['message_id_order_equal'],case
 for case in rejected:assert not rows[case]['rust_accept'],case
print('observational assertions PASS; these check measured scope, not universal compatibility')
