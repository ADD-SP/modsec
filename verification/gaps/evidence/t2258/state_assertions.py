from pathlib import Path
import json,sys
r=Path(__file__).parent
label=sys.argv[1]
observed=json.loads((r/f'{label}-normalized.json').read_text())
native=json.loads((r/'native-normalized.json').read_text())
checks=[]
for n in sorted(observed):
 if n.startswith(('qm-','mq-')) and not n.endswith(('multi','second')):
  a=observed[n];b=native[n]
  assert len(a)==len(b)
  state=True;count=True
  for x,y in zip(a,b):
   assert (x['tx'],x['phase'])==(y['tx'],y['phase'])
   state &= [m for m in x['messages'] if 225811<=m['id']<=225815]==[m for m in y['messages'] if 225811<=m['id']<=225815]
   count &= sum(m['id']==225801 for m in x['messages'])==sum(m['id']==225801 for m in y['messages'])<=1
  checks.append(dict(config=n,later_state_witnesses_equal=state,single_message_multiplicity_equal=count))
(r/f'{label}-state-assertions.json').write_text(json.dumps(checks,indent=2)+'\n')
assert all(c['later_state_witnesses_equal'] and c['single_message_multiplicity_equal'] for c in checks)
print('State/multiplicity configuration assertions:',len(checks),'passed')
