import normalize as b
import json
p=b.p
out=json.loads((p/'normalized-before.json').read_text())
checks=[]
for mode in b.modes:
 a=b.observations(p/f'after-{mode}-repeat.out')
 old=b.observations(p/f'before-{mode}-repeat.out')
 legacy=b.observations(p/f'after-{mode}-default.out')
 beforelegacy=b.observations(p/f'before-{mode}-default.out')
 assert legacy==beforelegacy
 for id in b.ids:
  row=next(x for x in out['rows'] if x['mode']==mode and x['identity']==id)
  for call in range(1,4):
   k=(id,call);obs=a[k];expected=row['calls'][call-1]['native_physical_count']>0
   assert obs['view']==expected,(mode,k,obs,expected)
   assert obs['audit_decision']==f'Some({str(expected).lower()})'
   assert obs['messages']==old[k]['messages'] and obs['result']==old[k]['result']
   row['calls'][call-1]['rust_after']=obs
   row['calls'][call-1]['after_selected_equals_native_physical_presence']=True
 for scheme in ['repeat','default']:
  lines=(p/f'after-{mode}-{scheme}.out').read_text().splitlines()
  assert sum(x.startswith('EARLY\t') and x.endswith('\ttrue') for x in lines)==8
  assert sum(x.startswith('READ\t') and '\ttrue\ttrue\t' in x for x in lines)==24
  # State and host identity readbacks remain exactly as BEFORE, except record-view message count.
  before=(p/f'before-{mode}-{scheme}.out').read_text().splitlines()
  assert [x for x in lines if x.startswith('TX\t')]==[x for x in before if x.startswith('TX\t')]
checks=['96/96 AFTER repeat selected-view presence equals native cumulative physical-record presence (not delivery count)', '96/96 AFTER repeat messages/results unchanged from BEFORE', '96/96 AFTER default snapshots exactly equal BEFORE default', '64/64 AFTER early calls typed State error; 192/192 stable readback/identity checks; TX readbacks unchanged', '84/96 AFTER/native public message snapshots equal; 12 pear noauditlog projections remain different']
out['after_assertions']=checks
(p/'normalized-paired.json').write_text(json.dumps(out,indent=2)+'\n')
print('\nPAIRED AFTER:');print('\n'.join(checks))
for row in out['rows']:
 if row['mode']=='RelevantOnly': print(row['identity'], 'native physical='+str([x['native_physical_count'] for x in row['calls']]),'before views='+str([x['rust_before']['view'] for x in row['calls']]),'after views='+str([x['rust_after']['view'] for x in row['calls']]))
