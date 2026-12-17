import json
from pathlib import Path
p=Path(__file__).parent
n=json.loads((p/'normalized.json').read_text()); out={}
for f in sorted((p/'fixtures').glob('*.conf')):
 native=n['native-after-'+f.name+'.out']; old=n['native-'+f.name+'.out']; rust=n['rust-after-'+f.name+'.out']
 diff=[]
 for a,b in zip(native['messages'],rust['messages']):
  if a!=b:diff.append({'native':a,'rust':b})
 out[f.name]={'native_unchanged_from_before':native==old,'loads_accepted':native['load']==rust['load']=='accepted','ordered_messages_equal':native['messages']==rust['messages'],'message_counts':[len(native['messages']),len(rust['messages'])],'phase_rows':[len(native['phases']),len(rust['phases'])],'native_all_phase_calls_success':all(x[1]=='1,1,1,1' for x in native['phases']),'rust_all_phase_calls_continue':all(x[1]=='Ok(Continue),Ok(Continue)' for x in rust['phases']),'different_message_rows':diff}
(p/'after-observations.json').write_text(json.dumps(out,indent=2)+'\n')
for k in ['quoted','bare','phase2','altered-label']:
 rows=n['rust-after-'+k+'.conf.out']['messages']; later={r[0]:r[4] for r in rows if r[1]=='93105'}
 out[k+'-rust-witness']={'original_1':later['original-only'].startswith('1|REQUEST_HEADERS:X-Fruit|pear'),'addition_1_qualified_name':later['addition-only'].startswith('1|RESOURCE:pear-basket::::'),'both_2_last_qualified_resource':later['both'].startswith('2|RESOURCE:plum-basket::::'),'changed_fruit_0':later['neither']=='0|none|none','missing_member_0':later['missing-member']=='0|none|none','unbound_read_qualified_name':later['unbound-read'].startswith('1|RESOURCE:::::'),'selected_read_qualified_name':later['selected-read'].startswith('1|RESOURCE:pear-basket::::')}
(p/'after-assertions.json').write_text(json.dumps(out,indent=2)+'\n')
