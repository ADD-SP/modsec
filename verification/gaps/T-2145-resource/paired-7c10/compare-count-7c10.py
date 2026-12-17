from pathlib import Path
import json
p=Path(__file__).parent
rows=[]
for f in sorted((p/'count-controls').glob('*.conf')):
 n='count-'+f.stem
 texts={e:(p/'raw'/f'{n}.{e}-7c10.txt').read_text() for e in ['native','rust']}
 records={e:[x for x in t.splitlines() if x.startswith('record ')] for e,t in texts.items()}
 for e in texts:
  (p/'raw'/f'{n}.{e}-7c10.normalized.json').write_text(json.dumps({'ordered_message_snapshots':records[e],'load_and_phase_results':[x for x in texts[e].splitlines() if x.startswith('load=') or ' result=' in x]},indent=2)+'\n')
 rows.append({'case':n,'both_load':'load=-1' not in texts['native'] and 'load=success' in texts['rust'],'both_complete':all('result=1' in x for x in texts['native'].splitlines() if ' phase=' in x and ' result=' in x) and 'result=Err' not in texts['rust'],'equal_ordered_messages':records['native']==records['rust'],'native_snapshots':len(records['native']),'rust_snapshots':len(records['rust'])})
checks={}
for e in ['native','rust']:
 t=(p/'raw'/f'count-default-selected.{e}-7c10.txt').read_text()
 for k,line in {
 'initial_absent_count0':'record tx=0 phase=1 id=955002 msg=before count0 data=',
 'after_literal_count1':'record tx=0 phase=1 id=955006 msg=after count1 data=',
 'later_phase_count1':'record tx=0 phase=2 id=955009 msg=later count1 data=',
 'fresh_GET_count1':'record tx=1 phase=1 id=955003 msg=before count1 data=',
 'selected_bucket_absent_count0':'record tx=2 phase=1 id=955002 msg=before count0 data=',
 'selected_bucket_value_empty':'record tx=2 phase=1 id=955007 msg=value data=juice=',
 'next_unbound_count1':'record tx=3 phase=1 id=955003 msg=before count1 data=',
 'next_unbound_plum':'record tx=3 phase=1 id=955007 msg=value data=juice=plum',
 }.items(): checks[e+'_'+k]=line in t.splitlines()
(p/'count-comparison-7c10.json').write_text(json.dumps(rows,indent=2)+'\n')
(p/'count-assertions-7c10.json').write_text(json.dumps(checks,indent=2)+'\n')
print(json.dumps(rows)); print('Count assertion checks:',sum(checks.values()),'/',len(checks))
