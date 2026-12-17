import json
from pathlib import Path
p=Path(__file__).parent
records={}
for f in sorted((p/'raw').glob('*.out')):
 rows=f.read_text().splitlines(); records[f.name]={'load':next((x.split('\t')[1] for x in rows if x.startswith('LOAD\t')),None),'messages':[x.split('\t')[1:] for x in rows if x.startswith('MSG\t')], 'phases':[x.split('\t')[1:] for x in rows if x.startswith('PHASE\t')]}
(p/'normalized.json').write_text(json.dumps(records,indent=2)+'\n')
checks={}
for f in sorted((p/'fixtures').glob('*.conf')):
 n=records['native-'+f.name+'.out']; b=records['rust-before-'+f.name+'.out']; checks[f.name]={'native_accepted':n['load']=='accepted','rust_before_accepted':b['load']=='accepted','before_load_agreement':n['load']==b['load'],'before_ordered_message_agreement':n['messages']==b['messages'] if n['load']==b['load']=='accepted' else None}
 a=records.get('rust-after-'+f.name+'.out')
 if a: checks[f.name].update(after_load_agreement=n['load']==a['load'],after_ordered_message_agreement=n['messages']==a['messages'] if n['load']==a['load']=='accepted' else None)
# Native assertions independently chosen expected semantic outcomes, not merely cross-engine equality.
for conf in ['quoted','bare','phase2','altered-label']:
 rows=records['native-'+conf+'.conf.out']['messages']; later={r[0]:r[4] for r in rows if r[1]=='93105'}
 checks['native-witness-'+conf]={'original_1':later['original-only'].startswith('1|REQUEST_HEADERS:X-Fruit|pear'),'addition_1':later['addition-only'].startswith('1|RESOURCE:pear-basket::::'),'both_2_last_resource':later['both'].startswith('2|RESOURCE:plum-basket::::'),'changed_fruit_0':later['neither']=='0|none|none','missing_member_0':later['missing-member']=='0|none|none','unbound_read_1':later['unbound-read'].startswith('1|RESOURCE:::::'),'selected_read_1':later['selected-read'].startswith('1|RESOURCE:pear-basket::::')}
(p/'assertions.json').write_text(json.dumps(checks,indent=2)+'\n')
print(json.dumps(checks,indent=2))
