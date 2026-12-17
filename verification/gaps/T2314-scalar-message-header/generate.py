from pathlib import Path
p=Path(__file__).resolve().parent
for seed in ['pear','plum']:
 for kind,update in [('bare','SecRuleUpdateTargetByMsg Pomelo REQUEST_HEADERS:X-Fruit'),('quoted',"SecRuleUpdateTargetByMsg 'Pomelo' \"REQUEST_HEADERS:X-Fruit\""),('mismatch','SecRuleUpdateTargetByMsg pomelo REQUEST_HEADERS:X-Fruit'),('control','')]:
  s=f'''SecRuleEngine On
SecAction "id:941001,phase:1,pass,nolog,setvar:TX.kernel={seed},setvar:TX.n=0,setvar:TX.path=start,setvar:TX.saved=none"
SecRule TX:kernel "@streq pear" "id:941002,phase:1,pass,log,msg:'Pomelo',setvar:TX.n=+1,setvar:TX.path=%{{TX.path}}/%{{MATCHED_VAR_NAME}},setvar:TX.saved=%{{MATCHED_VAR}},logdata:'%{{TX.n}}|%{{TX.path}}|%{{MATCHED_VAR_NAME}}|%{{MATCHED_VAR}}'"
{update}
SecRule TX:n "@ge 0" "id:941003,phase:1,pass,log,msg:'readback',logdata:'%{{TX.n}}|%{{TX.path}}|%{{TX.saved}}'"
SecRule TX:n "@eq 2" "id:941004,phase:1,pass,log,msg:'two-successes'"
SecRule TX:saved "@streq pear" "id:941005,phase:1,pass,log,msg:'later-action',setvar:TX.later=quince"
SecRule REQUEST_METHOD "@streq GET" "id:941006,phase:1,pass,log,msg:'method-control'"
SecRule TX:n "@ge 0" "id:941007,phase:2,pass,log,msg:'phase-two',logdata:'%{{TX.n}}|%{{TX.path}}|%{{TX.saved}}|%{{TX.later}}'"
'''
  (p/'fixtures'/f'{seed}-{kind}.conf').write_text(s)
rows=[('missing','-'),('hit','X-Fruit=pear'),('miss','X-Fruit=plum'),('hit-miss','X-Fruit=pear;X-Fruit=plum'),('miss-hit','X-Fruit=plum;X-Fruit=pear'),('two-hits','X-Fruit=pear;X-Fruit=pear'),('lower-label','x-fruit=pear'),('upper-label','X-FRUIT=pear'),('other-field','X-Orchard=pear'),('empty','X-Fruit='),('fresh-missing','-')]
(p/'fixtures'/'inputs.tsv').write_text(''.join(f'{n}\tGET\t/orchard\t{h}\n' for n,h in rows))
