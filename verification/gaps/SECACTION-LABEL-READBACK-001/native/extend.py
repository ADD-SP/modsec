from pathlib import Path
p=Path(__file__).parent/'fixtures'
seed='SecAction "id:89800,phase:1,pass,nolog,setvar:tx.empty=%{RULE:msg},setvar:tx.fruit=quince"'
for mode,msg in [('literal',"msg:'quince-gold'"),('absent',''),('present-empty',"msg:'%{TX:empty}'"),('fruit',"msg:'%{TX:fruit}'")]:
 for log in ['log','nolog']:
  actions=f'id:89801,phase:1,pass,{log},'+(msg+',' if msg else '')+"setvar:tx.picked=%{RULE:msg},logdata:'kept=[%{TX:picked}]'"
  lines=['SecRuleEngine On',seed,
   'SecRuleUpdateActionById 89801 "msg:\'quince-before\'"',
   'SecAction "'+actions+'"',
   'SecRuleUpdateActionById 89801 "msg:\'quince-middle\'"',
   'SecRuleUpdateActionById 89801 "msg:\'quince-last\'"',
   'SecRule &TX:empty "@eq 1" "id:89802,phase:1,pass,log,msg:\'seed-present\'"',
   'SecRule TX:empty "@rx ^$" "id:89803,phase:1,pass,log,msg:\'seed-empty\'"',
   'SecRule &TX:picked "@eq 1" "id:89804,phase:1,pass,log,msg:\'picked-present\',logdata:\'picked=[%{TX:picked}]\'"',
   'SecRule TX:picked "@rx ^$" "id:89805,phase:1,pass,log,msg:\'picked-empty\'"']
  (p/f'14-{mode}-{log}.conf').write_text('\n'.join(lines)+'\n')
(p/'15-method-control.conf').write_text('SecRuleEngine On\nSecRule REQUEST_METHOD "@streq PATCH" "id:89900,phase:1,pass,log,msg:\'quince-method\'"\n')
