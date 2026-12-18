import sys,json
from pathlib import Path
sys.path.insert(0,'verification/modsecurity-regression')
import adapt,paired,full_inventory
out=Path(sys.argv[1]);out.mkdir()
variants=[('literal','plum','RULE.msg','plum'),('dynamic','fruit-%{TX.fruit}','RULE.msg','fruit-pear'),('missing','fruit-%{TX.absent}','RULE.msg','fruit-'),('colon','plum','RULE:msg','plum'),('lower','plum','rule.msg','plum'),('upper-member','plum','RULE.MSG',''),('absent',None,'RULE.msg',''),('secaction','plum','RULE.msg','')]
cases=[]
for name,msg,selector,expected in variants:
 actions='id:289601,phase:1,pass,nolog'+('' if msg is None else f",msg:'{msg}'")+f',setvar:IP.copy=%{{{selector}}}'
 writer=f'SecAction "{actions}"' if name=='secaction' else f'SecRule REQUEST_METHOD "@streq POST" "{actions}"'
 cases.append(dict(enabled=1,title=name,rules=['SecRuleEngine On','SecAction "id:289600,phase:1,pass,nolog,setvar:TX.fruit=pear"',writer,'SecAction "id:289602,phase:1,pass,log,msg:read,logdata:\'%{IP.copy}\'"'],request=dict(method='POST',uri='/fruit',headers=[],body=['']),response=dict(headers=[],body=['']),expected=dict(http_code=200)))
for name, writer, setup in [
 ('updated', 'SecRule REQUEST_METHOD "@streq POST" "id:289601,phase:1,pass,nolog,msg:old,setvar:IP.copy=%{RULE.msg}"', ['SecRuleUpdateActionById 289601 "msg:new-%{TX.fruit}"']),
 ('chain', 'SecRule REQUEST_METHOD "@streq POST" "id:289601,phase:1,pass,nolog,msg:parent-%{TX.fruit},chain"', ['SecRule REQUEST_URI "@streq /fruit" "setvar:IP.copy=%{RULE.msg}"']),
 ('regex-tx', 'SecRule TX:/fruit/ "@streq pear" "id:289601,phase:1,pass,nolog,msg:value-%{MATCHED_VAR},setvar:IP.copy=%{RULE.msg}"', []),
 ('single-pass', 'SecRule REQUEST_METHOD "@streq POST" "id:289601,phase:1,pass,nolog,msg:%{REQUEST_HEADERS:X-Fruit},setvar:IP.copy=%{RULE.msg}"', []),
]:
 cases.append(dict(enabled=1,title=name,rules=['SecRuleEngine On','SecAction "id:289600,phase:1,pass,nolog,setvar:TX.fruit=pear"',writer]+setup+['SecAction "id:289602,phase:1,pass,log,msg:read,logdata:\'%{IP.copy}\'"'],request=dict(method='POST',uri='/fruit',headers=[['X-Fruit','%{TX.fruit}']],body=['']),response=dict(headers=[],body=['']),expected=dict(http_code=200)))
original=json.load(open('/opt/modsecurity-3.0.17/test/test-cases/regression/variable-RULE.json'))[6]
import copy
readback=copy.deepcopy(original)
readback['title']='original-readback-derivative'
readback['rules'].append('SecAction "id:289602,phase:3,pass,log,msg:read,logdata:\'%{IP.block_reason}\'"')
cases.append(readback)
# The predicate observes stored bytes without logdata's independent re-expansion.
for case in cases:
 if case['title']=='single-pass':
  case['rules'].append('SecRule IP:copy "@rx ^%[{]TX[.]fruit[}]$" "id:289603,phase:1,pass,log,msg:literal-confirmed"')
# Exact screened original: no expectations or rules edited.
cases.append(json.load(open('/opt/modsecurity-3.0.17/test/test-cases/regression/variable-RULE.json'))[6])
inputs=out/'inputs.json';inputs.write_text(json.dumps(cases,indent=2)+'\n')
runner=full_inventory.IsolatedRunner(out,[Path('target/debug/modsec-reference-regression-replay').resolve(),Path('/tmp/t2896-native')])
try:
 results=[paired.replay(r,Path('target/debug/modsec-reference-regression-replay').resolve(),Path('/tmp/t2896-native'),full=runner) for r in adapt.extract(inputs)]
 (out/'results.jsonl').write_text(''.join(json.dumps(r)+'\n' for r in results))
 (out/'isolation.json').write_text(json.dumps(dict(commands=runner.commands,environment_files=runner.environment_files),indent=2))
 for r in results:
  print(r['metadata']['title'])
  for side in ['native','rust']:
   s=r['sides'][side];print(side,json.dumps(s.get('actual',{}).get('messages')),s.get('execution_evidence'))
finally:runner.close()
