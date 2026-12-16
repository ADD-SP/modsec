import json
from pathlib import Path
p=Path(__file__).parent
x=json.loads((p/'normalized.json').read_text());c=json.loads((p/'comparisons.json').read_text())
assert len(c)==186
assert sum(t['changed'] for t in c)==21
assert not any(t['pre_native_equal'] and not t['post_native_equal'] for t in c)
for mode in ['native','pre','post']:
 tx=x['original-retained.conf'][mode]['transactions']
 assert tx[0]['events']==tx[2]['events']==[[981750,'feijoa','self=']]
 assert tx[1]['events']==[]
for mode in ['native','post']:
 tx=x['original-assignment.conf'][mode]['transactions']
 assert tx[0]['events']==tx[2]['events']==[[981752,'copy','copy=[feijoa]']]
 assert tx[1]['events']==[]
 tx=x['RULE-msg-46-assignment-empty.conf'][mode]['transactions'][0]
 assert [981753,'present',''] in tx['events']
 assert [981752,'copy','copy=[]'] in tx['events']
assert 'InvalidMacro' in x['original-assignment.conf']['pre']['transactions'][0]['phases']['headers']
assert 'MissingVariable' in x['logdata-46-missing.conf']['post']['transactions'][0]['phases']['headers']
assert [981752,'copy','copy=[]'] in x['logdata-46-missing.conf']['native']['transactions'][0]['events']
print('PASS: fixture count, no measured parity regression, exact originals, miss/fresh, present-empty witnesses, before runtime failure and logdata discrepancy')
