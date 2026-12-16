import json
from pathlib import Path
p=Path(__file__).resolve().parent
r=json.loads((p/'paired-normalized.json').read_text())
assert len(r)==97
assert all(len(x['native']['stages'])==len(x['rust']['stages'])==5 for x in r)
assert all(x['native_load'] in ['LOAD 5 ERROR ','load=10','load=3'] and x['rust_load']=='LOAD accepted' for x in r)
o=[x for x in r if x['fixture'].startswith('original')]
assert len(o)==41 and all(x['stages_equal'] for x in o)
assert sum(x['logs_equal'] for x in o)==36
assert [(x['fixture'],x['case']) for x in o if not x['logs_equal']]==[(f'original-{n}.conf.raw','interleaved') for n in ['response','lower','request','request-lower']]+[('original-minimal.raw','isolated')]
e=[x for x in r if not x['fixture'].startswith('original')]
assert len(e)==56 and not any(x['stages_equal'] or x['logs_equal'] for x in e)
for x in e:
 error='Err(State(MissingVariable("MATCHED_VAR_NAME")))' if x['case'] in ['empty','fresh-after'] else 'Err(State(InvalidMacro("MATCHED_VARS_NAMES")))'
 phase='1' if x['fixture'].startswith('request') else '3'
 assert x['rust']['stages'][phase]==error
 assert not x['rust']['logs']
 assert 'TX trace Some("START")' in x['rust']['tx']
print('PASS observation structure + named row expectations: 97 transactions, 485 phase calls on each side; 36 matching original rows, 5 order discrepancies, 48 InvalidMacro and 8 MissingVariable runtime failures.')
