from pathlib import Path
import json,re
p=Path(__file__).parent
rows=[]
for case in sorted((p/'cases').glob('*.conf')):
 name=case.stem
 records={}; states={}
 for engine in ['native-ed107','rust-ed107']:
  text=(p/'raw'/f'{name}.{engine}.txt').read_text()
  ordered=[line for line in text.splitlines() if line.startswith('record ')]
  states[engine]=[line for line in text.splitlines() if line.startswith('load=') or ' result=' in line]
  records[engine]=ordered
  (p/'raw'/f'{name}.{engine}.normalized.json').write_text(json.dumps({'ordered_message_snapshots':ordered,'load_and_phase_results':states[engine]},indent=2)+'\n')
 accepted_native='load=-1' not in text # overwritten below
 native=(p/'raw'/f'{name}.native-ed107.txt').read_text()
 rust=(p/'raw'/f'{name}.rust-ed107.txt').read_text()
 both_load=('load=-1' not in native and 'load=success' in rust)
 complete=(' result=Err(' not in rust and both_load and not re.search(r'phase=\d result=(?!1\b)',native))
 equal=records['native-ed107']==records['rust-ed107']
 rows.append({'case':name,'both_load':both_load,'both_complete':complete,'equal_ordered_messages':equal,'compatible_observed':both_load and complete and equal,'native_snapshots':len(records['native-ed107']),'rust_snapshots':len(records['rust-ed107'])})
(p/'comparison-ed107.json').write_text(json.dumps(rows,indent=2)+'\n')
(p/'summary-ed107.txt').write_text('\n'.join(f"{r['case']}: load={r['both_load']} complete={r['both_complete']} messages_equal={r['equal_ordered_messages']} observed_compatible={r['compatible_observed']}" for r in rows)+'\n')
# Assertions verify precise native observations rather than turn expected mismatches into parity.
def has(c,line):return line in (p/'raw'/f'{c}.native-ed107.txt').read_text()
checks={
 'unbound_literal_actual_value':has('unbound-literal','record tx=0 phase=1 id=954005 msg=before-bind data=pulp=;juice=plum'),
 'unbound_literal_count1':has('unbound-literal','record tx=0 phase=1 id=954006 msg=juice count1 data='),
 'unbound_literal_fresh_GET':has('unbound-literal','record tx=1 phase=1 id=954005 msg=before-bind data=pulp=;juice=plum'),
 'late_binding_hides_value':has('late-literal','record tx=0 phase=1 id=954008 msg=after-bind data=pulp=;juice='),
 'switch_nonempty_distinct':has('switch','record tx=2 phase=1 id=954005 msg=before-bind data=pulp=;juice=\n'),
 'switch_unbound_returns':has('switch','record tx=3 phase=1 id=954005 msg=before-bind data=pulp=;juice=plum'),
}
for c in ['colon','dot']:
 checks[f'seeded_{c}_value']=has(f'seeded-{c}','record tx=0 phase=1 id=954005 msg=before-bind data=pulp=pear;juice=pear')
 checks[f'absent_{c}_count1']=has(f'unbound-{c}','record tx=0 phase=1 id=954006 msg=juice count1 data=')
(p/'observation-assertions-ed107.json').write_text(json.dumps(checks,indent=2)+'\n')
print('actual-message parity and completion:',sum(r['compatible_observed'] for r in rows),'/',len(rows))
print('native observation assertions:',sum(checks.values()),'/',len(checks))
