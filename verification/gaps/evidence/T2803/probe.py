from pathlib import Path
import subprocess,json
root=Path('verification/gaps/evidence/T2803')
def frame(rules):
    h = lambda s: s.encode().hex()
    return "\n".join([h("ordinary.conf"), str(len(rules.splitlines())),
        *map(h, rules.splitlines()), h("GET"), h("/test?test=test"), h("1.1"),
        h("127.0.0.1"), "12345", h("127.0.0.1"), "80",
        "0", h(""), "0", h(""), h("HTTP/1.1")])+"\n"
def run(name,rules):
 (root/(name+'.conf')).write_text(rules)
 data=frame(rules); (root/(name+'.frame')).write_text(data)
 out=subprocess.run(['/tmp/t2803-native'],input=data,text=True,capture_output=True,check=True)
 (root/(name+'.native')).write_text(out.stdout)
for kind in ['SecAction','SecRule REQUEST_METHOD "@streq GET"']:
 for initial in ['On','Off','DetectionOnly']:
  for mode in ['On','Off','DetectionOnly']:
   name=('action' if kind=='SecAction' else 'rule')+'-'+initial+'-'+mode
   run(name,f'SecRuleEngine {initial}\n{kind} "id:101,phase:1,pass,ctl:ruleEngine={mode},msg:first"\n'+''.join(f'SecAction "id:{200+p},phase:{p},pass,msg:p{p}"\n' for p in range(1,6)))
 for initial,mode in [('On','Off'),('On','DetectionOnly'),('DetectionOnly','On')]:
  for order in [f'deny,status:417,ctl:ruleEngine={mode}',f'ctl:ruleEngine={mode},deny,status:417']:
   run(('action' if kind=='SecAction' else 'rule')+'-deny-'+initial+'-'+mode+('-first' if order.startswith('deny') else '-last'),f'SecRuleEngine {initial}\n{kind} "id:101,phase:1,{order},msg:first"\nSecAction "id:102,phase:1,pass,msg:after"\n')
 for val in ['on','OFF','dEtEcTiOnOnLy','', 'invalid','On=Off',' On','On ','%{TX.mode}']:
  run(('action' if kind=='SecAction' else 'rule')+'-value-'+str(['on','OFF','dEtEcTiOnOnLy','', 'invalid','On=Off',' On','On ','%{TX.mode}'].index(val)),f'SecRuleEngine On\n{kind} "id:101,phase:1,pass,ctl:ruleEngine={val}"\n')
for index,c in enumerate(json.loads(Path('/opt/modsecurity-3.0.17/test/test-cases/regression/action-ctl_rule_engine.json').read_text()),1):
 run(f'original-{index}','\n'.join(c['rules'])+'\n')
 (root/f'original-{index}.expected.json').write_text(json.dumps(c['expected'],indent=2)+'\n')

for i,val in enumerate(['On ,pass','On,pass','On , pass','On\t,pass','On\t','On  ',"'On'",'On, ctl:ruleEngine=Off','On,ctl:ruleEngine=Off']):
 run('spacing-'+str(i),'SecRuleEngine On\nSecAction "id:101,phase:1,ctl:ruleEngine='+val+'"\n')
